//! The concrete values that tie the lemmas of tests/proofs to the code.
//!
//! A lemma of tests/proofs restates a fast path of the crate in SMT-LIB.
//! Each line of a vector file gives a rounding mode, the bits of the fast
//! path's two arguments, and the values the Rust code computes from them
//! (whether the path is taken, its result, and for cbrt the C's test on it).
//! The tests here hold the files to the code; the proof check of ./test
//! (tests/proofs/run.sh) holds the same lines to the lemmas' definitions, so a
//! lemma that does not say what the code computes fails one of the two.
//! `write_vectors` (ignored) prints fresh files.

use crate::rounding::{Downward, Rounding, RoundingMode, TowardZero, Upward};

const RSQRT: &str = include_str!("../tests/proofs/vectors/rsqrt_biased.txt");
const CBRT: &str = include_str!("../tests/proofs/vectors/cbrt_biased.txt");

/// The values rsqrt's fast path computes, as a vector line ends.
fn rsqrt_values<R: Rounding>(rb: u64, db: u64) -> String {
    match crate::rsqrt::fast_sum::<R>(f64::from_bits(rb), f64::from_bits(db)).0 {
        Some(result) => format!("fast=true biased={:016x}", result.to_bits()),
        None => "fast=false".to_string(),
    }
}

/// The values cbrt's fast path computes, and the C's test on its result.
fn cbrt_values<R: Rounding>(yb: u64, db: u64) -> String {
    let (y, dy) = (f64::from_bits(yb), f64::from_bits(db));
    match crate::cbrt::fast_sum::<R>(y, dy) {
        // OFF[rm] is 0 in the directed modes
        Some(y1) => {
            let second = crate::cbrt::first_test(y, y1, dy, 0.0).1;
            format!("fast=true y1={:016x} second={second}", y1.to_bits())
        }
        None => "fast=false".to_string(),
    }
}

fn values(family: &str, mode: RoundingMode, a: u64, b: u64) -> String {
    match (family, mode) {
        ("rsqrt", RoundingMode::Upward) => rsqrt_values::<Upward>(a, b),
        ("rsqrt", RoundingMode::Downward) => rsqrt_values::<Downward>(a, b),
        ("rsqrt", RoundingMode::TowardZero) => rsqrt_values::<TowardZero>(a, b),
        ("cbrt", RoundingMode::Upward) => cbrt_values::<Upward>(a, b),
        ("cbrt", RoundingMode::Downward) => cbrt_values::<Downward>(a, b),
        ("cbrt", RoundingMode::TowardZero) => cbrt_values::<TowardZero>(a, b),
        _ => panic!("no vectors for {family} in {mode:?}"),
    }
}

fn mode_of(name: &str) -> RoundingMode {
    match name {
        "upward" => RoundingMode::Upward,
        "downward" => RoundingMode::Downward,
        "towardzero" => RoundingMode::TowardZero,
        _ => panic!("unknown mode {name}"),
    }
}

/// Every line of a vector file is what the code computes; returns how many
/// lines take the fast path and how many do not.
fn check(family: &str, text: &str) -> (usize, usize) {
    let (mut fast, mut slow) = (0, 0);
    for line in text
        .lines()
        .filter(|line| !line.starts_with('#') && !line.is_empty())
    {
        let mut fields = line.splitn(4, ' ');
        let mode = mode_of(fields.next().unwrap());
        let a = u64::from_str_radix(fields.next().unwrap(), 16).unwrap();
        let b = u64::from_str_radix(fields.next().unwrap(), 16).unwrap();
        let stated = fields.next().unwrap();
        let computed = values(family, mode, a, b);
        assert_eq!(
            stated, computed,
            "{family} vector {line}: the code computes {computed}"
        );
        if stated.starts_with("fast=true") {
            fast += 1;
        } else {
            slow += 1;
        }
    }
    (fast, slow)
}

