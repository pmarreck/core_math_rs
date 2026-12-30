//! The Rust side of the exhaustive campaign of the binary32 functions
//! (tools/exhaustive32/run.sh): every one of the 2^32 inputs of a function in
//! each rounding mode, with the result and the exception flags, compared with
//! CORE-MATH's C (tests/oracle32/oracle32.c) by digests of chunks of 2^24 inputs.
//!
//! exhaustive32 digest MODE FUNCTION FIRST LAST
//!     for each chunk from FIRST to LAST, the line `oracle32 digest` prints for
//!     the C (see tests/oracle32/oracle32.c), followed by `rule=N`: how many NaN
//!     results of the chunk are not the bits the NaN rule of src/nan.rs gives
//!     (the argument quieted for a NaN argument, the default NaN otherwise).
//! exhaustive32 diff MODE FUNCTION CHUNK DUMP [MPFR]
//!     the inputs of one chunk where the port differs from the C, whose
//!     `oracle32 dump` of the chunk is in the file DUMP: one line each, with
//!     both results and flags and, if the MPFR program of the function (the
//!     adjudicator, tests/mpfr/univariate32.c) is given, MPFR's, and a verdict:
//!     `c-wrong` (the port is MPFR's), `port-wrong` (the C is MPFR's) or `both-wrong`.
//!     The last line counts the verdicts.
//!
//! MODE is nearest, upward, downward or towardzero. FUNCTION is a function
//! of tests/support/functions32.rs.

use core_math_rs::{Downward, Nearest, Rounding, Status, TowardZero, Upward};
use std::io::{Read, Write};
use std::process::{Command, Stdio};

#[macro_use]
#[path = "../tests/support/functions32.rs"]
mod functions;
#[path = "../tests/support/ports32.rs"]
mod ports;

use ports::StatusPort32;

type StatusFn = fn(f32) -> (f32, Status);

/// The function with status `name` in the mode `R`.
fn status_function<R: Rounding>(name: &str) -> StatusFn {
    macro_rules! lookup {
        ($($n:ident: $mc:ident($($mf:ident),+), $sc:ident($($sf:ident),+);)*) => {
            match name {
                $(stringify!($n) => match StatusPort32::$sc($(core_math_rs::$sf::<R>),+) {
                    StatusPort32::One(f) => f,
                    // 2^64 pairs cannot be compared one by one: the functions of two arguments
                    // rest on the oracle's worst cases, special and random pairs (tests/oracle32).
                    StatusPort32::Two(_) => panic!("{} has two arguments: no exhaustive campaign", stringify!($n)),
                },)*
                other => panic!("unknown function {other}"),
            }
        };
    }
    for_each_function32!(lookup)
}

fn function(name: &str, mode: &str) -> StatusFn {
    match mode {
        "nearest" => status_function::<Nearest>(name),
        "upward" => status_function::<Upward>(name),
        "downward" => status_function::<Downward>(name),
        "towardzero" => status_function::<TowardZero>(name),
        other => panic!("unknown rounding mode {other}"),
    }
}

/// The flags in the encoding of the oracle: one bit each, in IEEE 754's order.
fn word(status: Status) -> u32 {
    [
        Status::INVALID,
        Status::DIVIDE_BY_ZERO,
        Status::OVERFLOW,
        Status::UNDERFLOW,
        Status::INEXACT,
    ]
    .iter()
    .enumerate()
    .filter(|(_, flag)| status.contains(**flag))
    .fold(0, |word, (k, _)| word | 1 << k)
}

fn is_nan(bits: u32) -> bool {
    bits & 0x7fff_ffff > 0x7f80_0000
}

/// The bits the NaN rule gives for a NaN result of the input `x`.
fn nan_rule(x: u32) -> u32 {
    if is_nan(x) {
        x | 0x0040_0000
    } else {
        0x7fc0_0000
    }
}

const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;

fn digest(name: &str, mode: &str, first: u32, last: u32) {
    let f = function(name, mode);
    let stdout = std::io::stdout();
    for chunk in first..=last {
        let (mut h, mut nans, mut rule, mut count) = (FNV_OFFSET, 0u64, 0u64, [0u64; 5]);
        for i in 0..1u32 << 24 {
            let x = chunk << 24 | i;
            let (result, status) = f(f32::from_bits(x));
            let flags = word(status);
            let mut r = result.to_bits();
            if is_nan(r) {
                nans += 1;
                rule += u64::from(r != nan_rule(x));
                r = 0x7fc0_0000;
            }
            for (k, c) in count.iter_mut().enumerate() {
                *c += u64::from(flags >> k & 1);
            }
            h = (h ^ (u64::from(r) << 8 | u64::from(flags))).wrapping_mul(FNV_PRIME);
        }
        let mut out = stdout.lock();
        writeln!(
            out,
            "digest {name} {mode} {chunk} {h:016x} nan={nans} flags={},{},{},{},{} rule={rule}",
            count[0], count[1], count[2], count[3], count[4]
        )
        .unwrap();
        out.flush().unwrap();
    }
}

