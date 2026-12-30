//! The timing program of the binary32 math benchmark (benchmarks/math/run32.sh),
//! the Rust side of benchmarks/math/perf32.c, which it mirrors operation for
//! operation: the same fixed-seed inputs from a function's usual domain
//! (CORE-MATH's src/generic/NAME/random_under_test.h, drawn in double and
//! converted to float), generated before the timing, and the same loops as
//! CORE-MATH's support/perf_common.h.
//!
//! perf32 FUNCTION MODE LO_BITS HI_BITS [LO2_BITS HI2_BITS] COUNT REPEAT SAMPLES [ROUNDING]
//!
//! A function of two arguments takes the domain of the second after that of the first: the
//! first arguments of all the inputs are drawn, then the second ones, from the same generator.
//!
//! ROUNDING is nearest (the default), upward, downward or towardzero, the mode
//! of `NAME_with`, or one of those followed by `+status` (`upward+status`),
//! which calls `NAME_status` and keeps its status. The hardware mode stays
//! round-to-nearest: the crate takes the mode as a type. Registering a function
//! in tests/support/functions32.rs is all it takes for this program to time it
//! in every mode.
//!
//! MODE is `throughput` (independent calls) or `latency` (each call's input
//! depends on the previous result). Prints one JSON line: the result digest of
//! the inputs (FNV-1a over the bits of every result) and one ns per call for
//! each sample, after a warm-up sample.

#![deny(unsafe_code, clippy::undocumented_unsafe_blocks)]
#[allow(unsafe_code)]
#[path = "../benchmarks/math/thread_clock.rs"]
mod thread_clock;

use core_math_rs::Status;
use std::cell::Cell;
use std::hint::black_box;

/// The binary32 functions that take a rounding mode, one line each (shared with
/// the oracle and the tests of the exception flags).
#[macro_use]
#[path = "../tests/support/functions32.rs"]
mod functions;

/// The same splitmix64 as perf32.c.
struct Rng(u64);

impl Rng {
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
}

/// The arguments of a call: one for a function of one argument (the second is not read), two
/// for a function of two.
type Arguments = [f32; 2];

