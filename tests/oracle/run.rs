//! Running the oracle program (tests/oracle/oracle.c) and the small helpers
//! the comparisons share.
//!
//! The oracle reads its inputs on standard input and writes its results to a
//! path. The inputs already live in memory, so they are not copied into the
//! temp directory. The result file has no name (`unnamed_file`): a killed run
//! used to leave one named directory per case, full of the input list, and
//! enough of those fill a memory-backed temp filesystem. At most
//! [`ORACLE_CASES_AT_ONCE`] cases hold those inputs at once, the same bound as
//! `tests/core-math/lib.sh` (`--test-threads=16`).

use super::{MANTISSA, SIGN};
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Condvar, Mutex, MutexGuard, OnceLock};
use std::thread;
use std::time::Duration;

#[path = "../support/unnamed_file.rs"]
mod unnamed_file;

/// What the oracle writes for an input on which the C function gave up.
pub const BAILED: u64 = 0x7ff0_dead_0c0d_e001;

/// How many cases may hold their input lists, and an oracle result file, at once.
pub const ORACLE_CASES_AT_ONCE: usize = 16;

struct Slots {
    free: Mutex<usize>,
    room: Condvar,
}

/// Held across one oracle case. Dropping it lets another case start.
#[must_use = "dropping the slot immediately lets another case start"]
pub struct OracleSlot {
    slots: Arc<Slots>,
}

impl Drop for OracleSlot {
    fn drop(&mut self) {
        let mut free = lock_free(&self.slots);
        *free += 1;
        self.slots.room.notify_one();
    }
}

fn lock_free(slots: &Slots) -> MutexGuard<'_, usize> {
    slots
        .free
        .lock()
        .unwrap_or_else(|poison| poison.into_inner())
}

fn global_slots() -> Arc<Slots> {
    static SLOTS: OnceLock<Arc<Slots>> = OnceLock::new();
    SLOTS
        .get_or_init(|| {
            Arc::new(Slots {
                free: Mutex::new(ORACLE_CASES_AT_ONCE),
                room: Condvar::new(),
            })
        })
        .clone()
}

fn try_acquire(slots: &Arc<Slots>) -> Option<OracleSlot> {
    let mut free = lock_free(slots);
    if *free == 0 {
        return None;
    }
    *free -= 1;
    Some(OracleSlot {
        slots: Arc::clone(slots),
    })
}

/// Waits until fewer than [`ORACLE_CASES_AT_ONCE`] cases are holding their inputs.
pub fn oracle_slot() -> OracleSlot {
    let slots = global_slots();
    let mut free = lock_free(&slots);
    while *free == 0 {
        free = self_wait(&slots, free);
    }
    *free -= 1;
    drop(free);
    OracleSlot { slots }
}

fn self_wait<'a>(slots: &'a Slots, free: MutexGuard<'a, usize>) -> MutexGuard<'a, usize> {
    slots
        .room
        .wait(free)
        .unwrap_or_else(|poison| poison.into_inner())
}

pub fn environment(name: &str) -> PathBuf {
    match std::env::var_os(name) {
        Some(value) => PathBuf::from(value),
        None => panic!("{name} is not set: run these tests through tests/core-math/check.sh"),
    }
}

pub fn bits_of(bytes: &[u8]) -> Vec<u64> {
    let (words, rest) = bytes.as_chunks::<8>();
    assert!(
        rest.is_empty(),
        "the oracle wrote a partial word: {} bytes, the end of them: {:?}",
        bytes.len(),
        String::from_utf8_lossy(&bytes[bytes.len().saturating_sub(200)..])
    );
    words.iter().map(|word| u64::from_ne_bytes(*word)).collect()
}

struct Words<'a> {
    words: &'a [u64],
    word: usize,
    byte: usize,
}

impl Read for Words<'_> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if self.word >= self.words.len() {
            return Ok(0);
        }
        let bytes = self.words[self.word].to_ne_bytes();
        let n = (bytes.len() - self.byte).min(buf.len());
        buf[..n].copy_from_slice(&bytes[self.byte..self.byte + n]);
        self.byte += n;
        if self.byte == bytes.len() {
            self.word += 1;
            self.byte = 0;
        }
        Ok(n)
    }
}

/// Runs the oracle with `args` and the file `input` as its standard input.
/// Results come back through an unnamed file. What the C prints on standard
/// output and error is captured apart, and shown when the run fails.
pub fn run_oracle(oracle: &Path, args: &[&str], input: &Path) -> Vec<u64> {
    run_oracle_reader(oracle, args, File::open(input).unwrap())
}