#[test]
fn the_rsqrt_vectors_are_what_the_code_computes() {
    let (fast, slow) = check("rsqrt", RSQRT);
    // both sides of the path, in some number, or the lemma's transcription
    // check would miss half of it
    assert!(
        fast >= 300 && slow >= 100,
        "rsqrt vectors: {fast} fast, {slow} not"
    );
}

#[test]
fn the_cbrt_vectors_are_what_the_code_computes() {
    let (fast, slow) = check("cbrt", CBRT);
    assert!(
        fast >= 300 && slow >= 100,
        "cbrt vectors: {fast} fast, {slow} not"
    );
}

/// splitmix64
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
}

/// An offset of `scale` times a power of two from 2^-1 to 2^-60, either sign.
fn offset(rng: &mut Rng, scale: f64) -> f64 {
    let magnitude = scale * f64::from_bits((1022 - rng.next() % 60) << 52);
    if rng.next() & 1 == 0 {
        magnitude
    } else {
        -magnitude
    }
}

/// Prints fresh vector files (run with --ignored --nocapture, then split by
/// the family prefix): arguments on both sides of each condition of the fast
/// paths, and sums near the grid of doubles, where a wrong transcription of
/// the rounding would show.
#[test]
#[ignore]
fn write_vectors() {
    let modes = ["upward", "downward", "towardzero"];
    let mut rng = Rng(0x7072_6f6f_6676_6563);
    for _ in 0..300 {
        // r around rsqrt's range [2^-513, 2^538) and beyond its ends, its
        // fraction anywhere or near either end of the binade
        let field = 0x1f0 + rng.next() % (0x628 - 0x1f0);
        let fraction = match rng.next() % 4 {
            0 => rng.next() % 16,
            1 => (1u64 << 52) - 1 - rng.next() % 16,
            _ => rng.next() & ((1u64 << 52) - 1),
        };
        let r = f64::from_bits(field << 52 | fraction);
        let u = f64::from_bits(field.saturating_sub(52) << 52);
        // dr near a multiple of u (where the C's test fires), at a power of
        // two below u, or anywhere within 3.5 u (where the path is taken)
        let dr = match rng.next() % 5 {
            0 => (rng.next() % 11) as f64 * u - 5.0 * u + offset(&mut rng, u),
            1 => offset(&mut rng, u),
            2 => (rng.next() % 9) as f64 * u - 4.0 * u,
            _ => {
                ((rng.next() >> 11) as f64 * f64::from_bits(0x3ca0_0000_0000_0000) * 7.0 - 3.5) * u
            }
        };
        for mode in modes {
            let (rb, db) = (r.to_bits(), dr.to_bits());
            println!(
                "rsqrt {mode} {rb:016x} {db:016x} {}",
                values("rsqrt", mode_of(mode), rb, db)
            );
        }
    }
    for _ in 0..200 {
        // y in [1, 2) of either sign, sometimes near 1 or 2; dy a few gaps
        // from a double, or up to 2^-20
        let fraction = match rng.next() % 4 {
            0 => rng.next() % (1u64 << 33),
            1 => (1u64 << 52) - 1 - rng.next() % (1u64 << 33),
            _ => rng.next() & ((1u64 << 52) - 1),
        };
        let sign = (rng.next() & 1) << 63;
        let y = f64::from_bits(sign | 0x3ff << 52 | fraction);
        let g = f64::from_bits(0x3cb0_0000_0000_0000);
        let dy = match rng.next() % 3 {
            0 => (rng.next() % 9) as f64 * g - 4.0 * g + offset(&mut rng, g),
            1 => offset(&mut rng, f64::from_bits(0x3eb0_0000_0000_0000)),
            _ => (rng.next() % 9) as f64 * g - 4.0 * g,
        };
        for mode in modes {
            let (yb, db) = (y.to_bits(), dy.to_bits());
            println!(
                "cbrt {mode} {yb:016x} {db:016x} {}",
                values("cbrt", mode_of(mode), yb, db)
            );
        }
    }
}
