//! The vector families of the helpers round_sum, round_product and round_pair (src/rounding.rs): per mode and arguments, the
//! values the code computes (the result, a NaN written `nan`; for round_pair whether it gives a result). The tests hold the files to
//! the code; the proof check holds them to the lemmas.

use super::{Rng, check, mode_of, offset, values as every_family};
use crate::rounding::{
    Downward, Rounding, RoundingMode, TowardZero, Upward, round_pair, round_product, round_sum,
};

const ROUND_SUM: &str = include_str!("../../tests/proofs/vectors/round_sum.txt");
const ROUND_PRODUCT: &str = include_str!("../../tests/proofs/vectors/round_product.txt");
const ROUND_SUM_STEP: &str = include_str!("../../tests/proofs/vectors/round_sum_step.txt");
const ROUND_PRODUCT_STEP: &str = include_str!("../../tests/proofs/vectors/round_product_step.txt");
const ROUND_PAIR: &str = include_str!("../../tests/proofs/vectors/round_pair.txt");

/// What round_sum computes. A NaN is written `nan`: its bits are not part of
/// any claim (LLVM does not fix them, and SMT-LIB has one NaN).
fn round_sum_values<R: Rounding>(ab: u64, bb: u64) -> String {
    let sum = round_sum::<R>(f64::from_bits(ab), f64::from_bits(bb));
    if sum.is_nan() {
        "result=nan".to_string()
    } else {
        format!("result={:016x}", sum.to_bits())
    }
}

/// What round_product computes, a NaN written `nan` (as for round_sum).
fn round_product_values<R: Rounding>(ab: u64, bb: u64) -> String {
    let product = round_product::<R>(f64::from_bits(ab), f64::from_bits(bb));
    if product.is_nan() {
        "result=nan".to_string()
    } else {
        format!("result={:016x}", product.to_bits())
    }
}

/// What round_pair computes: whether it gives a result, and the result.
fn round_pair_values<R: Rounding>(fh: u64, fl: u64, eps: u64) -> String {
    let (fh, fl, eps) = (f64::from_bits(fh), f64::from_bits(fl), f64::from_bits(eps));
    match round_pair::<R>(fh, fl, eps) {
        Some(r) => format!("some=true ub={:016x}", r.to_bits()),
        None => "some=false".to_string(),
    }
}

/// What the family computes on `args`, the values that end a vector line; `None` for another family.
pub(super) fn values(family: &str, mode: RoundingMode, args: &[u64]) -> Option<String> {
    Some(match (family, mode, args) {
        ("round_pair", RoundingMode::Upward, &[fh, fl, eps]) => {
            round_pair_values::<Upward>(fh, fl, eps)
        }
        ("round_pair", RoundingMode::Downward, &[fh, fl, eps]) => {
            round_pair_values::<Downward>(fh, fl, eps)
        }
        ("round_pair", RoundingMode::TowardZero, &[fh, fl, eps]) => {
            round_pair_values::<TowardZero>(fh, fl, eps)
        }
        ("round_product" | "round_product_step", RoundingMode::Upward, &[a, b]) => {
            round_product_values::<Upward>(a, b)
        }
        ("round_product" | "round_product_step", RoundingMode::Downward, &[a, b]) => {
            round_product_values::<Downward>(a, b)
        }
        ("round_product" | "round_product_step", RoundingMode::TowardZero, &[a, b]) => {
            round_product_values::<TowardZero>(a, b)
        }
        ("round_sum" | "round_sum_step", RoundingMode::Upward, &[a, b]) => {
            round_sum_values::<Upward>(a, b)
        }
        ("round_sum" | "round_sum_step", RoundingMode::Downward, &[a, b]) => {
            round_sum_values::<Downward>(a, b)
        }
        ("round_sum" | "round_sum_step", RoundingMode::TowardZero, &[a, b]) => {
            round_sum_values::<TowardZero>(a, b)
        }
        _ => return None,
    })
}

#[test]
fn the_round_sum_vectors_are_what_the_code_computes() {
    let (_, lines) = check("round_sum", ROUND_SUM);
    let nan = ROUND_SUM.matches("result=nan").count();
    assert!(
        lines >= 900 && nan >= 30,
        "round_sum vectors: {lines} lines, {nan} of them NaN"
    );
}

#[test]
fn the_round_product_vectors_are_what_the_code_computes() {
    let (_, lines) = check("round_product", ROUND_PRODUCT);
    let nan = ROUND_PRODUCT.matches("result=nan").count();
    let subnormal = ROUND_PRODUCT
        .lines()
        .filter(|line| line.contains("result=000") || line.contains("result=800"))
        .count();
    assert!(
        lines >= 900 && nan >= 30 && subnormal >= 100,
        "round_product vectors: {lines} lines, {nan} NaN, {subnormal} subnormal or zero"
    );
}

