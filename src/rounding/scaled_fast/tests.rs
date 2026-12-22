//! Unit tests for `round_pair_scaled_fast`: exact agreement with
//! `round_pair_scaled` and `c_test`, plus boundary checks for every constant
//! in its guard.

use super::super::tests::{Rng, fits, reference, split};
use super::super::{Downward, Nearest, TowardZero, Upward, c_test, round_pair_scaled};
use super::*;

/// The error bound of log's main fast path (`0x1.b6p-69`).
const MAIN: f64 = f64::from_bits(0x3bab_6000_0000_0000);

fn exact<R: Rounding>(fh: f64, fl: f64, delta: f64) -> Option<f64> {
    let terms: Vec<_> = [fh, fl, delta]
        .into_iter()
        .map(split)
        .filter(|t| t.0 != 0)
        .collect();
    let q = terms.iter().map(|t| t.1).min().unwrap();
    if !fits(&terms, q) {
        return None;
    }
    let m: i128 = terms.iter().map(|&(m, qq)| m << (qq - q)).sum();
    Some(reference(m, q, R::MODE))
}

fn on_the_grid(fh: f64, fl: f64, delta: f64) -> bool {
    exact::<Upward>(fh, fl, delta).map(f64::to_bits)
        == exact::<Downward>(fh, fl, delta).map(f64::to_bits)
}

fn check<R: Rounding>(fh: f64, fl: f64, eps: f64) -> bool {
    let Some(r) = round_pair_scaled_fast::<R>(fh, fl, eps) else {
        return false;
    };
    assert_eq!(
        round_pair_scaled::<R>(fh, fl, eps).map(f64::to_bits),
        Some(r.to_bits()),
        "{:?}: fh {:#018x} fl {:#018x} eps {:#018x}: round_pair_scaled disagrees",
        R::MODE,
        fh.to_bits(),
        fl.to_bits(),
        eps.to_bits()
    );
    assert_eq!(
        c_test::<R>(fh, fl, eps).map(f64::to_bits),
        Some(r.to_bits()),
        "{:?}: fh {:#018x} fl {:#018x} eps {:#018x}: c_test disagrees",
        R::MODE,
        fh.to_bits(),
        fl.to_bits(),
        eps.to_bits()
    );
    for delta in [-eps, -0.5 * eps, 0.0, 0.5 * eps, eps] {
        let Some(want) = exact::<R>(fh, fl, delta) else {
            continue;
        };
        if on_the_grid(fh, fl, delta) {
            continue;
        }
        assert_eq!(
            want.to_bits(),
            r.to_bits(),
            "{:?}: fh {:#018x} fl {:#018x} delta {delta:e}",
            R::MODE,
            fh.to_bits(),
            fl.to_bits()
        );
    }
    true
}

fn check_all(fh: f64, fl: f64, eps: f64) -> [bool; 3] {
    [
        check::<Upward>(fh, fl, eps),
        check::<Downward>(fh, fl, eps),
        check::<TowardZero>(fh, fl, eps),
    ]
}

fn random_fh(rng: &mut Rng, min_exp: u64, span: u64) -> f64 {
    let exp = min_exp + rng.next() % span;
    let mantissa = match rng.next() % 5 {
        0 => rng.next() % 4,
        1 => (1 << 52) - 1 - rng.next() % 4,
        _ => rng.next() & ((1 << 52) - 1),
    };
    let sign = (rng.next() & 1) << 63;
    f64::from_bits(sign | (exp << 52) | mantissa)
}

#[test]
fn a_certain_directed_result_matches_scaled_and_c_test() {
    let mut rng = Rng(0xfa57_5ca1ed);
    let (mut total, mut settled) = (0u32, [0u32; 3]);
    for _ in 0..100_000 {
        let fh = random_fh(&mut rng, u64::from(FAST_MIN_EXP), u64::from(FAST_EXP_SPAN));
        let fl = ((rng.next() >> 11) as f64 / (1u64 << 53) as f64 - 0.5) * (FAST_FL_BOUND * 1.9);
        check_all(fh, fl, MAIN);
    }
    // In log's typical non-tiny binades [2^-9, 2^10), nearly every input settles.
    for _ in 0..100_000 {
        let exp = 1014 + rng.next() % 19;
        let mantissa = rng.next() & ((1 << 52) - 1);
        let sign = (rng.next() & 1) << 63;
        let fh = f64::from_bits(sign | (exp << 52) | mantissa);
        let fl = ((rng.next() >> 11) as f64 / (1u64 << 53) as f64 - 0.5) * (FAST_FL_BOUND * 1.9);
        total += 1;
        for (count, hit) in settled.iter_mut().zip(check_all(fh, fl, MAIN)) {
            *count += u32::from(hit);
        }
    }
    for count in settled {
        assert!(count * 100 > total * 95, "only {count} of {total} settled");
    }
}

#[test]
fn nearest_matches_c_test() {
    let mut rng = Rng(0xfa57_0001);
    for _ in 0..50_000 {
        let fh = random_fh(&mut rng, 1000, 30);
        let fl = ((rng.next() >> 11) as f64 / (1u64 << 53) as f64 - 0.5) * 2e-6;
        assert_eq!(
            round_pair_scaled_fast::<Nearest>(fh, fl, MAIN).map(f64::to_bits),
            c_test::<Nearest>(fh, fl, MAIN).map(f64::to_bits)
        );
    }
}

