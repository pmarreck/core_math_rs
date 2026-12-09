//! The timing program of the math benchmark (benchmarks/math/run.sh), the
//! Rust side of benchmarks/math/perf.c, which it mirrors operation for
//! operation: the same fixed-seed inputs from a function's usual domain
//! (CORE-MATH's src/generic/NAME/random_under_test.h), generated before the
//! timing, and the same loops as CORE-MATH's support/perf_common.h.
//!
//! perf FUNCTION MODE LO_BITS HI_BITS [LO2_BITS HI2_BITS] COUNT REPEAT SAMPLES [ROUNDING]
//!
//! ROUNDING (for the functions of the registry tests/support/functions.rs only)
//! is nearest (the default), upward, downward or towardzero, the mode of
//! `NAME_with`, or one of those followed by `+status` (`upward+status`), which
//! calls `NAME_status` and keeps its status. The hardware mode stays
//! round-to-nearest: the crate takes the mode as a type. Registering a function
//! there is all it takes for this program to time it in every mode.
//!
//! A function of two arguments takes pairs, the first value drawn from the
//! first domain and then the second from the second (as CORE-MATH's
//! perf_bivariate.c draws them), and its latency loop feeds the previous result
//! into the first argument.
//!
//! MODE is `throughput` (independent calls) or `latency` (each call's input
//! depends on the previous result). Prints one JSON line: the result digest
//! of the inputs (FNV-1a over the bits of every result) and one ns per call
//! for each sample, after a warm-up sample.

use core_math_rs::{
    RoundingUnproven, Status, acos, acosh, asin, asinh, atan, atan2, atanh, cos, cosh, erf, erfc,
    log2, log10, pow, sinh, tan, tanh,
};
use std::cell::Cell;
use std::hint::black_box;
use std::time::Instant;

/// The functions that take a rounding mode, one line each (shared with the
/// oracle and the tests of the exception flags).
#[macro_use]
#[path = "../tests/support/functions.rs"]
mod functions;

/// The same splitmix64 as perf.c.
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

/// Input `i`: the first and the second argument (the second is 0 for a
/// function of one argument, `S` = 1).
#[inline(always)]
fn pair<const S: usize>(inputs: &[f64], i: usize) -> (f64, f64) {
    (inputs[S * i], if S == 2 { inputs[S * i + 1] } else { 0.0 })
}

