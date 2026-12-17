//! `round_pair_scaled` against the exact value of `fh + fl + delta`, and
//! against the C's own test (`c_test`: `fl + eps` and `fl - eps` rounded in the
//! mode as well).

use super::super::tests::{Rng, fits, reference, split};
use super::super::{Downward, Nearest, TowardZero, Upward, c_test};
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

/// `n * 2^e`, exactly (`n` is a small integer; `e` may reach the subnormals).
fn scaled(n: i64, e: i32) -> f64 {
    libm::ldexp(n as f64, e)
}

/// The helper in one binade `2^k`, whatever `k` (an `eps` of 2^-16 gaps, so
/// that the inner sum's rounding stays below `eps / 4` there too): `fl` is
/// `steps` half gaps plus a few quarters of `eps`, so that `fh + fl` falls on
/// the grid, on a midpoint, or within `eps` of either, and every quantity is a
/// multiple of 2^(k-70): the exact sum fits the reference's integers. Returns
/// whether the test settled.
fn check_binade<R: Rounding>(rng: &mut Rng, fh: f64) -> bool {
    let k = ((fh.to_bits() >> 52) & 0x7ff) as i32 - 1023;
    let eps = scaled(1, k - 68);
    let steps = (rng.next() % 129) as i64 - 64;
    let quarters = (rng.next() % 25) as i64 - 12;
    let fl = scaled(steps, k - 53) + scaled(quarters, k - 70);
    let Some(r) = round_pair_scaled::<R>(fh, fl, eps) else {
        return false;
    };
    for quarter in [-4i64, -2, -1, 0, 1, 2, 4] {
        let delta = scaled(quarter, k - 70);
        assert!(delta.abs() <= eps);
        let want = exact::<R>(fh, fl, delta).expect("the terms fit");
        if on_the_grid(fh, fl, delta) {
            continue;
        }
        assert!(
            want.to_bits() == r.to_bits(),
            "{:?}: fh {:#018x} fl {:#018x} delta {delta:e}: got {:#018x}, exact {:#018x}",
            R::MODE,
            fh.to_bits(),
            fl.to_bits(),
            r.to_bits(),
            want.to_bits()
        );
    }
    true
}

fn check_binade_all(rng: &mut Rng, fh: f64) -> [bool; 3] {
    [
        check_binade::<Upward>(rng, fh),
        check_binade::<Downward>(rng, fh),
        check_binade::<TowardZero>(rng, fh),
    ]
}

/// Every binade a result can be in, with the half gap normal (2^-969 and up)
/// and up to the last one, both signs, the mantissas at the ends of the
/// binade (the power of two and its neighbors) and in the middle.
#[test]
fn a_certain_result_is_exact_in_every_binade() {
    let mut rng = Rng(0xb17ade);
    let (mut total, mut settled) = (0u32, 0u32);
    for k in -969..=1023 {
        for round in 0..24 {
            let mantissa = match round % 6 {
                0 => 0,
                1 => 1 + rng.next() % 3,
                2 => (1 << 52) - 1 - rng.next() % 3,
                _ => rng.next() & ((1 << 52) - 1),
            };
            let sign = (rng.next() & 1) << 63;
            let fh = f64::from_bits(sign | ((k + 1023) as u64) << 52 | mantissa);
            for hit in check_binade_all(&mut rng, fh) {
                total += 1;
                settled += u32::from(hit);
            }
        }
    }
    assert!(
        settled * 100 > total * 50,
        "only {settled} of {total} settled"
    );
}

