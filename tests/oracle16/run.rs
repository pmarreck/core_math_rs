//! Running the oracle program (tests/oracle16/oracle16.c) and the small
//! helpers the comparisons share: the binary16 counterparts of
//! tests/oracle32/run.rs. The oracle reads its inputs (the bits of
//! binary16 values, as 16-bit native-endian words) on standard input and writes its
//! results to a path, an unnamed file (`tests/support/unnamed_file.rs`) so that
//! a killed run leaves nothing in a memory-backed temporary directory. At most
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

/// Every binary16 bit pattern, in order: the inputs of every comparison.
pub fn all_inputs() -> Vec<u16> {
    (0..=u16::MAX).collect()
}

/// The bits of the words of `bytes`, which must be a whole number of them.
pub fn words_of(bytes: &[u8]) -> Vec<u16> {
    let (words, rest) = bytes.as_chunks::<2>();
    assert!(
        rest.is_empty(),
        "the oracle wrote a partial word: {} bytes, the end of them: {:?}",
        bytes.len(),
        String::from_utf8_lossy(&bytes[bytes.len().saturating_sub(200)..])
    );
    words.iter().map(|word| u16::from_ne_bytes(*word)).collect()
}

/// Runs the oracle with `args` and `words` as its standard input. Results come
/// back through an unnamed file. What the C prints on standard output and error
/// is captured apart, and shown when the run fails.
pub fn run_oracle_words(oracle: &Path, args: &[&str], words: &[u16]) -> Vec<u16> {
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
        let mut bytes = Vec::with_capacity(2 * words.len());
        for word in words {
            bytes.extend_from_slice(&word.to_ne_bytes());
        }
        stdin.write_all(&bytes).err()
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
pub fn hex_float(bits: u16) -> String {
    if is_nan(bits) {
        return format!("nan({bits:#06x})");
    }
    let sign = if bits >> 15 != 0 { "-" } else { "" };
    let exponent = i64::from((bits >> 10) & 0x1f);
    let mantissa = u32::from(bits & 0x3ff);
    if exponent == 0x1f {
        return format!("{sign}inf");
    }
    // The significand has 10 bits: 12 binary digits after the point, in hex (three digits).
    let digits = format!("{:03x}", mantissa << 2);
    let digits = digits.trim_end_matches('0');
    let point = if digits.is_empty() { "" } else { "." };
    if exponent == 0 && mantissa == 0 {
        return format!("{sign}0x0p+0");
    }
    let (lead, exponent) = if exponent == 0 {
        (0, -14)
    } else {
        (1, exponent - 15)
    };
    format!("{sign}0x{lead}{point}{digits}p{exponent:+}")
}

pub fn is_nan(bits: u16) -> bool {
    bits & 0x7fff > 0x7c00
}

/// Whether two results are equal: the same bits, or both NaN.
pub fn same(a: u16, b: u16) -> bool {
    a == b || (is_nan(a) && is_nan(b))
}

/// The NaN rule of the port (src/nan.rs): a NaN result is the NaN argument
/// with its quiet bit set, its sign and payload kept, or, when the argument is
/// not a NaN, the positive quiet NaN with zero payload. The C does not follow
/// it (its NaN bits are the target's), so the comparison with the C, which takes
/// any NaN for any NaN, cannot check it. `None` where `result` follows the rule,
/// or the bits the rule requires. The bits are written out here, not taken from
/// the crate, so that a change to the crate's constant or its quieting fails
/// here.
pub fn nan_rule(argument: u16, result: u16) -> Option<u16> {
    if !is_nan(result) {
        return None;
    }
    let required = if is_nan(argument) {
        argument | (1 << 9)
    } else {
        0x7e00
    };
    (result != required).then_some(required)
}

#[test]
fn the_nan_rule_quiets_a_nan_argument_or_gives_the_default_nan() {
    let default = 0x7e00;
    // An invalid operation: only the default NaN passes.
    assert_eq!(nan_rule(0xbc00, default), None);
    assert_eq!(nan_rule(0xbc00, 0xfe00), Some(default));
    // A NaN argument: itself, quieted, sign and payload kept.
    assert_eq!(nan_rule(0xfc01, 0xfe01), None);
    assert_eq!(nan_rule(0xfc01, default), Some(0xfe01));
    assert_eq!(nan_rule(0x7e01, 0x7e01), None);
    // A number is not a NaN result, whatever the argument.
    assert_eq!(nan_rule(0xfc01, 0x3c00), None);
}

#[test]
fn a_value_is_written_as_the_c_writes_it() {
    assert_eq!(hex_float(0x3c00), "0x1p+0");
    assert_eq!(hex_float(0xc170), "-0x1.5cp+1");
    assert_eq!(hex_float(1), "0x0.004p-14");
    assert_eq!(hex_float(0x0400), "0x1p-14");
    assert_eq!(hex_float(0), "0x0p+0");
    assert_eq!(hex_float(0x7c00), "inf");
    assert_eq!(hex_float(0x7bff), "0x1.ffcp+15");
}

#[test]
fn only_sixteen_oracle_cases_hold_their_inputs_at_once() {
    assert_eq!(
        ORACLE_CASES_AT_ONCE, 16,
        "the check runs sixteen tests at a time"
    );
}

#[test]
fn the_inputs_are_all_65536_patterns() {
    let inputs = all_inputs();
    assert_eq!(inputs.len(), 65536);
    assert_eq!(inputs[0], 0);
    assert_eq!(inputs[65535], 0xffff);
    assert!(inputs.windows(2).all(|pair| pair[1] == pair[0] + 1));
}