fn digest(f: impl Fn(Arguments) -> f32, inputs: &[Arguments]) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    for &x in inputs {
        h = (h ^ u64::from(f(x).to_bits())).wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

#[inline(always)]
fn throughput(f: impl Fn(Arguments) -> f32, inputs: &[Arguments], repeat: usize) -> u64 {
    let mut acc = 0u32;
    for _ in 0..repeat {
        for &x in inputs {
            acc ^= f(x).to_bits();
        }
    }
    u64::from(acc)
}

#[inline(always)]
fn latency(f: impl Fn(Arguments) -> f32, inputs: &[Arguments], repeat: usize) -> u64 {
    let mut acc = 0.0f32;
    for _ in 0..repeat {
        for &x in inputs {
            acc = f([x[0] + 0.0 * acc, x[1]]);
        }
    }
    u64::from(acc.to_bits())
}

fn run(
    f: impl Fn(Arguments) -> f32 + Copy,
    mode: &str,
    inputs: &[Arguments],
    repeat: usize,
    samples: usize,
) -> (u64, Vec<f64>, u64) {
    let kernel = |inputs: &[Arguments]| match mode {
        "throughput" => throughput(f, inputs, repeat),
        "latency" => latency(f, inputs, repeat),
        _ => panic!("unknown mode {mode}"),
    };
    let result_digest = digest(f, inputs);
    let mut sink = black_box(kernel(inputs)); // warm-up
    let mut times = Vec::new();
    for _ in 0..samples {
        let start = thread_clock::now();
        sink ^= black_box(kernel(black_box(inputs)));
        let elapsed = thread_clock::now().checked_sub(start).unwrap() as f64;
        times.push(elapsed / (inputs.len() * repeat) as f64);
    }
    (result_digest, times, sink)
}

/// The result of a function that also returns a status, with the status folded
/// into `seen` the way a caller that tests the flags would (the optimizer would
/// otherwise drop its computation): one OR per flag.
#[inline(always)]
fn with_status(seen: &Cell<u8>, (result, status): (f32, Status)) -> f32 {
    let flags = u8::from(status.contains(Status::INEXACT))
        | u8::from(status.contains(Status::UNDERFLOW)) << 1
        | u8::from(status.contains(Status::OVERFLOW)) << 2
        | u8::from(status.contains(Status::INVALID)) << 3;
    seen.set(seen.get() | flags);
    result
}

/// The time of one function of the registry in one rounding. The shape of a
/// line of the registry (`One` or `Two`) picks the closure timed, which is the
/// function itself, as a call written by hand would be.
macro_rules! run_nearest {
    (One, $f:path, $($rest:expr),+) => { run(|x| $f(x[0]), $($rest),+) };
    (Two, $f:path, $($rest:expr),+) => { run(|x| $f(x[0], x[1]), $($rest),+) };
}

macro_rules! run_mode {
    (One, ($f:ident), $r:ty, $($rest:expr),+) => { run(|x| core_math_rs::$f::<$r>(x[0]), $($rest),+) };
    (Two, ($f:ident), $r:ty, $($rest:expr),+) => { run(|x| core_math_rs::$f::<$r>(x[0], x[1]), $($rest),+) };
}

macro_rules! run_status {
    (One, ($f:ident), $r:ty, $seen:expr, $($rest:expr),+) => {
        run(|x| with_status($seen, core_math_rs::$f::<$r>(x[0])), $($rest),+)
    };
    (Two, ($f:ident), $r:ty, $seen:expr, $($rest:expr),+) => {
        run(|x| with_status($seen, core_math_rs::$f::<$r>(x[0], x[1])), $($rest),+)
    };
}

macro_rules! arity_of_shape {
    (One) => {
        1
    };
    (Two) => {
        2
    };
}

macro_rules! registered {
    ($($name:ident: $mc:ident($($mf:ident),+), $sc:ident($($sf:ident),+);)*) => {
        /// The digest, the times and the sink of a function of the registry in
        /// `rounding` (a mode, with or without `+status`); `None` for another
        /// function.
        fn run_registered(
            name: &str,
            rounding: &str,
            mode: &str,
            inputs: &[Arguments],
            repeat: usize,
            samples: usize,
            seen: &Cell<u8>,
        ) -> Option<(u64, Vec<f64>, u64)> {
            match name {
                $(stringify!($name) => Some(match rounding {
                    "nearest" => run_nearest!($mc, core_math_rs::$name, mode, inputs, repeat, samples),
                    "upward" => run_mode!($mc, ($($mf),+), core_math_rs::Upward, mode, inputs, repeat, samples),
                    "downward" => run_mode!($mc, ($($mf),+), core_math_rs::Downward, mode, inputs, repeat, samples),
                    "towardzero" => run_mode!($mc, ($($mf),+), core_math_rs::TowardZero, mode, inputs, repeat, samples),
                    "nearest+status" => run_status!($sc, ($($sf),+), core_math_rs::Nearest, seen, mode, inputs, repeat, samples),
                    "upward+status" => run_status!($sc, ($($sf),+), core_math_rs::Upward, seen, mode, inputs, repeat, samples),
                    "downward+status" => run_status!($sc, ($($sf),+), core_math_rs::Downward, seen, mode, inputs, repeat, samples),
                    "towardzero+status" => run_status!($sc, ($($sf),+), core_math_rs::TowardZero, seen, mode, inputs, repeat, samples),
                    other => panic!("unknown rounding {other}"),
                }),)*
                _ => None,
            }
        }
    };
}

for_each_function32!(registered);

/// The number of arguments of a function of the registry.
macro_rules! arities {
    ($($name:ident: $mc:ident($($mf:ident),+), $sc:ident($($sf:ident),+);)*) => {
        fn arity(name: &str) -> usize {
            match name {
                $(stringify!($name) => arity_of_shape!($mc),)*
                _ => panic!("unknown function {name}"),
            }
        }
    };
}

for_each_function32!(arities);

fn main() {
    let args: Vec<String> = std::env::args().collect();
    assert!(
        args.len() >= 4,
        "usage: perf32 FUNCTION MODE LO_BITS HI_BITS [LO2_BITS HI2_BITS] COUNT REPEAT SAMPLES [ROUNDING]"
    );
    let name = &args[1];
    let mode = &args[2];
    // The domains of the arguments come first: two words for each.
    let first = 3 + 2 * arity(name);
    assert!(
        args.len() == first + 3 || args.len() == first + 4,
        "usage: perf32 FUNCTION MODE LO_BITS HI_BITS [LO2_BITS HI2_BITS] COUNT REPEAT SAMPLES [ROUNDING]"
    );
    let rounding = args.get(first + 3).map_or("nearest", |s| s.as_str());
    let bits = |text: &String| f32::from_bits(u32::from_str_radix(text, 16).unwrap());
    let domain = |k: usize| {
        (
            f64::from(bits(&args[3 + 2 * k])),
            f64::from(bits(&args[4 + 2 * k])),
        )
    };
    let (count, repeat, samples): (usize, usize, usize) = (
        args[first].parse().unwrap(),
        args[first + 1].parse().unwrap(),
        args[first + 2].parse().unwrap(),
    );
    let mut rng = Rng(0x434f_5245_4d41_5448);
    let mut inputs: Vec<Arguments> = vec![[0.0; 2]; count];
    // The first arguments of all the inputs, then the second ones (a function of two).
    for k in 0..arity(name) {
        let (lo, hi) = domain(k);
        for input in &mut inputs {
            input[k] =
                (lo + (hi - lo) * ((rng.next_u64() >> 11) as f64 / (1u64 << 53) as f64)) as f32;
        }
    }
    let seen = Cell::new(0u8);
    let (digest, times, sink) =
        match run_registered(name, rounding, mode, &inputs, repeat, samples, &seen) {
            Some(result) => result,
            None => panic!("unknown function {name}"),
        };
    black_box(seen.get());
    let times: Vec<String> = times.iter().map(|t| format!("{t:.4}")).collect();
    println!(
        "{{\"impl\":\"rust\",\"function\":\"{name}\",\"mode\":\"{mode}\",\"rounding\":\"{rounding}\",\"count\":{count},\"repeat\":{repeat},\"digest\":\"{digest:016x}\",\"sink\":\"{sink:016x}\",\"samples_ns\":[{}]}}",
        times.join(",")
    );
}