/// The exact edges: the first and last binade of the contract, and the
/// powers of two, the double below one and the one above it, signed.
#[test]
fn the_edges_of_the_range() {
    let mut rng = Rng(77);
    for k in [-969, -968, -1, 0, 1, 1022, 1023] {
        let two_k = f64::from_bits(((k + 1023) as u64) << 52);
        let below = f64::from_bits(two_k.to_bits() - 1);
        let above = f64::from_bits(two_k.to_bits() + 1);
        // The last double of the binade: the bits below the next power of two.
        let top = f64::from_bits((((k + 1024) as u64) << 52) - 1);
        for fh in [two_k, above, top] {
            for sign in [fh, -fh] {
                for _ in 0..200 {
                    check_binade_all(&mut rng, sign);
                }
            }
        }
        // A power of two is never the answer (its lower neighbor is in the
        // finer grid below), and neither is a result across a binade.
        for sign in [1.0, -1.0] {
            let fh = sign * below;
            let fl = scaled(sign as i64, k - 52) * 0.75;
            for r in [
                round_pair_scaled::<Upward>(fh, fl, scaled(1, k - 68)),
                round_pair_scaled::<Downward>(fh, fl, scaled(1, k - 68)),
                round_pair_scaled::<TowardZero>(fh, fl, scaled(1, k - 68)),
            ]
            .into_iter()
            .flatten()
            {
                assert_eq!(r.abs().to_bits() >> 52, below.to_bits() >> 52);
            }
        }
    }
}

/// Below 2^-970 (and for the non-finite) the answer is `None`, in every mode,
/// for a `fl` of any size up to the contract's.
#[test]
fn an_fh_without_a_normal_half_gap_is_refused() {
    let smallest_normal = f64::MIN_POSITIVE;
    let fhs = [
        0.0,
        -0.0,
        f64::from_bits(1),
        -f64::from_bits(1),
        f64::from_bits((1 << 52) - 1),
        smallest_normal,
        -smallest_normal * 3.0,
        scaled(1, -1000),
        scaled(1, -971),
        -scaled(3, -972),
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NAN,
    ];
    let fls = [
        0.0,
        1e-300,
        -1e-300,
        1e-310,
        scaled(1, -1000),
        3.0e-19,
        -1.0,
    ];
    for fh in fhs {
        for fl in fls {
            for eps in [MAIN, 1.8e-19, scaled(1, -1040)] {
                assert!(
                    round_pair_scaled::<Upward>(fh, fl, eps).is_none(),
                    "{fh:e} {fl:e}"
                );
                assert!(
                    round_pair_scaled::<Downward>(fh, fl, eps).is_none(),
                    "{fh:e} {fl:e}"
                );
                assert!(
                    round_pair_scaled::<TowardZero>(fh, fl, eps).is_none(),
                    "{fh:e} {fl:e}"
                );
            }
        }
    }
}

/// Near the overflow threshold: a sum that rounds to infinity (or to the
/// next binade) is refused rather than answered.
#[test]
fn a_sum_that_overflows_is_refused() {
    let max = f64::MAX;
    let gap = scaled(1, 1023 - 52);
    for fh in [max, -max, f64::from_bits(max.to_bits() - 1)] {
        for fl in [gap * 0.75, -gap * 0.75, gap, -gap, 0.0] {
            for r in [
                round_pair_scaled::<Upward>(fh, fl, gap / 65536.0),
                round_pair_scaled::<Downward>(fh, fl, gap / 65536.0),
                round_pair_scaled::<TowardZero>(fh, fl, gap / 65536.0),
            ]
            .into_iter()
            .flatten()
            {
                assert!(r.is_finite() && (r.to_bits() ^ fh.to_bits()) >> 52 == 0);
            }
        }
    }
    // Upward from the largest double with a tail above half a gap: the exact
    // result is beyond the largest double, which rounds to infinity upward.
    assert_eq!(
        round_pair_scaled::<Upward>(f64::MAX, gap * 0.75, gap / 65536.0),
        None
    );
    assert_eq!(
        round_pair_scaled::<Downward>(-f64::MAX, -gap * 0.75, gap / 65536.0),
        None
    );
}