#[test]
fn power_of_two_and_other_binade_are_refused() {
    let fh = f64::from_bits(1.0f64.to_bits() - 1);
    assert!(round_pair_scaled_fast::<Upward>(fh, 3e-16, MAIN).is_none());
    assert!(round_pair_scaled_fast::<Downward>(1.0, -3e-16, MAIN).is_none());
    assert!(round_pair_scaled_fast::<Downward>(1.0, 1.1e-16, MAIN).is_none());
    assert!(round_pair_scaled_fast::<Upward>(-1.0, 0.3e-16, MAIN).is_none());
}

#[test]
fn guard_boundaries_are_enforced() {
    let fh_min = f64::from_bits((u64::from(FAST_MIN_EXP) << 52) | 0x8_0000_0000_0000);
    let fh_below_min = f64::from_bits((u64::from(FAST_MIN_EXP - 1) << 52) | 0x8_0000_0000_0000);
    let fh_max =
        f64::from_bits((u64::from(FAST_MIN_EXP + FAST_EXP_SPAN - 1) << 52) | 0x8_0000_0000_0000);
    let fh_above_max =
        f64::from_bits((u64::from(FAST_MIN_EXP + FAST_EXP_SPAN) << 52) | 0x8_0000_0000_0000);

    // At the accepted exponent edges, a clean interior fl settles in all modes.
    for fh in [fh_min, -fh_min, fh_max, -fh_max] {
        let gap = f64::from_bits((fh.to_bits() & (0x7ff << 52)) - (52 << 52));
        let fl = 0.5 * gap;
        assert!(round_pair_scaled_fast::<Upward>(fh, fl, FAST_MIN_EPS).is_some());
        assert!(round_pair_scaled_fast::<Downward>(fh, fl, FAST_MIN_EPS).is_some());
        assert!(round_pair_scaled_fast::<TowardZero>(fh, fl, FAST_MIN_EPS).is_some());
    }

    // Just outside the exponent window, all directed modes refuse even when fl
    // is interior to a gap and round_pair_scaled would settle.
    for fh in [
        fh_below_min,
        -fh_below_min,
        fh_above_max,
        -fh_above_max,
        0.0,
        -0.0,
        f64::from_bits(1),
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NAN,
    ] {
        let fl = if fh.is_finite() && fh.abs() >= 1e-10 {
            let gap = f64::from_bits((fh.to_bits() & (0x7ff << 52)) - (52 << 52));
            0.25 * gap
        } else {
            0.0
        };
        assert_eq!(round_pair_scaled_fast::<Upward>(fh, fl, MAIN), None);
        assert_eq!(round_pair_scaled_fast::<Downward>(fh, fl, MAIN), None);
        assert_eq!(round_pair_scaled_fast::<TowardZero>(fh, fl, MAIN), None);
    }

    // fl boundary: interior just below FAST_FL_BOUND settles; at/above
    // FAST_FL_BOUND (including an interior fl where round_pair_scaled settles)
    // or non-finite refuses.
    let quarter_gap = f64::from_bits(0x3c90_0000_0000_0000); // 0.25 * gap(1.5)
    let fl_below = FAST_FL_BOUND - quarter_gap;
    let fl_above = FAST_FL_BOUND + quarter_gap;
    for fl in [fl_below, -fl_below] {
        assert!(round_pair_scaled_fast::<Upward>(1.5, fl, FAST_MIN_EPS).is_some());
        assert!(round_pair_scaled_fast::<Downward>(1.5, fl, FAST_MIN_EPS).is_some());
        assert!(round_pair_scaled_fast::<TowardZero>(1.5, fl, FAST_MIN_EPS).is_some());
    }
    for fl in [
        FAST_FL_BOUND,
        -FAST_FL_BOUND,
        fl_above,
        -fl_above,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NAN,
    ] {
        assert_eq!(round_pair_scaled_fast::<Upward>(1.5, fl, MAIN), None);
        assert_eq!(round_pair_scaled_fast::<Downward>(1.5, fl, MAIN), None);
        assert_eq!(round_pair_scaled_fast::<TowardZero>(1.5, fl, MAIN), None);
    }

    // eps boundary: at FAST_MIN_EPS settles; one ulp below, zero, negative, or NaN refuses.
    let eps_below = f64::from_bits(FAST_MIN_EPS.to_bits() - 1);
    let fl = f64::from_bits(0x3c90_0000_0000_0000); // quarter gap at 1.5
    assert!(round_pair_scaled_fast::<Upward>(1.5, fl, FAST_MIN_EPS).is_some());
    assert!(round_pair_scaled_fast::<Downward>(1.5, fl, FAST_MIN_EPS).is_some());
    assert!(round_pair_scaled_fast::<TowardZero>(1.5, fl, FAST_MIN_EPS).is_some());
    for eps in [eps_below, 0.0, -FAST_MIN_EPS, f64::NAN] {
        assert_eq!(round_pair_scaled_fast::<Upward>(1.5, fl, eps), None);
        assert_eq!(round_pair_scaled_fast::<Downward>(1.5, fl, eps), None);
        assert_eq!(round_pair_scaled_fast::<TowardZero>(1.5, fl, eps), None);
    }
}