/// Runs the oracle with `args` and `words` as its standard input.
pub fn run_oracle_words(oracle: &Path, args: &[&str], words: &[u64]) -> Vec<u64> {
    run_oracle_reader(
        oracle,
        args,
        Words {
            words,
            word: 0,
            byte: 0,
        },
    )
}

fn run_oracle_reader(oracle: &Path, args: &[&str], mut input: impl Read) -> Vec<u64> {
    // `keep` holds the unnamed file open until the results have been read.
    // The control in tests/core-math/controls-general.sh rewrites the
    // `fs::read(results)` expression below, so that expression has to stay.
    let (keep, results) = unnamed_file::open();
    let mut child = Command::new(oracle)
        .args(args)
        .arg(&results)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    // A chatty C function prints on every input. Those pipes are read while
    // the input is written: filling one, then waiting to read it, blocks both
    // sides once the pipe buffer is full.
    let stdout = child.stdout.take().unwrap();
    let stderr = child.stderr.take().unwrap();
    let stdout_thread = thread::spawn(move || read_pipe(stdout, "standard output"));
    let stderr_thread = thread::spawn(move || read_pipe(stderr, "standard error"));
    let write_error = {
        let mut stdin = child.stdin.take().unwrap();
        io::copy(&mut input, &mut stdin).err()
    };
    let status = child.wait().unwrap();
    let out = stdout_thread.join().unwrap();
    let err = stderr_thread.join().unwrap();
    // The name `output` stays: the chatty-stdout control rewrites the result
    // read below to `output.stdout`.
    let output = std::process::Output {
        status,
        stdout: out,
        stderr: err,
    };
    let log = [&output.stdout[..], &output.stderr[..]].concat();
    let tail = &log[log.len().saturating_sub(600)..];
    assert!(
        output.status.success(),
        "the oracle failed: {:?}; the end of its output: {}",
        output.status,
        String::from_utf8_lossy(tail)
    );
    if let Some(error) = write_error {
        panic!("could not write the oracle's input: {error}");
    }
    let got = bits_of(&fs::read(results).unwrap());
    drop(keep);
    got
}

fn read_pipe(mut pipe: impl Read, which: &str) -> Vec<u8> {
    let mut buf = Vec::new();
    pipe.read_to_end(&mut buf)
        .unwrap_or_else(|error| panic!("could not read the oracle's {which}: {error}"));
    buf
}

/// `bits` as a C hexadecimal floating-point literal (`%a`), as the files of
/// CORE-MATH write them.
pub fn hex_float(bits: u64) -> String {
    let value = f64::from_bits(bits);
    if value.is_nan() {
        return "nan".to_string();
    }
    let sign = if bits & SIGN != 0 { "-" } else { "" };
    if value.is_infinite() {
        return format!("{sign}inf");
    }
    let exponent = ((bits >> 52) & 0x7ff) as i64;
    let mantissa = bits & MANTISSA;
    let digits = format!("{mantissa:013x}");
    let digits = digits.trim_end_matches('0');
    let point = if digits.is_empty() { "" } else { "." };
    if exponent == 0 && mantissa == 0 {
        return format!("{sign}0x0p+0");
    }
    let (lead, exponent) = if exponent == 0 {
        (0, -1022)
    } else {
        (1, exponent - 1023)
    };
    format!("{sign}0x{lead}{point}{digits}p{exponent:+}")
}

pub fn is_nan(bits: u64) -> bool {
    f64::from_bits(bits).is_nan()
}

/// Whether two results are equal: the same bits, or both NaN.
pub fn same(a: u64, b: u64) -> bool {
    a == b || (is_nan(a) && is_nan(b))
}

/// The NaN rule of the port (src/nan.rs, owner 2026-12-12 and, for two NaN
/// arguments, 2026-12-13), which the C does not follow (its NaN bits are the
/// target's), so that the comparison with the C, which takes any NaN for any
/// NaN, cannot check it: a NaN result is the first signaling NaN argument,
/// else the first NaN argument, with its quiet bit set, its sign and payload
/// kept, or, when no argument is a NaN, the positive quiet NaN with zero
/// payload. `None` where `result` follows the rule, or the bits the rule
/// requires. The bits are written out here, not taken from the crate, so that
/// a change to the crate's constant, its quieting or its order fails here.
pub fn nan_rule(arguments: &[u64], result: u64) -> Option<u64> {
    if !is_nan(result) {
        return None;
    }
    let signaling = |argument: u64| is_nan(argument) && argument & (1 << 51) == 0;
    let required = arguments
        .iter()
        .find(|&&argument| signaling(argument))
        .or_else(|| arguments.iter().find(|&&argument| is_nan(argument)))
        .map_or(0x7ff8_0000_0000_0000, |&argument| argument | (1 << 51));
    (result != required).then_some(required)
}