fn digest<const S: usize>(f: impl Fn(f64, f64) -> f64, inputs: &[f64]) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    for i in 0..inputs.len() / S {
        let (x, y) = pair::<S>(inputs, i);
        h = (h ^ f(x, y).to_bits()).wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

#[inline(always)]
fn throughput<const S: usize>(f: impl Fn(f64, f64) -> f64, inputs: &[f64], repeat: usize) -> u64 {
    let mut acc = 0u64;
    for _ in 0..repeat {
        for i in 0..inputs.len() / S {
            let (x, y) = pair::<S>(inputs, i);
            acc ^= f(x, y).to_bits();
        }
    }
    acc
}

#[inline(always)]
fn latency<const S: usize>(f: impl Fn(f64, f64) -> f64, inputs: &[f64], repeat: usize) -> u64 {
    let mut acc = 0.0f64;
    for _ in 0..repeat {
        for i in 0..inputs.len() / S {
            let (x, y) = pair::<S>(inputs, i);
            acc = f(x + 0.0 * acc, y);
        }
    }
    acc.to_bits()
}

fn run<const S: usize>(
    f: impl Fn(f64, f64) -> f64 + Copy,
    mode: &str,
    inputs: &[f64],
    repeat: usize,
    samples: usize,
) -> (u64, Vec<f64>, u64) {
    let kernel = |inputs: &[f64]| match mode {
        "throughput" => throughput::<S>(f, inputs, repeat),
        "latency" => latency::<S>(f, inputs, repeat),
        _ => panic!("unknown mode {mode}"),
    };
    let result_digest = digest::<S>(f, inputs);
    let mut sink = black_box(kernel(inputs)); // warm-up
    let mut times = Vec::new();
    for _ in 0..samples {
        let start = Instant::now();
        sink ^= black_box(kernel(black_box(inputs)));
        let elapsed = start.elapsed().as_secs_f64() * 1e9;
        times.push(elapsed / ((inputs.len() / S) * repeat) as f64);
    }
    (result_digest, times, sink)
}

/// The result of a function that also returns a status, with the status
/// folded into `seen` the way a caller that tests the flags would (the
/// optimizer would otherwise drop its computation): one OR per flag.
#[inline(always)]
fn with_status(seen: &Cell<u8>, (result, status): (f64, Status)) -> f64 {
    let flags = u8::from(status.contains(Status::INEXACT))
        | u8::from(status.contains(Status::UNDERFLOW)) << 1
        | u8::from(status.contains(Status::OVERFLOW)) << 2
        | u8::from(status.contains(Status::INVALID)) << 3;
    seen.set(seen.get() | flags);
    result
}

/// [`with_status`] for a function that can give up on an input (its error
/// carries the closest result it reached, with no flags). Used by the lines of
/// the registry whose status can give up, if any.
#[allow(dead_code)]
#[inline(always)]
fn with_try_status(seen: &Cell<u8>, result: Result<(f64, Status), RoundingUnproven>) -> f64 {
    with_status(
        seen,
        result.unwrap_or_else(|e| (e.approximation(), Status::NONE)),
    )
}

/// The time of one function of the registry in one rounding. The shape of a
/// line of the registry (`One`, `Two`, `TryTwo` for the function with a mode,
/// `One`, `Two`, `TryOne`, `TryTwo` for the one with status) picks the closure
/// timed, which is the function itself, as a call written by hand would be.
macro_rules! run_nearest {
    (One, $f:path, $($rest:expr),+) => { run::<1>(|x, _| $f(x), $($rest),+) };
    (Two, $f:path, $($rest:expr),+) => { run::<2>($f, $($rest),+) };
    (TryTwo, $f:path, $($rest:expr),+) => { run::<2>($f, $($rest),+) };
}

macro_rules! run_mode {
    (One, ($f:ident), $r:ty, $($rest:expr),+) => {
        run::<1>(|x, _| core_math_rs::$f::<$r>(x), $($rest),+)
    };
    (Two, ($f:ident), $r:ty, $($rest:expr),+) => {
        run::<2>(core_math_rs::$f::<$r>, $($rest),+)
    };
    (TryTwo, ($try:ident, $f:ident), $r:ty, $($rest:expr),+) => {
        run::<2>(core_math_rs::$f::<$r>, $($rest),+)
    };
}

macro_rules! run_status {
    (One, ($f:ident), $r:ty, $seen:expr, $($rest:expr),+) => {
        run::<1>(|x, _| with_status($seen, core_math_rs::$f::<$r>(x)), $($rest),+)
    };
    (Two, ($f:ident), $r:ty, $seen:expr, $($rest:expr),+) => {
        run::<2>(|x, y| with_status($seen, core_math_rs::$f::<$r>(x, y)), $($rest),+)
    };
    (TryOne, ($f:ident), $r:ty, $seen:expr, $($rest:expr),+) => {
        run::<1>(|x, _| with_try_status($seen, core_math_rs::$f::<$r>(x)), $($rest),+)
    };
    (TryTwo, ($f:ident), $r:ty, $seen:expr, $($rest:expr),+) => {
        run::<2>(|x, y| with_try_status($seen, core_math_rs::$f::<$r>(x, y)), $($rest),+)
    };
}

/// The number of arguments of a shape of the registry.
macro_rules! shape_arity {
    (One) => {
        1
    };
    (Two) => {
        2
    };
    (TryOne) => {
        1
    };
    (TryTwo) => {
        2
    };
}

macro_rules! registered {
    ($($name:ident: $mc:ident($($mf:ident),+), $sc:ident($($sf:ident),+);)*) => {
        /// The functions that take a rounding mode.
        const WITH_MODES: &[&str] = &[$(stringify!($name)),*];

        /// The number of arguments of a function of the registry.
        fn registered_arity(name: &str) -> Option<usize> {
            match name {
                $(stringify!($name) => Some(shape_arity!($mc)),)*
                _ => None,
            }
        }

        /// The digest, the times and the sink of a function of the registry
        /// in `rounding` (a mode, with or without `+status`); `None` for
        /// another function.
        fn run_registered(
            name: &str,
            rounding: &str,
            mode: &str,
            inputs: &[f64],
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

for_each_function!(registered);

/// The number of arguments of a function.
fn arity(name: &str) -> usize {
    registered_arity(name).unwrap_or(match name {
        "atan2" => 2,
        "pow" => 2,
        _ => 1,
    })
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let name = args.get(1).expect(
        "usage: perf FUNCTION MODE LO_BITS HI_BITS [LO2_BITS HI2_BITS] COUNT REPEAT SAMPLES",
    );
    let arity = arity(name);
    assert!(
        args.len() == 6 + 2 * arity || args.len() == 7 + 2 * arity,
        "usage: perf FUNCTION MODE LO_BITS HI_BITS [LO2_BITS HI2_BITS] COUNT REPEAT SAMPLES [ROUNDING]"
    );
    let rounding = args.get(6 + 2 * arity).map_or("nearest", |s| s.as_str());
    assert!(
        rounding == "nearest" || WITH_MODES.contains(&name.as_str()),
        "only {} take a rounding mode here",
        WITH_MODES.join(", ")
    );
    let mode = &args[2];
    let domain = |k: usize| {
        let bits = |text: &String| f64::from_bits(u64::from_str_radix(text, 16).unwrap());
        (bits(&args[3 + 2 * k]), bits(&args[4 + 2 * k]))
    };
    let (count, repeat, samples): (usize, usize, usize) = (
        args[3 + 2 * arity].parse().unwrap(),
        args[4 + 2 * arity].parse().unwrap(),
        args[5 + 2 * arity].parse().unwrap(),
    );
    let mut rng = Rng(0x434f_5245_4d41_5448);
    let mut inputs = Vec::with_capacity(arity * count);
    for _ in 0..count {
        for k in 0..arity {
            let (lo, hi) = domain(k);
            inputs.push(lo + (hi - lo) * ((rng.next_u64() >> 11) as f64 / (1u64 << 53) as f64));
        }
    }
    let seen = Cell::new(0u8);
    let (digest, times, sink) =
        match run_registered(name, rounding, mode, &inputs, repeat, samples, &seen) {
            Some(result) => result,
            None => match name.as_str() {
                "acos" => run::<1>(|x, _| acos(x), mode, &inputs, repeat, samples),
                "asin" => run::<1>(|x, _| asin(x), mode, &inputs, repeat, samples),
                "atan" => run::<1>(|x, _| atan(x), mode, &inputs, repeat, samples),
                "atan2" => run::<2>(atan2, mode, &inputs, repeat, samples),
                "log2" => run::<1>(|x, _| log2(x), mode, &inputs, repeat, samples),
                "sinh" => run::<1>(|x, _| sinh(x), mode, &inputs, repeat, samples),
                "cosh" => run::<1>(|x, _| cosh(x), mode, &inputs, repeat, samples),
                "tanh" => run::<1>(|x, _| tanh(x), mode, &inputs, repeat, samples),
                "atanh" => run::<1>(|x, _| atanh(x), mode, &inputs, repeat, samples),
                "asinh" => run::<1>(|x, _| asinh(x), mode, &inputs, repeat, samples),
                "acosh" => run::<1>(|x, _| acosh(x), mode, &inputs, repeat, samples),
                "log10" => run::<1>(|x, _| log10(x), mode, &inputs, repeat, samples),
                "erf" => run::<1>(|x, _| erf(x), mode, &inputs, repeat, samples),
                "erfc" => run::<1>(|x, _| erfc(x), mode, &inputs, repeat, samples),
                "cos" => run::<1>(|x, _| cos(x), mode, &inputs, repeat, samples),
                "tan" => run::<1>(|x, _| tan(x), mode, &inputs, repeat, samples),
                "pow" => run::<2>(pow, mode, &inputs, repeat, samples),
                _ => panic!("unknown function {name}"),
            },
        };
    black_box(seen.get());
    let times: Vec<String> = times.iter().map(|t| format!("{t:.4}")).collect();
    println!(
        "{{\"impl\":\"rust\",\"function\":\"{name}\",\"mode\":\"{mode}\",\"rounding\":\"{rounding}\",\"count\":{count},\"repeat\":{repeat},\"digest\":\"{digest:016x}\",\"sink\":\"{sink:016x}\",\"samples_ns\":[{}]}}",
        times.join(",")
    );
}
