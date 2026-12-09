//! `round_pair` against the exact value of `fh + fl + delta`, and against the
//! C's own test (`round_sum` of `fl + eps` and `fl - eps`).

use super::super::tests::{Rng, fits, reference, split};
use super::super::{Downward, TowardZero, Upward, round_sum};
use super::*;

/// exp's error bound.
const EPS: f64 = f64::from_bits(0x3c12_7000_0000_0000);

/// `fh + fl + delta` rounded in the mode, exactly.
fn exact<R: Rounding>(fh: f64, fl: f64, delta: f64) -> f64 {
    let terms: Vec<_> = [fh, fl, delta]
        .into_iter()
        .map(split)
        .filter(|t| t.0 != 0)
        .collect();
    let q = terms.iter().map(|t| t.1).min().unwrap();
    assert!(fits(&terms, q), "the terms do not fit");
    let m: i128 = terms.iter().map(|&(m, qq)| m << (qq - q)).sum();
    reference(m, q, R::MODE)
}

/// The C's test: the two sums rounded in the mode, when they agree.
fn c_test<R: Rounding>(fh: f64, fl: f64) -> Option<f64> {
    let (ub, lb) = (round_sum::<R>(fh, fl + EPS), round_sum::<R>(fh, fl - EPS));
    (ub == lb).then_some(lb)
}

fn check<R: Rounding>(fh: f64, fl: f64) -> bool {
    let Some(r) = round_pair::<R>(fh, fl, EPS) else {
        return false;
    };
    for delta in [
        -1.13 * EPS,
        -EPS,
        -0.5 * EPS,
        0.0,
        0.5 * EPS,
        EPS,
        1.13 * EPS,
    ] {
        let want = exact::<R>(fh, fl, delta);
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
    assert_eq!(
        c_test::<R>(fh, fl).map(f64::to_bits),
        Some(r.to_bits()),
        "{:?}: fh {:#018x} fl {:#018x}: the C's test disagrees",
        R::MODE,
        fh.to_bits(),
        fl.to_bits()
    );
    true
}

fn check_all(fh: f64, fl: f64) -> [bool; 3] {
    [
        check::<Upward>(fh, fl),
        check::<Downward>(fh, fl),
        check::<TowardZero>(fh, fl),
    ]
}

/// The inputs of exp's fast path: `fh` in [1, 2), `fl` below 1.7e-4, and, a
/// third of the time, `fl` placed within a few `eps` of a double or of the
/// midpoint between two.
fn input(rng: &mut Rng, adversarial: bool) -> (f64, f64) {
    let fh = match if adversarial { rng.next() % 16 } else { 15 } {
        0 => 1.0,
        1 => f64::from_bits(1.0f64.to_bits() + rng.next() % 4),
        2 => f64::from_bits(2.0f64.to_bits() - 1 - rng.next() % 4),
        _ => 1.0 + (rng.next() >> 12) as f64 / (1u64 << 52) as f64,
    };
    let ulp = f64::from_bits(((fh.to_bits() >> 52) - 52) << 52);
    let fl = if adversarial && rng.next() % 3 == 0 {
        // The distance of fh + fl from a double (half a gap for a midpoint).
        let steps = (rng.next() % 4096) as f64 - 2048.0;
        let half = if rng.next() % 2 == 0 { 0.0 } else { 0.5 };
        let near = (steps + half) * ulp;
        let jitter = ((rng.next() >> 11) as f64 / (1u64 << 53) as f64 - 0.5) * 3.0 * EPS;
        near + jitter
    } else {
        ((rng.next() >> 11) as f64 / (1u64 << 53) as f64 - 0.5) * 3.4e-4
    };
    (fh, fl)
}

#[test]
fn a_certain_directed_result_is_the_exact_one_and_the_c_s() {
    let mut rng = Rng(0x00c0_ffee);
    for _ in 0..300_000 {
        let (fh, fl) = input(&mut rng, true);
        check_all(fh, fl);
    }
    // Away from the placed cases the test refuses only within a few eps of a
    // double (about 2.5 eps per gap of 2^-52, a few in a thousand, plus the
    // binade edges): it must settle nearly all.
    let (mut total, mut certain) = (0u32, [0u32; 3]);
    for _ in 0..400_000 {
        let (fh, fl) = input(&mut rng, false);
        total += 1;
        for (count, hit) in certain.iter_mut().zip(check_all(fh, fl)) {
            *count += u32::from(hit);
        }
    }
    for count in certain {
        assert!(count * 100 > total * 99, "only {count} of {total} settled");
    }
}

#[test]
fn the_edges_of_a_binade_are_refused_or_exact() {
    // fh + fl straddling 1 (below, where the gap is half) and 2.
    let mut rng = Rng(7);
    for base in [1.0f64, 2.0] {
        for _ in 0..100_000 {
            let fh = f64::from_bits(base.to_bits() + rng.next() % 64 - 32);
            if !(0.5..2.0).contains(&fh) {
                continue;
            }
            let fl = ((rng.next() >> 11) as f64 / (1u64 << 53) as f64 - 0.5) * 1e-14;
            check_all(fh, fl);
        }
    }
}

#[test]
fn the_nearest_test_is_the_c_s() {
    let mut rng = Rng(11);
    for _ in 0..100_000 {
        let (fh, fl) = input(&mut rng, true);
        assert_eq!(
            round_pair::<super::super::Nearest>(fh, fl, EPS).map(f64::to_bits),
            c_test::<super::super::Nearest>(fh, fl).map(f64::to_bits)
        );
    }
}

#[test]
fn an_fh_outside_the_middle_of_its_binade_is_refused() {
    for fh in [
        0.75,
        1.0,
        1.0 + 2.0f64.powi(-12),
        2.0 - 2.0f64.powi(-12),
        2.0,
        2.01,
        3.5,
    ] {
        assert!(round_pair::<Upward>(fh, 1e-5, EPS).is_none(), "{fh}");
        assert!(round_pair::<Downward>(fh, -1e-5, EPS).is_none(), "{fh}");
    }
}