#[test]
fn the_nan_rule_takes_a_signaling_nan_first_then_the_first_nan_quieted_or_the_default_nan() {
    let default = 0x7ff8_0000_0000_0000;
    // An invalid operation: only the default NaN passes.
    assert_eq!(nan_rule(&[0xbff0_0000_0000_0000], default), None);
    assert_eq!(
        nan_rule(&[0xbff0_0000_0000_0000], 0xfff8_0000_0000_0000),
        Some(default)
    );
    // A NaN argument: itself, quieted, sign and payload kept.
    let signaling = 0xfff0_0000_0000_0123;
    assert_eq!(nan_rule(&[signaling], 0xfff8_0000_0000_0123), None);
    assert_eq!(nan_rule(&[signaling], default), Some(0xfff8_0000_0000_0123));
    // A quiet and a signaling NaN: the signaling one, quieted, in either place.
    let quiet = 0x7ff8_0000_0000_0001;
    for arguments in [[quiet, signaling], [signaling, quiet]] {
        assert_eq!(nan_rule(&arguments, 0xfff8_0000_0000_0123), None);
        assert_eq!(nan_rule(&arguments, quiet), Some(0xfff8_0000_0000_0123));
    }
    // Two quiet NaNs, or two signaling ones: the first.
    let other_quiet = 0xfff8_0000_0000_0456;
    assert_eq!(nan_rule(&[quiet, other_quiet], quiet), None);
    assert_eq!(nan_rule(&[quiet, other_quiet], other_quiet), Some(quiet));
    let other_signaling = 0x7ff4_0000_0000_0000;
    assert_eq!(
        nan_rule(&[other_signaling, signaling], 0x7ffc_0000_0000_0000),
        None
    );
    assert_eq!(
        nan_rule(&[other_signaling, signaling], 0xfff8_0000_0000_0123),
        Some(0x7ffc_0000_0000_0000)
    );
    // A number is not a NaN result, whatever the arguments.
    assert_eq!(nan_rule(&[signaling], 0x3ff0_0000_0000_0000), None);
}

#[test]
fn words_reach_the_oracle_in_native_order() {
    let words = [0x0123_4567_89ab_cdef, 0];
    let mut reader = Words {
        words: &words,
        word: 0,
        byte: 0,
    };
    let mut got = Vec::new();
    reader.read_to_end(&mut got).unwrap();
    let mut expect = Vec::new();
    for word in words {
        expect.extend_from_slice(&word.to_ne_bytes());
    }
    assert_eq!(got, expect);
}

#[test]
fn only_sixteen_oracle_cases_hold_their_inputs_at_once() {
    assert_eq!(
        ORACLE_CASES_AT_ONCE, 16,
        "the check runs sixteen tests at a time"
    );
    let slots = Arc::new(Slots {
        free: Mutex::new(ORACLE_CASES_AT_ONCE),
        room: Condvar::new(),
    });
    let mut held = Vec::new();
    for _ in 0..ORACLE_CASES_AT_ONCE {
        held.push(try_acquire(&slots).expect("a free slot"));
    }
    assert!(
        try_acquire(&slots).is_none(),
        "a seventeenth case started while sixteen were holding their inputs"
    );
    held.pop();
    assert!(
        try_acquire(&slots).is_some(),
        "a freed slot was not reusable"
    );
}

#[test]
fn the_oracle_can_write_an_unnamed_result_file() {
    if let Ok(path) = std::env::var("CORE_MATH_RS_WRITE_RESULT") {
        let mut file = File::options()
            .write(true)
            .create(true)
            .truncate(true)
            .open(path)
            .unwrap();
        file.write_all(b"hello-results").unwrap();
        return;
    }
    let root = hold_dir("write");
    let (keep, path) = unnamed_file::open_in(&root.0);
    assert!(
        fs::read_dir(&root.0).unwrap().next().is_none(),
        "the result file has a name in {}",
        root.0.display()
    );
    let status = Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "run::the_oracle_can_write_an_unnamed_result_file",
        ])
        .env("CORE_MATH_RS_WRITE_RESULT", &path)
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .output()
        .unwrap();
    assert!(
        status.status.success(),
        "the writer failed: {}",
        String::from_utf8_lossy(&status.stderr)
    );
    assert_eq!(fs::read(&path).unwrap(), b"hello-results");
    drop(keep);
    assert!(
        fs::read_dir(&root.0).unwrap().next().is_none(),
        "dropping the result file left a name in {}",
        root.0.display()
    );
}

