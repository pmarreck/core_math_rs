//! Running the oracle program (tests/oracle32/oracle32.c) and the small
//! helpers the comparisons share: the binary32 counterparts of
//! tests/oracle/run.rs. The oracle reads its inputs (the bits of floats, as
//! 32-bit native-endian words) on standard input and writes its results to a
//! path, an unnamed file (`tests/support/unnamed_file.rs`) so that a killed run
//! leaves nothing in a memory-backed temporary directory. At most
//! [`ORACLE_CASES_AT_ONCE`] cases hold their inputs at once, the same bound as
//! the f64 oracle and tests/core-math/lib.sh (`--test-threads=16`).

use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Condvar, Mutex};
use std::thread;

#[path = "../support/unnamed_file.rs"]
mod unnamed_file;

/// How many cases may hold their input lists, and an oracle result file, at once.
pub const ORACLE_CASES_AT_ONCE: usize = 16;

static FREE: Mutex<usize> = Mutex::new(ORACLE_CASES_AT_ONCE);
static ROOM: Condvar = Condvar::new();

/// Held across one oracle case. Dropping it lets another case start.
#[must_use = "dropping the slot immediately lets another case start"]
pub struct OracleSlot;

impl Drop for OracleSlot {
    fn drop(&mut self) {
        *FREE.lock().unwrap_or_else(|p| p.into_inner()) += 1;
        ROOM.notify_one();
    }
}

/// Waits until fewer than [`ORACLE_CASES_AT_ONCE`] cases are holding their inputs.
pub fn oracle_slot() -> OracleSlot {
    let mut free = FREE.lock().unwrap_or_else(|p| p.into_inner());
    while *free == 0 {
        free = ROOM.wait(free).unwrap_or_else(|p| p.into_inner());
    }
    *free -= 1;
    OracleSlot
}

pub fn environment(name: &str) -> PathBuf {
    match std::env::var_os(name) {
        Some(value) => PathBuf::from(value),
        None => panic!("{name} is not set: run these tests through tests/core-math/check.sh"),
    }
}

/// The bits of the words of `bytes`, which must be a whole number of them.
pub fn words_of(bytes: &[u8]) -> Vec<u32> {
    let (words, rest) = bytes.as_chunks::<4>();
    assert!(
        rest.is_empty(),
        "the oracle wrote a partial word: {} bytes, the end of them: {:?}",
        bytes.len(),
        String::from_utf8_lossy(&bytes[bytes.len().saturating_sub(200)..])
    );
    words.iter().map(|word| u32::from_ne_bytes(*word)).collect()
}

/// Runs the oracle with `args` and `words` as its standard input. Results come
/// back through an unnamed file. What the C prints on standard output and error
/// is captured apart, and shown when the run fails.
pub fn run_oracle_words(oracle: &Path, args: &[&str], words: &[u32]) -> Vec<u32> {
    run_oracle_with(oracle, args, |stdin| {
        let mut bytes = Vec::with_capacity(4 * words.len());
        for word in words {
            bytes.extend_from_slice(&word.to_ne_bytes());
        }
        stdin.write_all(&bytes).err()
    })
}

/// Runs the oracle with `args` and the file at `input` as its standard input (a worst-case file
/// of CORE-MATH, for `parse2`).
pub fn run_oracle_file(oracle: &Path, args: &[&str], input: &Path) -> Vec<u32> {
    let mut file = fs::File::open(input)
        .unwrap_or_else(|error| panic!("cannot open {}: {error}", input.display()));
    run_oracle_with(oracle, args, |stdin| std::io::copy(&mut file, stdin).err())
}

fn run_oracle_with(
    oracle: &Path,
    args: &[&str],
    feed: impl FnOnce(&mut std::process::ChildStdin) -> Option<std::io::Error>,
) -> Vec<u32> {
    let (keep, results) = unnamed_file::open();
    let mut child = Command::new(oracle)
        .args(args)
        .arg(&results)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    // The C may print on every call: those pipes are read while the input is
    // written, so that no side fills a pipe and waits for the other.
    let stdout = child.stdout.take().unwrap();
    let stderr = child.stderr.take().unwrap();
    let stdout_thread = thread::spawn(move || read_pipe(stdout, "standard output"));
    let stderr_thread = thread::spawn(move || read_pipe(stderr, "standard error"));
    let write_error = {
        let mut stdin = child.stdin.take().unwrap();
        feed(&mut stdin)
    };
    let status = child.wait().unwrap();
    let out = stdout_thread.join().unwrap();
    let err = stderr_thread.join().unwrap();
    let log = [&out[..], &err[..]].concat();
    let tail = &log[log.len().saturating_sub(600)..];
    assert!(
        status.success(),
        "the oracle failed: {status:?}; the end of its output: {}",
        String::from_utf8_lossy(tail)
    );
    if let Some(error) = write_error {
        panic!("could not write the oracle's input: {error}");
    }
    let got = words_of(&fs::read(results).unwrap());
    drop(keep);
    got
}

fn read_pipe(mut pipe: impl Read, which: &str) -> Vec<u8> {
    let mut buf = Vec::new();
    pipe.read_to_end(&mut buf)
        .unwrap_or_else(|error| panic!("could not read the oracle's {which}: {error}"));
    buf
}

