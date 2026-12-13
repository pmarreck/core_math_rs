//! `round_pair` against the exact value of `fh + fl + delta`, and against the
//! C's own test (`c_test`: `fl + eps` and `fl - eps` rounded in the mode as well).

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
        c_test::<R>(fh, fl, EPS).map(f64::to_bits),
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
            c_test::<super::super::Nearest>(fh, fl, EPS).map(f64::to_bits)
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

/// The conditions `round_pair` needs (eps at least 2^-62, `|fl| + 2 eps` below
/// its bound) are checked, not left to callers: outside them it gives `None`,
/// and the caller runs the C's own test. The first input is the counterexample
/// SMT found to the unchecked version (a negative eps), on which the C's two
/// sums differ while the unchecked test agreed.
#[test]
fn the_conditions_are_checked() {
    let (fh, fl) = (
        f64::from_bits(0x3ff0_0201_8000_0000),
        f64::from_bits(0x8000_0000_000a_0000),
    );
    let negative = f64::from_bits(0x8000_0000_000f_fffe);
    assert_eq!(round_pair::<Upward>(fh, fl, negative), None);
    assert_eq!(round_pair::<Downward>(fh, fl, negative), None);
    assert_eq!(round_pair::<TowardZero>(fh, fl, negative), None);
    let below = f64::from_bits(0x3c0f_ffff_ffff_ffff); // the double below 2^-62
    assert_eq!(round_pair::<Upward>(1.5, 0.0, below), None);
    assert_eq!(round_pair::<Upward>(1.5, 0.0, f64::NAN), None);
    // |fl| + 2 eps at the bound, and just under it
    let bound = 2.441e-4;
    assert_eq!(round_pair::<Upward>(1.5, bound - 2.0 * EPS, EPS), None);
    let fl = f64::from_bits((bound - 2.0 * EPS).to_bits() - 4);
    assert!(fl.abs() + 2.0 * EPS < bound);
    assert_eq!(
        round_pair::<Upward>(1.5, fl, EPS).map(f64::to_bits),
        c_test::<Upward>(1.5, fl, EPS).map(f64::to_bits)
    );
}

/// `c_test` is the C's test, with `fl + eps` and `fl - eps` rounded in the
/// mode as well. At a tie of `fl + eps` (fh = 1, eps = 2^-62 and fl = 2^-52 -
/// 2^-62 + 2^-105, so that `fl + eps` is 2^-52 + 2^-105, halfway between two
/// doubles) the C under `fesetround(FE_UPWARD)` computes ub = 1 + 2^-51 and
/// lb = 1 + 2^-52, and its test fails. With `fl + eps` rounded to nearest
/// (ties to even: 2^-52) both would be 1 + 2^-52 and the test would pass,
/// which is what exp, exp2, exp10 and expm1 did before 2026-12-11. The bits
/// are the C's (gcc -frounding-math, glibc's fesetround).
#[test]
fn c_test_rounds_the_inner_sums_in_the_mode() {
    let (fh, eps) = (1.0, f64::from_bits(0x3c10_0000_0000_0000));
    let fl = f64::from_bits(0x3caf_f800_0000_0001);
    let ub = round_sum::<Upward>(fh, round_sum::<Upward>(fl, eps));
    let lb = round_sum::<Upward>(fh, round_sum::<Upward>(fl, -eps));
    assert_eq!(
        (ub.to_bits(), lb.to_bits()),
        (0x3ff0_0000_0000_0002, 0x3ff0_0000_0000_0001)
    );
    assert_eq!(c_test::<Upward>(fh, fl, eps), None);
    // the inner sums rounded to nearest: the test passes
    assert_eq!(
        round_sum::<Upward>(fh, fl + eps),
        round_sum::<Upward>(fh, fl - eps)
    );
    // downward and toward zero the C's test fails too: ub = 1 + 2^-52, lb = 1
    for r in [
        c_test::<Downward>(fh, fl, eps),
        c_test::<TowardZero>(fh, fl, eps),
    ] {
        assert_eq!(r, None);
    }
}
