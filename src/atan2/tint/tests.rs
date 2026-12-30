//! `tint_tod` in each rounding mode: its give-up, reached directly, and its
//! conversion against exact integer rounding, which shares nothing with it.

use super::{Tint, tint_tod};
use crate::atan2::exact::{Rng, round_integer};
use crate::atan2::known::correctly_rounded;
use crate::rounding::{Downward, Nearest, Rounding, RoundingMode, TowardZero, Upward};

/// The give-up of the conversion, reached directly in a mode.
///
/// Each value is in [1, 2) (`ex` = 1), a tiny distance above a double or a
/// midpoint, or below one, so that the error bound 2 leaves the rounding
/// undecided. Where the inputs are none of the exceptional cases (y = x = 0),
/// the conversion must report it and return the value correctly rounded in the
/// mode as the closest result; where they are one, y/x in the mode.
fn the_give_up_reports_the_closest_result_in<R: Rounding>() {
    let one = 1u64 << 63;
    let next = 1.0 + f64::EPSILON;
    // h, m, l, and the double the mode rounds the value they hold to: every
    // value is above 1 and below 1 + 2^-52, so upward gives the second and
    // downward and toward zero the first; to nearest the value decides.
    let cases = [
        // 1 + 2^-191, just above 1
        (one, 0, 1, 1.0, next, 1.0),
        // just above 1 + 2^-53, the midpoint after 1
        (one | 0x400, 0, 1, next, next, 1.0),
        // just below 1 + 2^-52
        (one | 0x7ff, u64::MAX, u64::MAX, next, next, 1.0),
        // just below the midpoint
        (one | 0x3ff, u64::MAX, u64::MAX, 1.0, next, 1.0),
    ];
    let (y, x) = (
        f64::from_bits(0x3cc8000000000003),
        f64::from_bits(0x3ff0000000000003),
    );
    for sgn in [0, 1] {
        for &(h, m, l, nearest, away, toward_one) in &cases {
            let a = Tint::new(h, m, l, 1, sgn);
            // The magnitude the mode rounds to: away from zero for the sign,
            // or the nearer, or the one toward zero.
            let upward = sgn == 0;
            let magnitude = match R::MODE {
                RoundingMode::Nearest => nearest,
                RoundingMode::Upward if upward => away,
                RoundingMode::Downward if !upward => away,
                _ => toward_one,
            };
            let want = if sgn == 1 { -magnitude } else { magnitude };
            assert_eq!(
                tint_tod::<R>(&a, 2, 0.0, 0.0).map_err(f64::to_bits),
                Err(want.to_bits()),
                "{:?}: the give-up of {h:#x} {m:#x} {l:#x}, sign {sgn}",
                R::MODE
            );
            // An exceptional case: y/x in the mode, decided.
            let quotient = tint_tod::<R>(&a, 2, y, x);
            assert!(
                quotient.is_ok(),
                "{:?}: an exceptional case is decided: {quotient:?}",
                R::MODE
            );
        }
    }
}

#[test]
fn the_give_up_reports_the_closest_result() {
    the_give_up_reports_the_closest_result_in::<Nearest>();
    the_give_up_reports_the_closest_result_in::<Upward>();
    the_give_up_reports_the_closest_result_in::<Downward>();
    the_give_up_reports_the_closest_result_in::<TowardZero>();
    println!("atan2 give-up: 8 undecided values report the closest result in each of four modes");
}

// For a = 3/4 the two binary64 seeds for 4/3 differ by one ulp.
// The Newton step r * (2 - 3r/4) is exact in 192 bits. Compute its
// significand independently using the seed in units of 2^-52.
#[test]
fn inverse_starts_in_the_requested_mode() {
    fn check<R: Rounding>(seed: u128) {
        let result = super::inv_tint::<R>(&super::tint_fromd(0.75));
        let numerator = seed * ((8u128 << 52) - 3 * seed);
        assert_eq!((result.ex, result.sgn, result.l), (1, 0, 0));
        assert_eq!(result.hm(), numerator << (127 - 106));
    }
    check::<Nearest>(0x15_5555_5555_5555);
    check::<Upward>(0x15_5555_5555_5556);
    check::<Downward>(0x15_5555_5555_5555);
    check::<TowardZero>(0x15_5555_5555_5555);
}

