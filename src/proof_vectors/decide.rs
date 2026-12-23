//! The vector family of `decide_exact` (the lemmas decide_exact_*.smt2 of tests/proofs): per mode and the bits of `fh`, `fl` and
//! `eps`, whether the exact step decides (`some`) and its `result`. A line also holds the copy of `decide_exact` of `sinpi`
//! to the same values (both copies are anchored by the lemmas).
//!
//! The tests hold the file to the code; the proof check (tests/proofs/vectors.sh) holds each line to the lemmas' definitions.

use super::{Rng, check, mode_of, offset, values as every_family};
use crate::rounding::{Downward, RoundingMode, TowardZero, Upward, decide_exact};
use crate::sinpi::decide_exact as sinpi_decide_exact;

const DECIDE_EXACT: &str = include_str!("../../tests/proofs/vectors/decide_exact.txt");

/// The values of `decide_exact` of the mode, from both of its copies, which must agree.
fn decide_exact_values(mode: RoundingMode, fh: u64, fl: u64, eps: u64) -> Option<String> {
    let (fh, fl, eps) = (f64::from_bits(fh), f64::from_bits(fl), f64::from_bits(eps));
    let (shared, sinpi) = match mode {
        RoundingMode::Upward => (
            decide_exact::<Upward>(fh, fl, eps),
            sinpi_decide_exact::<Upward>(fh, fl, eps),
        ),
        RoundingMode::Downward => (
            decide_exact::<Downward>(fh, fl, eps),
            sinpi_decide_exact::<Downward>(fh, fl, eps),
        ),
        RoundingMode::TowardZero => (
            decide_exact::<TowardZero>(fh, fl, eps),
            sinpi_decide_exact::<TowardZero>(fh, fl, eps),
        ),
        RoundingMode::Nearest => return None,
    };
    assert_eq!(
        shared.map(f64::to_bits),
        sinpi.map(f64::to_bits),
        "the two copies of decide_exact differ at {fh:e} {fl:e} {eps:e}"
    );
    Some(match shared {
        Some(r) => format!("some=true result={:016x}", r.to_bits()),
        None => "some=false".to_string(),
    })
}

/// What the family computes on `args`, the values that end a vector line; `None` for another family.
pub(super) fn values(family: &str, mode: RoundingMode, args: &[u64]) -> Option<String> {
    match (family, args) {
        ("decide_exact", &[fh, fl, eps]) => decide_exact_values(mode, fh, fl, eps),
        _ => None,
    }
}

#[test]
fn the_decide_exact_vectors_are_what_the_code_computes() {
    let (some, none) = check("decide_exact", DECIDE_EXACT);
    // both outcomes, in some number, and the pairs near the ends of the range
    let large = DECIDE_EXACT
        .lines()
        .filter(|line| line.contains(" 7fcf") || line.contains(" 7fef") || line.contains(" ffef"))
        .count();
    assert!(
        some >= 120 && none >= 300 && large >= 6,
        "decide_exact vectors: {some} that decide, {none} that decline, {large} near the largest doubles"
    );
}

/// The tail of Fast2Sum, as the code takes it.
fn tail(fh: f64, fl: f64) -> f64 {
    let s = fh + fl;
    let (big, small) = if fh.abs() >= fl.abs() {
        (fh, fl)
    } else {
        (fl, fh)
    };
    small - (s - big)
}

/// Prints fresh vectors: pairs as the fast paths of sin have them, with `fl` smaller and larger than `fh` in magnitude, near cancellation,
/// with `eps` just below and just above the tail's magnitude (where the decision turns), and the pairs of the special values, the
/// largest doubles and the pair near 2^1022 whose TwoSum tail overflowed.
pub(super) fn write(modes: &[&str; 3]) {
    let mut rng = Rng(0x6465_6369_6465_7861);
    let mut triples: Vec<(f64, f64, f64)> = Vec::new();
    for _ in 0..120 {
        let fh = f64::from_bits((1023 - 1 - rng.next() % 13) << 52 | rng.next() >> 12)
            * if rng.next() & 1 == 0 { 1.0 } else { -1.0 };
        let fl = match rng.next() % 4 {
            0 => offset(&mut rng, fh.abs() * f64::from_bits(0x3ca0_0000_0000_0000)),
            1 => offset(&mut rng, 1.0) * fh.abs(),
            2 => {
                -fh * f64::from_bits(0x3ff0_0000_0000_0000 + rng.next() % 8)
                    + offset(&mut rng, fh.abs() * 1e-17)
            }
            _ => f64::from_bits(rng.next() & !(1 << 63) & 0x3fef_ffff_ffff_ffff) * 1e-5,
        };
        let e = tail(fh, fl).abs();
        let eps = match rng.next() % 4 {
            0 => f64::from_bits(e.to_bits().saturating_sub(1)),
            1 => f64::from_bits(e.to_bits() + 1),
            2 => e,
            _ => f64::from_bits(0x3bfd_e000_0000_0000),
        };
        triples.push((fh, fl, eps));
        // the same pair the other way round: the larger operand second
        triples.push((fl, fh, eps));
    }
    let max = f64::MAX;
    let near_2_1022 = (
        f64::from_bits(0x7fcf_ffff_ffff_fffe),
        -max,
        f64::from_bits(0x3cb0_0000_0000_0000),
    );
    triples.extend([
        (max, max, 1.0),
        (-max, -max, 0.0),
        (max, max / 2.0, 1.0),
        (max, 1e292, 1.0),
        (max, -max / 4.0, 1.0),
        near_2_1022,
        (-near_2_1022.0, max, near_2_1022.2),
        (f64::NAN, 1.0, 1e-18),
        (1.0, f64::NAN, 1e-18),
        (1.0, 1e-17, f64::NAN),
        (f64::INFINITY, 1.0, 1e-18),
        (1.0, f64::NEG_INFINITY, 1e-18),
        (f64::INFINITY, f64::NEG_INFINITY, 0.0),
        (0.0, 1e-20, 1e-30),
        (-0.0, 0.0, 0.0),
        (1.0, 1e-17, f64::INFINITY),
        (1.0, 1e-17, -1.0),
        (f64::MIN_POSITIVE, f64::from_bits(1), 0.0),
        (f64::from_bits(3), f64::from_bits(1), 0.0),
        (1.0, f64::from_bits(1), 0.0),
        (1.0, -f64::from_bits(1), 0.0),
    ]);
    for (fh, fl, eps) in triples {
        for mode in modes {
            let (hb, lb, eb) = (fh.to_bits(), fl.to_bits(), eps.to_bits());
            println!(
                "decide_exact {mode} {hb:016x} {lb:016x} {eb:016x} {}",
                every_family("decide_exact", mode_of(mode), &[hb, lb, eb])
            );
        }
    }
}