#[test]
fn a_killed_case_leaves_no_named_result_file() {
    if let Ok(ready) = std::env::var("CORE_MATH_RS_HOLD_READY") {
        let (keep, _path) = unnamed_file::open();
        fs::write(&ready, b"ready").unwrap();
        std::thread::sleep(Duration::from_secs(60));
        drop(keep);
        panic!("the parent did not kill this held case");
    }
    let root = hold_dir("kill");
    let private = root.0.join("private");
    fs::create_dir(&private).unwrap();
    let ready = root.0.join("ready");
    let child = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "run::a_killed_case_leaves_no_named_result_file"])
        .env("CORE_MATH_RS_HOLD_READY", &ready)
        .env("TMPDIR", &private)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let mut reap = Reap {
        child,
        reaped: false,
    };
    let started = std::time::Instant::now();
    while !ready.exists() {
        assert!(
            started.elapsed() < Duration::from_secs(10),
            "the child never held a result file"
        );
        std::thread::sleep(Duration::from_millis(20));
    }
    assert!(
        fs::read_dir(&private).unwrap().next().is_none(),
        "the held case left a name in {}",
        private.display()
    );
    let status = reap.kill_and_wait();
    assert!(
        !status.success(),
        "the held case exited on its own: {status}"
    );
    assert!(
        fs::read_dir(&private).unwrap().next().is_none(),
        "the killed case left a name in {}",
        private.display()
    );
}

/// `chatty.c` prints on every input. The reader has to drain those pipes while
/// it is still writing the input, or both sides block once a pipe buffer fills.
#[test]
fn a_chatty_child_cannot_block_the_oracle_pipes() {
    use std::os::unix::fs::PermissionsExt;
    let root = hold_dir("chatty");
    let pidfile = root.0.join("pid");
    let script = root.0.join("oracle.sh");
    let body = r#"#!/bin/sh
printf '%s\n' "$$" > "__PIDFILE__"
while [ $# -gt 1 ]; do shift; done
result=$1
while true; do
  got=$(dd bs=8 count=1 2>/dev/null | wc -c)
  [ "$got" -eq 8 ] || break
  dd if=/dev/zero bs=8192 count=1 2>/dev/null
  dd if=/dev/zero bs=1024 count=1 2>/dev/null >&2
done
printf 'xxxxxxxx' > "$result"
"#;
    fs::write(
        &script,
        body.replace("__PIDFILE__", &pidfile.display().to_string()),
    )
    .unwrap();
    let mut perms = fs::metadata(&script).unwrap().permissions();
    perms.set_mode(0o700);
    fs::set_permissions(&script, perms).unwrap();
    let inputs = vec![0u64; 64];
    let (tx, rx) = mpsc::channel();
    let oracle = script.clone();
    thread::spawn(move || {
        let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            run_oracle_words(&oracle, &["eval", "chatty"], &inputs)
        }));
        let _ = tx.send(outcome);
    });
    let outcome = rx
        .recv_timeout(Duration::from_secs(20))
        .unwrap_or_else(|_| {
            if let Ok(text) = fs::read_to_string(&pidfile)
                && let Ok(pid) = text.trim().parse::<i32>()
            {
                let _ = Command::new("kill")
                    .args(["-TERM", &pid.to_string()])
                    .status();
            }
            panic!("the chatty child filled a pipe and the oracle reader blocked");
        });
    let got = outcome.expect("the chatty oracle reader panicked");
    assert_eq!(got, vec![u64::from_ne_bytes(*b"xxxxxxxx")]);
}

fn hold_dir(label: &str) -> DirGuard {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let root = std::env::temp_dir().join(format!(
        "core-math-rs-{label}-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir_all(&root).unwrap();
    DirGuard(root)
}

struct DirGuard(PathBuf);

impl Drop for DirGuard {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

struct Reap {
    child: Child,
    reaped: bool,
}

impl Reap {
    fn kill_and_wait(&mut self) -> ExitStatus {
        let _ = self.child.kill();
        let status = self.child.wait().unwrap();
        self.reaped = true;
        status
    }
}

impl Drop for Reap {
    fn drop(&mut self) {
        if !self.reaped {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
    }
}

/// The number of distinct inputs among the input set (a row is `stride`
/// words; the set repeats inputs that two of its groups both produce), by
/// bit pattern.
pub fn distinct_inputs(inputs: &[u64], stride: usize) -> usize {
    inputs
        .chunks(stride)
        .collect::<std::collections::HashSet<_>>()
        .len()
}
