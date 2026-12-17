//! The vector families of the closed forms that replace one C operation in a
//! directed mode: `hypot_far` (hypot's `fma(0x1p-27, v, u)` for a far smaller
//! `v`, `hypot::far`) and `sincos_tiny` (sincos's `fma(x, -0x1p-54, x)` and
//! `fma(x, -x, 1.0)` for |x| < 2^-27, `sincos::tiny`).
//!
//! A line is the mode, the bits of the arguments (`u` and `v`; `x`) and the
//! values the code computes there (`result`; `sine` and `cosine`, the bits).
//! The lemmas of tests/proofs (hypot_far_*.smt2, sincos_tiny_*.smt2) define
//! the same closed forms and prove them equal to the fused multiply-add; the
//! proof check holds each line to their definitions, and the tests here hold
//! each line to the code.

use super::{Rng, check, mode_of};
use crate::hypot;
use crate::rounding::{Downward, RoundingMode, TowardZero, Upward};
use crate::sincos;

const HYPOT_FAR: &str = include_str!("../../tests/proofs/vectors/hypot_far.txt");
const SINCOS_TINY: &str = include_str!("../../tests/proofs/vectors/sincos_tiny.txt");

/// What a family computes on `args`, the values that end a vector line;
/// `None` for another family.
pub(super) fn values(family: &str, mode: RoundingMode, args: &[u64]) -> Option<String> {
    match (family, args) {
        ("hypot_far", &[u, v]) => {
            let (u, v) = (f64::from_bits(u), f64::from_bits(v));
            let result = match mode {
                RoundingMode::Upward => hypot::far::<Upward>(u, v),
                RoundingMode::Downward => hypot::far::<Downward>(u, v),
                RoundingMode::TowardZero => hypot::far::<TowardZero>(u, v),
                RoundingMode::Nearest => return None,
            };
            Some(format!("result={:016x}", result.to_bits()))
        }
        ("sincos_tiny", &[x]) => {
            let x = f64::from_bits(x);
            let (sine, cosine) = match mode {
                RoundingMode::Upward => sincos::tiny::<Upward>(x),
                RoundingMode::Downward => sincos::tiny::<Downward>(x),
                RoundingMode::TowardZero => sincos::tiny::<TowardZero>(x),
                RoundingMode::Nearest => return None,
            };
            Some(format!(
                "sine={:016x} cosine={:016x}",
                sine.to_bits(),
                cosine.to_bits()
            ))
        }
        _ => None,
    }
}

#[test]
fn the_hypot_far_vectors_are_what_the_code_computes() {
    let (_, lines) = check("hypot_far", HYPOT_FAR);
    // the largest u (where upward gives the infinity), a subnormal v, and each sign of the
    // difference of the mantissas at the threshold of 27 binades
    let largest = HYPOT_FAR.matches(" 7fefffffffffffff ").count();
    let subnormal = HYPOT_FAR
        .lines()
        .filter(|line| {
            line.split(' ')
                .nth(2)
                .is_some_and(|v| v.len() == 16 && v.starts_with("000"))
        })
        .count();
    assert!(
        lines >= 400 && largest >= 6 && subnormal >= 100,
        "hypot_far vectors: {lines} lines, {largest} at the largest u, {subnormal} with a subnormal v"
    );
}

#[test]
fn the_sincos_tiny_vectors_are_what_the_code_computes() {
    let (_, lines) = check("sincos_tiny", SINCOS_TINY);
    let zeros = SINCOS_TINY
        .lines()
        .filter(|line| line.contains(" 0000000000000000 ") || line.contains(" 8000000000000000 "))
        .count();
    let subnormal = SINCOS_TINY
        .lines()
        .filter(|line| {
            line.split(' ')
                .nth(1)
                .is_some_and(|x| x.starts_with("000") || x.starts_with("800"))
        })
        .count();
    assert!(
        lines >= 400 && zeros >= 6 && subnormal >= 150,
        "sincos_tiny vectors: {lines} lines, {zeros} zeros, {subnormal} subnormal"
    );
}

