//! The vector families of rsqrt's and cbrt's fast paths (rsqrt_biased, cbrt_biased): per mode and per pair of
//! arguments, whether the path is taken, its result, and for cbrt the C's test on it. The tests hold the files to the code; the proof
//! check holds them to the lemmas.

use super::{Rng, check, mode_of, offset, values as every_family};
use crate::cbrt;
use crate::rounding::{Downward, Rounding, RoundingMode, TowardZero, Upward};
use crate::rsqrt;

const RSQRT: &str = include_str!("../../tests/proofs/vectors/rsqrt_biased.txt");
const CBRT: &str = include_str!("../../tests/proofs/vectors/cbrt_biased.txt");

/// The values rsqrt's fast path computes, as a vector line ends.
fn rsqrt_values<R: Rounding>(rb: u64, db: u64) -> String {
    match rsqrt::fast_sum::<R>(f64::from_bits(rb), f64::from_bits(db)).0 {
        Some(result) => format!("fast=true biased={:016x}", result.to_bits()),
        None => "fast=false".to_string(),
    }
}

/// The values cbrt's fast path computes, and the C's test on its result.
fn cbrt_values<R: Rounding>(yb: u64, db: u64) -> String {
    let (y, dy) = (f64::from_bits(yb), f64::from_bits(db));
    match cbrt::fast_sum::<R>(y, dy) {
        // OFF[rm] is 0 in the directed modes
        Some(y1) => {
            let second = cbrt::first_test(y, y1, dy, 0.0).1;
            format!("fast=true y1={:016x} second={second}", y1.to_bits())
        }
        None => "fast=false".to_string(),
    }
}

/// What the family computes on `args`, the values that end a vector line; `None` for another family.
pub(super) fn values(family: &str, mode: RoundingMode, args: &[u64]) -> Option<String> {
    Some(match (family, mode, args) {
        ("rsqrt", RoundingMode::Upward, &[a, b]) => rsqrt_values::<Upward>(a, b),
        ("rsqrt", RoundingMode::Downward, &[a, b]) => rsqrt_values::<Downward>(a, b),
        ("rsqrt", RoundingMode::TowardZero, &[a, b]) => rsqrt_values::<TowardZero>(a, b),
        ("cbrt", RoundingMode::Upward, &[a, b]) => cbrt_values::<Upward>(a, b),
        ("cbrt", RoundingMode::Downward, &[a, b]) => cbrt_values::<Downward>(a, b),
        ("cbrt", RoundingMode::TowardZero, &[a, b]) => cbrt_values::<TowardZero>(a, b),
        _ => return None,
    })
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

/// Prints the families' fresh vectors (see `write_vectors`).
pub(super) fn write(modes: &[&str; 3]) {
    let modes = *modes;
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
                every_family("rsqrt", mode_of(mode), &[rb, db])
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
                every_family("cbrt", mode_of(mode), &[yb, db])
            );
        }
    }
}