/// The exceptional case answers `y / x` in the mode.
#[test]
fn the_exceptional_cases_answer_the_quotient_in_the_mode() {
    let (y, x) = (
        f64::from_bits(0x3cc8000000000003),
        f64::from_bits(0x3ff0000000000003),
    );
    assert_eq!(super::exceptions::<Nearest>(y, -x), 0.0);
    let a = Tint::new(1u64 << 63, 0, 1, 1, 0);
    // atan2(y, x) of this pair is just below 2^-51 * 1.5 (see known.rs).
    for (mode, want) in [
        (RoundingMode::Nearest, tint_tod::<Nearest>(&a, 2, y, x)),
        (RoundingMode::Upward, tint_tod::<Upward>(&a, 2, y, x)),
        (RoundingMode::Downward, tint_tod::<Downward>(&a, 2, y, x)),
        (
            RoundingMode::TowardZero,
            tint_tod::<TowardZero>(&a, 2, y, x),
        ),
    ] {
        let known = correctly_rounded(y, x, mode).map(f64::to_bits);
        assert_eq!(want.ok().map(f64::to_bits), known, "{mode:?}");
    }
}

/// The value `(h/2^64 + m/2^128 + l/2^192) 2^ex` rounded to a double in the
/// mode, from its integers: 128 bits and a sticky bit for the rest.
fn reference<R: Rounding>(a: &Tint) -> f64 {
    let m = (u128::from(a.h) << 64 | u128::from(a.m)) | u128::from(a.l != 0);
    round_integer::<R>(m, a.ex as i32 - 128, a.sgn != 0)
}

fn conversion_is_exact_rounding<R: Rounding>(seed: u64) {
    let mut rng = Rng(seed);
    let mut cases = 0usize;
    let mut undecided = 0usize;
    for _ in 0..600_000 {
        // Exponents over the whole range, with the subnormal range, the
        // underflow and the overflow among them.
        let ex = match rng.next() % 8 {
            0 => 1021 + (rng.next() % 8) as i64,
            1 => -1030 - (rng.next() % 60) as i64,
            2 => -1060 - (rng.next() % 30) as i64,
            3 => -1024 + (rng.next() % 6) as i64,
            _ => 3 - (rng.next() % 2000) as i64,
        };
        let h = rng.next() | 1 << 63;
        // Some values on the edge of the rounding: the low bits of h at 0,
        // 0x400 and 0x3ff, 0x7ff, with m and l zero or all ones.
        let mut m = rng.next();
        let mut l = rng.next();
        if rng.next() % 4 == 0 {
            let low = [0, 0x400, 0x3ff, 0x7ff][(rng.next() % 4) as usize];
            let (zero_m, ones_m) = (0, u64::MAX);
            let h2 = (h & !0x7ff) | low;
            m = if rng.next() % 2 == 0 { zero_m } else { ones_m };
            l = [0, 1, 2, 3, u64::MAX, u64::MAX - 1, 5][(rng.next() % 7) as usize];
            let a = Tint::new(h2, m, l, ex, rng.next() & 1);
            check::<R>(&a, &mut cases, &mut undecided);
            continue;
        }
        let a = Tint::new(h, m, l, ex, rng.next() & 1);
        check::<R>(&a, &mut cases, &mut undecided);
    }
    assert!(cases > 400_000 && undecided > 1000, "{cases} {undecided}");
}

/// The conversion of `a` with the error bound 2 against exact rounding, where
/// it decides.
fn check<R: Rounding>(a: &Tint, cases: &mut usize, undecided: &mut usize) {
    match tint_tod::<R>(a, 2, 0.0, 0.0) {
        Ok(got) => {
            let want = reference::<R>(a);
            assert!(
                got.to_bits() == want.to_bits(),
                "{:?}: {:#x} {:#x} {:#x} 2^{} sign {}: got {got:e} ({:#018x}), exact rounding {want:e} ({:#018x})",
                R::MODE,
                a.h,
                a.m,
                a.l,
                a.ex,
                a.sgn,
                got.to_bits(),
                want.to_bits()
            );
            *cases += 1;
        }
        Err(_) => *undecided += 1,
    }
}

#[test]
fn the_conversion_is_exact_rounding_in_every_mode() {
    conversion_is_exact_rounding::<Nearest>(1);
    conversion_is_exact_rounding::<Upward>(2);
    conversion_is_exact_rounding::<Downward>(3);
    conversion_is_exact_rounding::<TowardZero>(4);
    println!("atan2 conversion: 4 x 600000 values rounded as exact integers are, in four modes");
}
