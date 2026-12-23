//! The fast rounding test of the directed modes (shared by `sin` and `cos`)
//! against exact arithmetic.

use super::super::{Downward, Rounding, TowardZero, Upward, round_sum};
use super::*;

/// The error bound of the fast path of `sin` and `cos` for |x| < 2^31 (0x1.dep-64).
const EPS_MODERATE: f64 = f64::from_bits(0x3bfd_e000_0000_0000);

/// The exponent field of a binary64.
const EXPONENT: u64 = 0x7ff0_0000_0000_0000;
/// The fraction field of a binary64.
const FRACTION: u64 = (1 << 52) - 1;

/// A splitmix64 generator, for fixed pseudo-random inputs.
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

/// An `fh` as the fast paths have it: a double of magnitude between 2^-13 and
/// 1, of either sign, with its fraction at random (sometimes near either end
/// of its binade).
fn any_fh(rng: &mut Rng) -> f64 {
    let exponent = 1023 - 1 - rng.next() % 13;
    let fraction = match rng.next() % 4 {
        0 => rng.next() % 64,
        1 => FRACTION - rng.next() % 64,
        _ => rng.next() & FRACTION,
    };
    let sign = (rng.next() & 1) << 63;
    f64::from_bits(sign | exponent << 52 | fraction)
}

/// The directed rounding of fh + fl + delta, exactly, for `fl + delta` a
/// double (the helper is exact for a sum of two doubles).
fn exact<R: Rounding>(fh: f64, fl_plus_delta: f64) -> f64 {
    round_sum::<R>(fh, fl_plus_delta)
}

/// Where `round_pair_scaled` answers, the answer is the rounding in the mode of every value
/// of `fh + fl +- eps` that we can sum exactly: `fl` and `delta` are multiples of
/// 2^-66 below 2^-14, so `fl + delta` is a double. `fl` is placed near a
/// double of the result's grid half of the time, so that the test is
/// exercised where it must decline.
fn fast_test_is_exact<R: Rounding>(seed: u64, trials: usize) -> (usize, usize) {
    let eps = EPS_MODERATE;
    let unit = f64::from_bits(0x3bd0_0000_0000_0000); // 2^-66
    let mut rng = Rng(seed);
    let (mut answered, mut declined) = (0, 0);
    for _ in 0..trials {
        let fh = any_fh(&mut rng);
        let ulp = f64::from_bits((fh.to_bits() & EXPONENT) - (52 << 52));
        let units = match rng.next() % 3 {
            // Anywhere below 2^-14.
            0 => (rng.next() % (1 << 53)) as i64 - (1 << 52),
            // Within 4 eps of a double above or below fh: k ulps of fh plus
            // an offset of at most 4 eps, 30 units (the interval the test
            // takes is 2 eps, 15 units, to each side, so both the sums that
            // reach a double and those that stop short of it are sampled).
            1 => {
                let k = (rng.next() % (1 << 30)) as i64 - (1 << 29);
                let offset = (rng.next() % 61) as i64 - 30;
                ((k as f64 * ulp / unit) as i64) + offset
            }
            // The same within a few ulps of fh, so that with an `fh` near the
            // end of its binade the sum is near that end, or across it.
            _ => {
                let k = (rng.next() % 17) as i64 - 8;
                let offset = (rng.next() % 61) as i64 - 30;
                ((k as f64 * ulp / unit) as i64) + offset
            }
        };
        let fl = units as f64 * unit;
        if fl.abs() >= f64::from_bits(0x3f10_0000_0000_0000) {
            continue; // below 2^-14 only
        }
        match round_pair_scaled::<R>(fh, fl, eps) {
            None => declined += 1,
            Some(r) => {
                answered += 1;
                // The ends of the interval, and points inside it, in units of 2^-66 (eps is 7.4 units).
                for delta_units in [-7i64, -5, -1, 0, 1, 5, 7] {
                    let delta = delta_units as f64 * unit;
                    assert!(delta.abs() <= eps, "the test's delta is within eps");
                    let v = exact::<R>(fh, fl + delta);
                    assert_eq!(
                        v.to_bits(),
                        r.to_bits(),
                        "fh {:e} fl {:e} delta {:e}: the exact result differs from the fast one",
                        fh,
                        fl,
                        delta
                    );
                }
                // The exact test agrees (it answers wherever the fast one does).
                assert_eq!(decide_exact::<R>(fh, fl, eps), Some(r));
            }
        }
    }
    (answered, declined)
}

#[test]
fn the_fast_test_is_the_exact_rounding_upward() {
    let (answered, declined) = fast_test_is_exact::<Upward>(1, 400_000);
    assert!(
        answered > 100_000 && declined > 1_000,
        "{answered} {declined}"
    );
}

#[test]
fn the_fast_test_is_the_exact_rounding_downward() {
    let (answered, declined) = fast_test_is_exact::<Downward>(2, 400_000);
    assert!(
        answered > 100_000 && declined > 1_000,
        "{answered} {declined}"
    );
}

#[test]
fn the_fast_test_is_the_exact_rounding_toward_zero() {
    let (answered, declined) = fast_test_is_exact::<TowardZero>(3, 400_000);
    assert!(
        answered > 100_000 && declined > 1_000,
        "{answered} {declined}"
    );
}