/// The lemmas round_sum_step_* and round_product_step_* state the code with the branch-free step
/// (rounding/step.rs); their vectors are the same lines as the round_sum and round_product ones,
/// which the code computes too.
#[test]
fn the_step_versions_of_the_round_sum_and_round_product_vectors_are_what_the_code_computes() {
    let (_, sums) = check("round_sum_step", ROUND_SUM_STEP);
    let (_, products) = check("round_product_step", ROUND_PRODUCT_STEP);
    assert!(
        sums >= 300 && products >= 300,
        "{sums} sum lines, {products} product lines"
    );
}

#[test]
fn the_round_pair_vectors_are_what_the_code_computes() {
    let (some, none) = check("round_pair", ROUND_PAIR);
    assert!(
        some >= 200 && none >= 200,
        "round_pair vectors: {some} with a result, {none} without"
    );
}

/// Prints the families' fresh vectors (see `write_vectors`).
pub(super) fn write(modes: &[&str; 3]) {
    let modes = *modes;
    // round_sum: the special values against each other (zeros, NaN,
    // infinities, the least and largest doubles), operands of opposite signs
    // near the largest double, near cancellation, and any two doubles
    let special = [
        0.0,
        -0.0,
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::from_bits(1),
        -f64::from_bits(1),
        f64::MIN_POSITIVE,
        -f64::MIN_POSITIVE,
        f64::MAX,
        -f64::MAX,
        1.0,
        -1.0,
    ];
    let mut pairs: Vec<(f64, f64)> = Vec::new();
    for &a in &special {
        for &b in &special {
            pairs.push((a, b));
        }
    }
    let mut rng = Rng(0x726f_756e_6473_756d);
    for _ in 0..60 {
        let a = f64::from_bits((0x7fb + rng.next() % 5) << 52 | rng.next() >> 12);
        let b = f64::from_bits((0x7f0 + rng.next() % 16) << 52 | rng.next() >> 12);
        pairs.push((a, -b));
        pairs.push((-b, a));
    }
    for _ in 0..60 {
        let a = f64::from_bits((rng.next() & !(1u64 << 63)) % (0x7ff << 52));
        let b = f64::from_bits(a.to_bits() + 1 + rng.next() % 4);
        pairs.push((a, -b));
    }
    for _ in 0..71 {
        let (a, b) = (f64::from_bits(rng.next()), f64::from_bits(rng.next()));
        if a.is_finite() && b.is_finite() {
            pairs.push((a, b));
        }
    }
    for (a, b) in pairs {
        for mode in modes {
            let (ab, bb) = (a.to_bits(), b.to_bits());
            println!(
                "round_sum {mode} {ab:016x} {bb:016x} {}",
                every_family("round_sum", mode_of(mode), &[ab, bb])
            );
        }
    }
    // round_product: the special values against each other, products that
    // underflow (to zero, to a subnormal, near 2^-969), subnormal operands,
    // products near overflow, and any two doubles
    let mut pairs: Vec<(f64, f64)> = Vec::new();
    for &a in &special {
        for &b in &special {
            pairs.push((a, b));
        }
    }
    let mut rng = Rng(0x0070_726f_6475_6374);
    let sign = |rng: &mut Rng| if rng.next() & 1 == 0 { 1.0 } else { -1.0 };
    for _ in 0..90 {
        // exponents summing to between -1140 and -940
        let ea = 200 + rng.next() % 600;
        let eb = 1106 - ea - rng.next() % 200; // biased: the sum of the exponents is -940 - (0..200)
        let a = sign(&mut rng) * f64::from_bits(ea << 52 | rng.next() >> 12);
        let b = sign(&mut rng) * f64::from_bits(eb << 52 | rng.next() >> 12);
        pairs.push((a, b));
    }
    for _ in 0..40 {
        let subnormal = sign(&mut rng) * f64::from_bits(rng.next() % (1 << 52) + 1);
        let a = sign(&mut rng) * f64::from_bits((1023 + rng.next() % 120) << 52 | rng.next() >> 12);
        pairs.push((subnormal, a));
    }
    for _ in 0..40 {
        // exponents summing to between 1000 and 1030
        let ea = 1023 + 400 + rng.next() % 200;
        let eb = 1023 + 1000 + rng.next() % 30 - (ea - 1023);
        let a = sign(&mut rng) * f64::from_bits(ea << 52 | rng.next() >> 12);
        let b = sign(&mut rng) * f64::from_bits(eb << 52 | rng.next() >> 12);
        pairs.push((a, b));
    }
    for _ in 0..61 {
        let (a, b) = (f64::from_bits(rng.next()), f64::from_bits(rng.next()));
        if a.is_finite() && b.is_finite() {
            pairs.push((a, b));
        }
    }
    for (a, b) in pairs {
        for mode in modes {
            let (ab, bb) = (a.to_bits(), b.to_bits());
            println!(
                "round_product {mode} {ab:016x} {bb:016x} {}",
                every_family("round_product", mode_of(mode), &[ab, bb])
            );
        }
    }
    // round_pair: fh in [1, 2), near either end of the middle it takes (1 + 2^-11
    // and 2 - 2^-11, on both sides) or anywhere; eps of its callers (exp, exp2
    // and exp10), from 2^-62 to 2^-54, or from 2^-54 to 2^-14; fl a few half gaps from a multiple of
    // 2^-53 (where the test fails), there exactly, or small; then the edges of
    // its conditions: eps just below 2^-62, a negative eps (the counterexample
    // SMT found when the conditions were not checked), NaN, and |fl| + 2 eps at
    // the bound 2.441e-4, just below and just above it, of either sign
    let mut rng = Rng(0x726f_756e_6470_6169);
    let margin = f64::from_bits(0x3f40_0000_0000_0000);
    let ends = [(1.0 + margin).to_bits(), (2.0 - margin).to_bits()];
    let callers = [
        0x3c12_7000_0000_0000,
        0x3c10_0000_0000_0000,
        0x3c10_0303_9c86_61a6,
    ];
    let half_gap = f64::from_bits(0x3ca0_0000_0000_0000);
    let mut triples: Vec<(f64, f64, f64)> = Vec::new();
    for _ in 0..300 {
        let fh = match rng.next() % 4 {
            0 => f64::from_bits(ends[(rng.next() % 2) as usize] - 2 + rng.next() % 5),
            _ => f64::from_bits(0x3ff0_0000_0000_0000 | rng.next() >> 12),
        };
        let eps = match rng.next() % 4 {
            0 | 1 => f64::from_bits(callers[(rng.next() % 3) as usize]),
            2 => f64::from_bits((0x3c1 + rng.next() % 8) << 52 | rng.next() >> 12),
            _ => f64::from_bits((0x3c9 + rng.next() % 0x28) << 52 | rng.next() >> 12),
        };
        let near = (rng.next() % 9) as f64 * half_gap - 4.0 * half_gap;
        // a significand of random bits, so that fh + fl is off the grid of doubles
        let small = f64::from_bits(0x3f10_0000_0000_0000 | rng.next() >> 12);
        let fl = match rng.next() % 4 {
            0 => near + offset(&mut rng, 4.0 * eps),
            1 => near,
            _ => offset(&mut rng, small),
        };
        triples.push((fh, fl, eps));
    }
    let below = f64::from_bits(0x3c0f_ffff_ffff_ffff);
    let counterexample = (
        f64::from_bits(0x3ff0_0201_8000_0000),
        f64::from_bits(0x8000_0000_000a_0000),
        f64::from_bits(0x8000_0000_000f_fffe),
    );
    triples.extend([
        (1.5, 0.0, below),
        counterexample,
        (1.5, f64::NAN, 1e-18),
        (1.5, 0.0, f64::NAN),
    ]);
    triples.extend([
        (f64::NAN, 0.0, 1e-18),
        (1.5, f64::INFINITY, 1e-18),
        (1.5, 0.0, f64::INFINITY),
    ]);
    let bound = 2.441e-4_f64;
    for (fh, eps) in [(1.25, 3e-19), (1.75, 3e-19), (1.375, 1e-9)] {
        let at = bound - 2.0 * eps;
        let at = (0..8)
            .map(|k| f64::from_bits(at.to_bits() - 4 + k))
            .find(|fl| fl.abs() + 2.0 * eps == bound)
            .unwrap();
        for fl in [
            at,
            f64::from_bits(at.to_bits() - 1),
            f64::from_bits(at.to_bits() + 1),
        ] {
            triples.push((fh, fl, eps));
            triples.push((fh, -fl, eps));
        }
    }
    for (fh, fl, eps) in triples {
        for mode in modes {
            let (hb, lb, eb) = (fh.to_bits(), fl.to_bits(), eps.to_bits());
            println!(
                "round_pair {mode} {hb:016x} {lb:016x} {eb:016x} {}",
                every_family("round_pair", mode_of(mode), &[hb, lb, eb])
            );
        }
    }
}