/// MPFR's result and flags for `inputs` in the mode: one pair per input.
fn mpfr(program: &str, mode: &str, inputs: &[u32]) -> Vec<(u32, u32)> {
    let index = ["nearest", "upward", "downward", "towardzero"]
        .iter()
        .position(|m| *m == mode)
        .unwrap();
    let mut child = Command::new(program)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    let lines: Vec<String> = inputs.iter().map(|x| format!("{x:08x}\n")).collect();
    let writer = std::thread::spawn(move || {
        for line in lines {
            stdin.write_all(line.as_bytes()).unwrap();
        }
    });
    let output = child.wait_with_output().unwrap();
    writer.join().unwrap();
    assert!(output.status.success(), "the MPFR program failed");
    let text = String::from_utf8(output.stdout).unwrap();
    text.lines()
        .map(|line| {
            let fields: Vec<&str> = line.split_whitespace().collect();
            assert_eq!(fields.len(), 9, "the MPFR program wrote {line}");
            (
                u32::from_str_radix(fields[1 + 2 * index], 16).unwrap(),
                fields[2 + 2 * index].parse().unwrap(),
            )
        })
        .collect()
}

fn diff(name: &str, mode: &str, chunk: u32, dump: &str, program: Option<&str>) {
    let f = function(name, mode);
    let mut bytes = Vec::new();
    std::fs::File::open(dump)
        .unwrap()
        .read_to_end(&mut bytes)
        .unwrap();
    assert_eq!(bytes.len(), 8 << 24, "the dump of a chunk has 2^24 inputs");
    let word_at = |k: usize| u32::from_ne_bytes(bytes[4 * k..4 * k + 4].try_into().unwrap());
    let mut differing = Vec::new();
    for i in 0..1u32 << 24 {
        let x = chunk << 24 | i;
        let (result, status) = f(f32::from_bits(x));
        let (port, port_flags) = (result.to_bits(), word(status));
        let (c, c_flags) = (word_at(2 * i as usize), word_at(2 * i as usize + 1));
        let same_result = port == c || (is_nan(port) && is_nan(c));
        if !same_result || port_flags != c_flags {
            differing.push((x, (port, port_flags), (c, c_flags)));
        }
    }
    let inputs: Vec<u32> = differing.iter().map(|d| d.0).collect();
    let reference = program.map(|p| mpfr(p, mode, &inputs));
    let (mut c_wrong, mut port_wrong, mut both_wrong, mut unadjudicated) = (0, 0, 0, 0);
    let equal =
        |a: (u32, u32), b: (u32, u32)| (a.0 == b.0 || (is_nan(a.0) && is_nan(b.0))) && a.1 == b.1;
    for (k, &(x, port, c)) in differing.iter().enumerate() {
        let verdict = match &reference {
            None => {
                unadjudicated += 1;
                "unadjudicated"
            }
            Some(reference) => {
                let m = reference[k];
                match (equal(port, m), equal(c, m)) {
                    (true, false) => {
                        c_wrong += 1;
                        "c-wrong"
                    }
                    (false, true) => {
                        port_wrong += 1;
                        "port-wrong"
                    }
                    _ => {
                        both_wrong += 1;
                        "both-wrong"
                    }
                }
            }
        };
        let m = reference.as_ref().map_or((0, 0), |r| r[k]);
        println!(
            "diff {name} {mode} x={x:#010x} port={:#010x}/{} c={:#010x}/{} mpfr={:#010x}/{} {verdict}",
            port.0, port.1, c.0, c.1, m.0, m.1
        );
    }
    println!(
        "diffs {name} {mode} chunk={chunk} differing={} c-wrong={c_wrong} port-wrong={port_wrong} both-wrong={both_wrong} unadjudicated={unadjudicated}",
        differing.len()
    );
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args
        .iter()
        .map(String::as_str)
        .collect::<Vec<_>>()
        .as_slice()
    {
        ["digest", mode, name, first, last] => {
            digest(name, mode, first.parse().unwrap(), last.parse().unwrap())
        }
        ["diff", mode, name, chunk, dump] => diff(name, mode, chunk.parse().unwrap(), dump, None),
        ["diff", mode, name, chunk, dump, program] => {
            diff(name, mode, chunk.parse().unwrap(), dump, Some(program))
        }
        _ => {
            eprintln!(
                "usage: exhaustive32 digest MODE FUNCTION FIRST LAST | diff MODE FUNCTION CHUNK DUMP [MPFR]"
            );
            std::process::exit(2);
        }
    }
}