/// Prints fresh vector files (run with --ignored --nocapture): for hypot's far
/// branch, `u` of every exponent and `v` a few binades to far below it, around
/// the threshold of 27 binades, subnormal, and at the ends of the range; for
/// sincos's tiny range, every sign and exponent below 2^-27, the subnormals,
/// the zeros and the neighbors of the powers of two.
#[test]
#[ignore]
fn write_round2_vectors() {
    let mut rng = Rng(0x726f_756e_6432_6776);
    let modes = ["upward", "downward", "towardzero"];
    let mut rows: Vec<(u64, u64)> = Vec::new();
    for _ in 0..200 {
        let u = rng.next() & !(1 << 63) & !(0x7ff << 52) | (1 + rng.next() % 2046) << 52;
        let gap = 20 + rng.next() % 50;
        let field = (u >> 52) as i64 - gap as i64;
        let v = if field >= 1 {
            (field as u64) << 52 | rng.next() & ((1 << 52) - 1)
        } else {
            // a subnormal, from the least to the largest
            rng.next() & ((1 << (1 + rng.next() % 52)) - 1) | 1
        };
        rows.push((u, v));
    }
    // a subnormal v (its significand of every length) under a normal u of any exponent
    for _ in 0..120 {
        let u = (1 + rng.next() % 2046) << 52 | rng.next() & ((1 << 52) - 1);
        let v = rng.next() & ((1 << (1 + rng.next() % 52)) - 1) | 1;
        rows.push((u, v));
    }
    for k in 0..60 {
        let u = 0x3ff0_0000_0000_0000 | rng.next() & ((1 << 52) - 1);
        let v = (0x3ff - 20 - k % 14) << 52 | rng.next() & ((1 << 52) - 1);
        rows.push((u, v));
    }
    for v in [
        1,
        2,
        0x000f_ffff_ffff_ffff,
        0x0010_0000_0000_0000,
        0x3000_0000_0000_0000,
    ] {
        for u in [
            0x7fef_ffff_ffff_ffff,
            0x7fe0_0000_0000_0000,
            0x0010_0000_0000_0000,
            0x4000_0000_0000_0000,
        ] {
            rows.push((u, v));
        }
    }
    println!(
        "# hypot far branch (src/hypot/mod.rs, far): MODE U_BITS V_BITS result=BITS, from proof_vectors::round2::write_round2_vectors"
    );
    for (u, v) in rows {
        for mode in modes {
            println!(
                "{mode} {u:016x} {v:016x} {}",
                values("hypot_far", mode_of(mode), &[u, v]).unwrap()
            );
        }
    }
    println!("====");
    let mut xs: Vec<u64> = vec![
        0,
        1 << 63,
        1,
        (1 << 63) | 1,
        0x000f_ffff_ffff_ffff,
        0x0010_0000_0000_0000,
        0x3e3f_ffff_ffff_ffff,
        0x3e30_0000_0000_0000,
    ];
    for _ in 0..250 {
        let sign = (rng.next() & 1) << 63;
        let bits = match rng.next() % 4 {
            0 => rng.next() & ((1 << 52) - 1),
            1 => (1 + rng.next() % 0x3e3) << 52 | rng.next() & ((1 << 52) - 1),
            2 => (1 + rng.next() % 0x3e3) << 52,
            _ => rng.next() & ((1 << (1 + rng.next() % 52)) - 1),
        };
        xs.push(sign | bits);
    }
    println!(
        "# sincos tiny range (src/sincos/mod.rs, tiny): MODE X_BITS sine=BITS cosine=BITS, from proof_vectors::round2::write_round2_vectors"
    );
    for x in xs {
        for mode in modes {
            println!(
                "{mode} {x:016x} {}",
                values("sincos_tiny", mode_of(mode), &[x]).unwrap()
            );
        }
    }
}