/// The conditions `round_pair_scaled` checks (`fh` at least 2^-969, `eps` at
/// least 4 units in the last place of `|fl|` + the half gap). Unchecked, SMT
/// found these inputs, where its two sums agree on a result the C's test does
/// not give: a subnormal `fh`, a negative `eps`, an `eps` far below the gap at
/// `fh`, and (with a check of 6 units, at the first widening of 1.25 eps) the
/// last. Each gets `None` now, and the caller runs the C's test.
#[test]
fn the_conditions_are_checked() {
    let b = f64::from_bits;
    let (fh, fl, eps) = (
        b(0x0000_0000_8000_0000),
        b(0x7cb0_0000_0000_0000),
        b(0xbcb0_0000_6666_6666),
    );
    assert_eq!(round_pair_scaled::<Upward>(fh, fl, eps), None);
    let (fh, fl, eps) = (
        b(0xffef_ffff_ffff_ffff),
        b(0x7cb0_0000_0000_0000),
        b(0x8000_0000_0000_0001),
    );
    assert_eq!(round_pair_scaled::<Downward>(fh, fl, eps), None);
    let (fh, fl, eps) = (
        b(0x4422_0000_0000_0000),
        b(0x8003_ffff_fffb_f3c0),
        b(0x0000_0000_0110_0c5d),
    );
    assert_eq!(round_pair_scaled::<TowardZero>(fh, fl, eps), None);
    let (fh, fl, eps) = (
        b(0xb998_8004_0800_0015),
        b(0x3680_0000_0000_0007),
        b(0x3368_000c_b9ff_ffff),
    );
    assert_eq!(
        round_pair_scaled::<TowardZero>(fh, fl, eps),
        None,
        "the input found with 6 units"
    );
    // A subnormal `fh` with a positive `eps` that passes the check on eps (its
    // half gap wraps around to -2^972, which `fl` = 2^972 cancels, so `s` is
    // zero), in every mode: the two sums agree on `fh`, the C's test does not.
    for fl in [b(0x7cb0_0000_0000_0000), b(0xfcb0_0000_0000_0000)] {
        let fh = b(0x0000_0000_8000_0000);
        assert_eq!(round_pair_scaled::<Upward>(fh, fl, 1e-300), None);
        assert_eq!(round_pair_scaled::<Downward>(fh, fl, 1e-300), None);
        assert_eq!(round_pair_scaled::<TowardZero>(fh, fl, 1e-300), None);
    }
}

/// The check's boundary: `fl` = 2^-30 + 2^-54 puts `|fl|` + the half gap at
/// `fh` = 1.5 in the binade of 2^-30, whose last place is 2^-82, so the least
/// `eps` is 4 of them, 2^-80. At it the test settles (the sum is a quarter of
/// a gap above a double, `eps` far below that), in every mode; one place
/// below it, the answer is `None`, and so it is for `eps` of 3 units.
#[test]
fn the_check_is_at_four_units() {
    let fh = 1.5;
    let fl = scaled(1, -30) + scaled(1, -54);
    let least = scaled(1, -80);
    let below = f64::from_bits(least.to_bits() - 1);
    for eps in [least, scaled(5, -80), scaled(1, -70)] {
        assert!(
            round_pair_scaled::<Upward>(fh, fl, eps).is_some(),
            "{eps:e}"
        );
        assert!(
            round_pair_scaled::<Downward>(fh, fl, eps).is_some(),
            "{eps:e}"
        );
        assert!(
            round_pair_scaled::<TowardZero>(fh, fl, eps).is_some(),
            "{eps:e}"
        );
    }
    for eps in [below, scaled(3, -82), scaled(1, -90), 0.0, -least] {
        assert!(
            round_pair_scaled::<Upward>(fh, fl, eps).is_none(),
            "{eps:e}"
        );
        assert!(
            round_pair_scaled::<Downward>(fh, fl, eps).is_none(),
            "{eps:e}"
        );
        assert!(
            round_pair_scaled::<TowardZero>(fh, fl, eps).is_none(),
            "{eps:e}"
        );
    }
    // The exact value inside the widened interval: where the test settles at
    // the least eps, the C's test settles on the same result.
    for r in [
        (
            round_pair_scaled::<Upward>(fh, fl, least),
            c_test::<Upward>(fh, fl, least),
        ),
        (
            round_pair_scaled::<Downward>(fh, fl, least),
            c_test::<Downward>(fh, fl, least),
        ),
        (
            round_pair_scaled::<TowardZero>(fh, fl, least),
            c_test::<TowardZero>(fh, fl, least),
        ),
    ] {
        assert_eq!(r.0, r.1);
    }
}