/// A sum or a tail that is not finite (an infinite or NaN `fh` or `fl`, or a
/// TwoSum that overflows) is declined: its tail is a NaN, and `|e| <= eps` was
/// false for it, so the step was taken from a sum that is not the nearest
/// double to anything (SMT found these: the lemma of `decide_exact`, in
/// Bitwuzla, as docs/plan_context/proofs.md describes). The same cases as
/// `.evidence/patches/decide-exact-nan.patch`, which this replaces for `sin`.
#[test]
fn a_tail_that_is_not_a_number_is_declined() {
    let nan = f64::from_bits(0xfff0_0000_0002_0000);
    let eps = f64::from_bits(0x7571_c9e0_0000_0000);
    assert_eq!(decide_exact::<Upward>(-1.0, nan, eps), None);
    assert_eq!(
        decide_exact::<Downward>(f64::INFINITY, f64::INFINITY, 1.7),
        None
    );
    assert_eq!(
        decide_exact::<TowardZero>(f64::NEG_INFINITY, f64::INFINITY, 0.0),
        None
    );
    assert_eq!(decide_exact::<Upward>(f64::MAX, f64::MAX, 1.0), None);
}

/// A zero `fh` (the table's sine of zero) is never answered by the fast test.
#[test]
fn a_zero_fh_is_declined() {
    for fh in [0.0, -0.0] {
        for fl in [0.0, 1e-5, -1e-5, 1e-9] {
            assert_eq!(round_pair_scaled::<Upward>(fh, fl, EPS_MODERATE), None);
            assert_eq!(round_pair_scaled::<Downward>(fh, fl, EPS_MODERATE), None);
            assert_eq!(round_pair_scaled::<TowardZero>(fh, fl, EPS_MODERATE), None);
        }
    }
}

/// The `decide_exact` of before 2026-12-14, with the tail of TwoSum.
fn decide_exact_twosum<R: Rounding>(fh: f64, fl: f64, eps: f64) -> Option<f64> {
    let s = fh + fl;
    let z = s - fh;
    let e = (fh - (s - z)) + (fl - z);
    let decides = e.abs() > eps;
    if !decides {
        return None;
    }
    let (s_positive, e_positive) = (s > 0.0, e > 0.0);
    let sign = 2 * i64::from(s_positive) - 1;
    let delta = match R::MODE {
        crate::rounding::RoundingMode::Nearest => 0,
        crate::rounding::RoundingMode::Upward => i64::from(e_positive) * sign,
        crate::rounding::RoundingMode::Downward => i64::from(!e_positive) * -sign,
        crate::rounding::RoundingMode::TowardZero => -i64::from(s_positive != e_positive),
    };
    Some(f64::from_bits(s.to_bits().wrapping_add(delta as u64)))
}

/// The Fast2Sum `decide_exact` answers wherever the TwoSum one did, and the
/// same; it answers where TwoSum's tail was NaN only for a pair near the
/// overflow (a double of magnitude at least 2^1022 in it, where `s - fh` of
/// TwoSum can leave the range although the sum does not) and never for a sum
/// that is not finite. The lemmas tests/proofs/decide_exact_*.smt2 state the
/// Fast2Sum code for every pair; this compares it with the old one.
fn same_as_twosum<R: Rounding>(seed: u64) {
    let mut rng = Rng(seed);
    let any_bits = |rng: &mut Rng| match rng.next() % 4 {
        0 => f64::from_bits(rng.next()),
        1 => f64::from_bits(
            (rng.next() & !EXPONENT)
                | (1021 + rng.next() % 3) << 52
                | (rng.next() & 0x8000_0000_0000_0000),
        ),
        2 => any_fh(rng) * 2f64.powi((rng.next() % 2000) as i32 - 1000),
        _ => f64::from_bits(rng.next() & !FRACTION),
    };
    let epss = [0.0, 1e-300, 1e-30, 1e-17, 0.5, f64::INFINITY, f64::NAN];
    for _ in 0..200_000 {
        let fh = any_bits(&mut rng);
        let fl = if rng.next() % 2 == 0 {
            any_bits(&mut rng)
        } else {
            fh * f64::from_bits(rng.next() & 0x3fef_ffff_ffff_ffff)
        };
        for eps in epss {
            let new = decide_exact::<R>(fh, fl, eps);
            let old = decide_exact_twosum::<R>(fh, fl, eps);
            match (new, old) {
                (Some(a), Some(b)) => assert_eq!(a.to_bits(), b.to_bits(), "{fh:e} {fl:e} {eps:e}"),
                (None, None) => {}
                (None, Some(_)) => {
                    panic!("Fast2Sum declined where TwoSum decided: {fh:e} {fl:e} {eps:e}")
                }
                (Some(_), None) => {
                    assert!(
                        (fh + fl).is_finite() && fh.abs().max(fl.abs()) >= 2f64.powi(1022),
                        "Fast2Sum decided where TwoSum declined: {fh:e} {fl:e} {eps:e}"
                    );
                }
            }
        }
    }
}

#[test]
fn fast2sum_decides_as_twosum_upward() {
    same_as_twosum::<Upward>(1);
}

#[test]
fn fast2sum_decides_as_twosum_downward() {
    same_as_twosum::<Downward>(2);
}

#[test]
fn fast2sum_decides_as_twosum_toward_zero() {
    same_as_twosum::<TowardZero>(3);
}

/// A finite pair whose sum overflows is declined (its Fast2Sum tail is
/// infinite, not NaN as TwoSum's was), and so is a finite sum of a pair whose
/// TwoSum tail overflowed.
#[test]
fn an_overflowing_sum_is_declined() {
    for (fh, fl) in [
        (f64::MAX, f64::MAX),
        (f64::MAX, f64::MAX / 2.0),
        (-f64::MAX, -f64::MAX),
        (f64::MAX, 1e292),
    ] {
        assert_eq!(decide_exact::<Upward>(fh, fl, 1.0), None, "{fh:e} {fl:e}");
        assert_eq!(decide_exact::<Downward>(fh, fl, 0.0), None, "{fh:e} {fl:e}");
        assert_eq!(
            decide_exact::<TowardZero>(fh, fl, 0.0),
            None,
            "{fh:e} {fl:e}"
        );
    }
}
