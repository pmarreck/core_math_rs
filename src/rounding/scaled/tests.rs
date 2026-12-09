//! `round_pair_scaled` against the exact value of `fh + fl + delta`, and
//! against the C's own test (`round_sum` of `fl + eps` and `fl - eps`).

use super::super::tests::{Rng, fits, reference, split};
use super::super::{Downward, Nearest, TowardZero, Upward, round_sum};
use super::*;

/// The error bound of log's main fast path (0x1.b6p-69).
const MAIN: f64 = f64::from_bits(0x3bab_6000_0000_0000);

/// `fh + fl + delta` rounded in the mode, exactly; `None` when the terms are
/// too far apart for the reference's integers.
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

/// The C's test: the two sums rounded in the mode, when they agree.
fn c_test<R: Rounding>(fh: f64, fl: f64, eps: f64) -> Option<f64> {
    let (ub, lb) = (round_sum::<R>(fh, fl + eps), round_sum::<R>(fh, fl - eps));
    (ub == lb).then_some(lb)
}

/// Whether `v` (a double-double plus `delta`) is a double, where the claim
/// does not apply.
fn on_the_grid(fh: f64, fl: f64, delta: f64) -> bool {
    exact::<Upward>(fh, fl, delta).map(f64::to_bits)
        == exact::<Downward>(fh, fl, delta).map(f64::to_bits)
}

/// Returns whether the test settled.
fn check<R: Rounding>(fh: f64, fl: f64, eps: f64) -> bool {
    let Some(r) = round_pair_scaled::<R>(fh, fl, eps) else {
        return false;
    };
    for delta in [-eps, -0.5 * eps, 0.3 * eps, 0.0, 0.5 * eps, eps] {
        let Some(want) = exact::<R>(fh, fl, delta) else {
            continue;
        };
        if on_the_grid(fh, fl, delta) {
            continue;
        }
        assert!(
            want.to_bits() == r.to_bits(),
            "{:?}: fh {:#018x} fl {:#018x} eps {eps:e} delta {delta:e}: got {:#018x}, exact {:#018x}",
            R::MODE,
            fh.to_bits(),
            fl.to_bits(),
            r.to_bits(),
            want.to_bits()
        );
    }
    assert_eq!(
        c_test::<R>(fh, fl, eps).map(f64::to_bits),
        Some(r.to_bits()),
        "{:?}: fh {:#018x} fl {:#018x}: the C's test disagrees",
        R::MODE,
        fh.to_bits(),
        fl.to_bits()
    );
    true
}

fn check_all(fh: f64, fl: f64, eps: f64) -> [bool; 3] {
    [
        check::<Upward>(fh, fl, eps),
        check::<Downward>(fh, fl, eps),
        check::<TowardZero>(fh, fl, eps),
    ]
}

/// A random double of either sign with an exponent in -9..=0 (the range where
/// the reference's integers hold the exact sum).
fn random_fh(rng: &mut Rng, edge: bool) -> f64 {
    let exponent = 1023 - rng.next() % 10;
    let mantissa = match if edge { rng.next() % 4 } else { 3 } {
        0 => rng.next() % 4,
        1 => (1 << 52) - 1 - rng.next() % 4,
        _ => rng.next() & ((1 << 52) - 1),
    };
    let sign = (rng.next() & 1) << 63;
    f64::from_bits(sign | exponent << 52 | mantissa)
}

/// `fl`: a few gaps' worth of an arbitrary size, or placed within a few `eps`
/// of a double or of the midpoint between two (so the test must refuse or
/// settle exactly).
fn random_fl(rng: &mut Rng, fh: f64, eps: f64, adversarial: bool) -> f64 {
    let gap = f64::from_bits(((fh.to_bits() >> 52 & 0x7ff) - 52) << 52);
    if adversarial && rng.next() % 3 == 0 {
        let steps = (rng.next() % 64) as f64 - 32.0;
        let half = if rng.next() % 2 == 0 { 0.0 } else { 0.5 };
        let jitter = ((rng.next() >> 11) as f64 / (1u64 << 53) as f64 - 0.5) * 3.0 * eps;
        (steps + half) * gap + jitter
    } else {
        // Up to 2^-19, as in log's fast path (not a function of the gap).
        ((rng.next() >> 11) as f64 / (1u64 << 53) as f64 - 0.5) * 2f64.powi(-18)
    }
}

#[test]
fn a_certain_directed_result_is_the_exact_one_and_the_c_s() {
    for eps in [MAIN, 1.8e-19] {
        let mut rng = Rng(0x5ca1ed);
        for _ in 0..200_000 {
            let fh = random_fh(&mut rng, true);
            let fl = random_fl(&mut rng, fh, eps, true);
            check_all(fh, fl, eps);
        }
    }
}

#[test]
fn it_settles_nearly_every_input() {
    let mut rng = Rng(3);
    let (mut total, mut settled) = (0u32, [0u32; 3]);
    for _ in 0..200_000 {
        let fh = random_fh(&mut rng, false);
        let fl = random_fl(&mut rng, fh, MAIN, false);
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
fn a_result_in_another_binade_or_a_power_of_two_is_refused() {
    // fh just below 1, with fl taking the sum to 1 or above.
    let fh = f64::from_bits(1.0f64.to_bits() - 1);
    assert!(round_pair_scaled::<Upward>(fh, 3e-16, MAIN).is_none());
    assert!(round_pair_scaled::<Downward>(1.0, -3e-16, MAIN).is_none());
    // fh = 1 and a result of exactly 1 in the binade of fh.
    assert!(round_pair_scaled::<Downward>(1.0, 1.1e-16, MAIN).is_none());
    // The mantissa field of the result must not be zero: upward from just
    // below a power of two would give it.
    assert!(round_pair_scaled::<Upward>(-1.0, 0.3e-16, MAIN).is_none());
}

#[test]
fn the_nearest_test_is_the_c_s() {
    let mut rng = Rng(11);
    for _ in 0..100_000 {
        let fh = random_fh(&mut rng, true);
        let fl = random_fl(&mut rng, fh, MAIN, true);
        assert_eq!(
            round_pair_scaled::<Nearest>(fh, fl, MAIN).map(f64::to_bits),
            c_test::<Nearest>(fh, fl, MAIN).map(f64::to_bits)
        );
    }
}
