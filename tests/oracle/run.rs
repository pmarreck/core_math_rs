//! Running the oracle program (tests/oracle/oracle.c) and the small helpers
//! the comparisons share.

use super::{MANTISSA, SIGN};
use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};
use std::process::Command;

/// What the oracle writes for an input on which the C function gave up.
pub const BAILED: u64 = 0x7ff0_dead_0c0d_e001;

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

/// Runs the oracle with `args` and the file `input` as its standard input; its
/// results come back through the file `results`, which it writes and nothing
/// else does. What the C prints on standard output and error is captured
/// apart, and shown when the run fails.
pub fn run_oracle(oracle: &Path, args: &[&str], input: &Path, results: &Path) -> Vec<u64> {
    let output = Command::new(oracle)
        .args(args)
        .arg(results)
        .stdin(File::open(input).unwrap())
        .output()
        .unwrap();
    let log = [&output.stdout[..], &output.stderr[..]].concat();
    let tail = &log[log.len().saturating_sub(600)..];
    assert!(
        output.status.success(),
        "the oracle failed: {:?}; the end of its output: {}",
        output.status,
        String::from_utf8_lossy(tail)
    );
    bits_of(&fs::read(results).unwrap())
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

/// Writes `words` as native-endian 64-bit integers to the file `path`, which
/// is what the oracle reads on its standard input.
pub fn write_words(path: &Path, words: &[u64]) {
    let mut writer = BufWriter::new(File::create(path).unwrap());
    for bits in words {
        writer.write_all(&bits.to_ne_bytes()).unwrap();
    }
    writer.flush().unwrap();
}