/// `bits` as a C hexadecimal floating-point literal (`%a`).
pub fn hex_float(bits: u32) -> String {
    let value = f32::from_bits(bits);
    if value.is_nan() {
        return format!("nan({bits:#010x})");
    }
    let sign = if bits >> 31 != 0 { "-" } else { "" };
    if value.is_infinite() {
        return format!("{sign}inf");
    }
    let exponent = i64::from((bits >> 23) & 0xff);
    let mantissa = u64::from(bits & 0x7f_ffff);
    // The significand has 23 bits: 24 binary digits after the point, in hex.
    let digits = format!("{:06x}", mantissa << 1);
    let digits = digits.trim_end_matches('0');
    let point = if digits.is_empty() { "" } else { "." };
    if exponent == 0 && mantissa == 0 {
        return format!("{sign}0x0p+0");
    }
    let (lead, exponent) = if exponent == 0 {
        (0, -126)
    } else {
        (1, exponent - 127)
    };
    format!("{sign}0x{lead}{point}{digits}p{exponent:+}")
}

pub fn is_nan(bits: u32) -> bool {
    bits & 0x7fff_ffff > 0x7f80_0000
}

/// Whether two results are equal: the same bits, or both NaN.
pub fn same(a: u32, b: u32) -> bool {
    a == b || (is_nan(a) && is_nan(b))
}

/// The NaN rule of the port (src/nan.rs): a NaN result is the first signaling NaN argument,
/// else the first NaN argument, with its quiet bit set, its sign and payload kept, or, when no
/// argument is a NaN, the positive quiet NaN with zero payload. The C does not follow it (its NaN
/// bits are the target's), so the comparison with the C, which takes any NaN for any NaN, cannot
/// check it. `None` where `result` follows the rule, or the bits the rule requires. The bits are
/// written out here, not taken from the crate, so that a change to the crate's constant, its
/// quieting or its order fails here.
pub fn nan_rule(arguments: &[u32], result: u32) -> Option<u32> {
    if !is_nan(result) {
        return None;
    }
    let signaling = |argument: u32| is_nan(argument) && argument & (1 << 22) == 0;
    let required = arguments
        .iter()
        .find(|&&argument| signaling(argument))
        .or_else(|| arguments.iter().find(|&&argument| is_nan(argument)))
        .map_or(0x7fc0_0000, |&argument| argument | (1 << 22));
    (result != required).then_some(required)
}

#[test]
fn the_nan_rule_takes_a_signaling_nan_first_then_the_first_nan_quieted_or_the_default_nan() {
    let default = 0x7fc0_0000;
    // An invalid operation: only the default NaN passes.
    assert_eq!(nan_rule(&[0xbf80_0000], default), None);
    assert_eq!(nan_rule(&[0xbf80_0000], 0xffc0_0000), Some(default));
    // A NaN argument: itself, quieted, sign and payload kept.
    let signaling = 0xff80_0123;
    assert_eq!(nan_rule(&[signaling], 0xffc0_0123), None);
    assert_eq!(nan_rule(&[signaling], default), Some(0xffc0_0123));
    assert_eq!(nan_rule(&[0x7fc0_0001], 0x7fc0_0001), None);
    // A quiet and a signaling NaN: the signaling one, quieted, in either place.
    let quiet = 0x7fc0_0001;
    for arguments in [[quiet, signaling], [signaling, quiet]] {
        assert_eq!(nan_rule(&arguments, 0xffc0_0123), None);
        assert_eq!(nan_rule(&arguments, quiet), Some(0xffc0_0123));
    }
    // Two quiet NaNs, or two signaling ones: the first.
    let other_quiet = 0xffc0_0456;
    assert_eq!(nan_rule(&[quiet, other_quiet], quiet), None);
    assert_eq!(nan_rule(&[quiet, other_quiet], other_quiet), Some(quiet));
    let other_signaling = 0x7fa0_0000;
    assert_eq!(nan_rule(&[other_signaling, signaling], 0x7fe0_0000), None);
    assert_eq!(
        nan_rule(&[other_signaling, signaling], 0xffc0_0123),
        Some(0x7fe0_0000)
    );
    // A number is not a NaN result, whatever the arguments; a NaN result with no NaN argument is
    // the default NaN.
    assert_eq!(nan_rule(&[0xff80_0123], 0x3f80_0000), None);
    assert_eq!(nan_rule(&[0x3f80_0000, 0x4000_0000], default), None);
    assert_eq!(nan_rule(&[0x3f80_0000, 0x4000_0000], quiet), Some(default));
}

#[test]
fn a_float_is_written_as_the_c_writes_it() {
    assert_eq!(hex_float(0x3f80_0000), "0x1p+0");
    assert_eq!(hex_float(0xc2b1_7218), "-0x1.62e43p+6");
    assert_eq!(hex_float(1), "0x0.000002p-126");
    assert_eq!(hex_float(0x0080_0000), "0x1p-126");
    assert_eq!(hex_float(0), "0x0p+0");
    assert_eq!(hex_float(0x7f80_0000), "inf");
}

#[test]
fn only_sixteen_oracle_cases_hold_their_inputs_at_once() {
    assert_eq!(
        ORACLE_CASES_AT_ONCE, 16,
        "the check runs sixteen tests at a time"
    );
}

/// The number of distinct inputs among the input set (the set repeats inputs
/// that two of its groups both produce), by bit pattern: `arity` words each.
pub fn distinct_inputs(inputs: &[u32], arity: usize) -> usize {
    inputs
        .chunks(arity)
        .collect::<std::collections::HashSet<_>>()
        .len()
}

/// The arguments of an input as C hexadecimal floating-point literals, `x=...` for one argument, `first=... second=...` for two (in the C's order).
pub fn describe_arguments(arguments: &[u32]) -> String {
    let names: &[&str] = if arguments.len() == 1 {
        &["x"]
    } else {
        &["first", "second"]
    };
    arguments
        .iter()
        .zip(names)
        .map(|(&bits, name)| format!("{name}={}", hex_float(bits)))
        .collect::<Vec<_>>()
        .join(" ")
}
