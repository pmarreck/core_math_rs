//! The flags of `atan2_status`: the underflow of results at the least normal
//! number against exact rational arithmetic, and the exact comparison it rests
//! on.

use super::*;
use crate::atan2::atan2_with;
use crate::atan2::exact::{Rng, normalized};
use crate::fma::fma;
use crate::rounding::{Downward, Nearest, TowardZero, Upward};

/// Whether the angle of the pair (a tiny positive quotient `y / x` with `x`
/// positive: the angle is just under it) rounded in the mode with an unbounded
/// exponent range is below 2^-1022 in magnitude. The exact quotient is
/// `Q + rest/mx` times a power of two; just under it is that with a sticky bit
/// below the last place, or, for an exact quotient, half a unit under it.
fn tiny_after_rounding<R: Rounding>(y: f64, x: f64) -> bool {
    let ((my, ey), (mx, ex)) = (normalized(y), normalized(x));
    let numerator = u128::from(my) << 70;
    let (q, rest) = (numerator / u128::from(mx), numerator % u128::from(mx));
    // just under the quotient, in units of 2^-1 of the last place of q
    let m = if rest != 0 { q << 1 | 1 } else { (q << 1) - 1 };
    let exponent = ey - ex - 70 - 1;
    let negative = y.is_sign_negative();
    let length = 128 - m.leading_zeros() as i32;
    let drop = (length - 53) as u32;
    let kept = m >> drop;
    let rest = m & ((1u128 << drop) - 1);
    let half = 1u128 << (drop - 1);
    let away = match R::MODE {
        RoundingMode::Nearest => rest > half || (rest == half && kept & 1 == 1),
        RoundingMode::Upward => rest != 0 && !negative,
        RoundingMode::Downward => rest != 0 && negative,
        RoundingMode::TowardZero => false,
    };
    let kept = kept + u128::from(away);
    // kept 2^(exponent + drop) < 2^-1022
    let e = exponent + drop as i32;
    let bits = 128 - kept.leading_zeros() as i32;
    bits + e <= -1022
}

/// The pairs near the quotient 2^-1022: operands whose quotient is within a few
/// units of the thresholds of the underflow of every mode.
fn near_least_normal(rng: &mut Rng) -> (f64, f64) {
    // Half of them with `x` below 1, where 2^-1022 x is in the subnormal grid and
    // `y` (a subnormal, `j` units of 2^-1074) takes quotients that no pair of
    // normal numbers can: between the double below 2^-1022 and 2^-1022, a
    // quotient is 1 - j s with s at least 2^-53 for normal operands.
    if rng.next() & 1 == 0 {
        let x = f64::from_bits((971 + rng.next() % 52) << 52 | rng.next() & ((1 << 52) - 1));
        let units = (rng.next() % 21) as f64 * 2f64.powi(-56);
        let big = x * 2f64.powi(52);
        let j = (big - big * units).round() as u64 + rng.next() % 5;
        return (f64::from_bits(j.saturating_sub(2).max(1)), x);
    }
    let x = f64::from_bits((1080 + rng.next() % 960) << 52 | rng.next() & ((1 << 52) - 1));
    // 2^-1022 x, then the quotient moved down by up to 2^-52 relative, in units of
    // 2^-56 (the thresholds are 2^-53 and 2^-54 below 2^-1022)
    // (one rounding: the quotient then has an offset of up to 2^-54 more)
    let units = (rng.next() % 21) as f64 * 2f64.powi(-56);
    let scaled = x * f64::from_bits(0x0010_0000_0000_0000);
    let y = fma(scaled, -units, scaled);
    let y = f64::from_bits((y.to_bits() as i64 + (rng.next() % 5) as i64 - 2) as u64);
    (y, x)
}

fn underflow_is_the_exact_rounding_in<R: Rounding>(seed: u64) {
    let mut rng = Rng(seed);
    let (mut at_least_normal, mut tiny_cases, mut checked) = (0usize, 0usize, 0usize);
    // results of exactly 2^-1022 that are tiny after rounding, and not
    let (mut edge_tiny, mut edge_not_tiny) = (0usize, 0usize);
    for _ in 0..200_000 {
        let (y, x) = near_least_normal(&mut rng);
        if !(y > 0.0 && y.is_finite() && x > 0.0 && x.is_finite()) {
            continue;
        }
        for (y, x) in [(y, x), (-y, x)] {
            let result = atan2_with::<R>(y, x);
            let status = flags::<R>(y, x, result);
            // The reference needs the quotient of the magnitudes: the sign of y
            // is in `negative`.
            let want = tiny_after_rounding::<R>(y, x);
            let got = status.contains(Status::UNDERFLOW);
            assert!(
                got == want,
                "{:?}: atan2({y:e}, {x:e}) = {result:e}: underflow {got}, exact {want}",
                R::MODE
            );
            assert!(status.contains(Status::INEXACT), "{y:e} {x:e}");
            at_least_normal += usize::from(result.abs() == f64::MIN_POSITIVE);
            tiny_cases += usize::from(want);
            if result.abs() == f64::MIN_POSITIVE {
                edge_tiny += usize::from(want);
                edge_not_tiny += usize::from(!want);
            }
            checked += 1;
        }
    }
    // The one quotient in the window between 2^-1022 (1 - 2^-53) and 2^-1022 that
    // two doubles can make is the lower end itself (|p / q - 1| is at least 2^-53
    // for two doubles of one binade): y = 2^-1022 (1 - 2^-53) x for a power of two
    // x. The angle is just under it: tiny in a mode that rounds away from zero,
    // which gives 2^-1022.
    for e in 53..1000u64 {
        let (x, y) = (
            f64::from_bits((e + 1023) << 52),
            f64::from_bits(e << 52 | ((1 << 52) - 1)),
        );
        for y in [y, -y] {
            let result = atan2_with::<R>(y, x);
            let want = tiny_after_rounding::<R>(y, x);
            assert_eq!(
                flags::<R>(y, x, result).contains(Status::UNDERFLOW),
                want,
                "{y:e} {x:e}"
            );
            if result.abs() == f64::MIN_POSITIVE {
                edge_tiny += usize::from(want);
                edge_not_tiny += usize::from(!want);
            }
        }
    }
    // Toward zero never rounds a value below 2^-1022 up to it.
    let rounds_up_to_it = R::MODE != RoundingMode::TowardZero;
    assert!(
        (at_least_normal > 100 || !rounds_up_to_it)
            && (edge_tiny > 100 || !rounds_up_to_it || R::MODE == RoundingMode::Nearest)
            && edge_not_tiny > 100
            && tiny_cases > 1000
            && checked > 100_000,
        "{at_least_normal} {edge_tiny} {edge_not_tiny} {tiny_cases} {checked}"
    );
}

#[test]
fn underflow_at_the_least_normal_is_the_exact_rounding_in_every_mode() {
    underflow_is_the_exact_rounding_in::<Nearest>(1);
    underflow_is_the_exact_rounding_in::<Upward>(2);
    underflow_is_the_exact_rounding_in::<Downward>(3);
    underflow_is_the_exact_rounding_in::<TowardZero>(4);
    println!("atan2 underflow: the flag is the exact unbounded rounding on 4 x 400000 pairs");
}

/// `ratio_below` on the pairs that sit on the thresholds: the quotient of the
/// largest double below 2^-1022 in the unbounded range (a double: y =
/// 0x1.fffffffffffffp-971, x = 2^52) and its neighbors.
#[test]
fn the_comparison_with_the_thresholds_is_exact() {
    let x = 2f64.powi(52);
    let y = f64::from_bits(0x034f_ffff_ffff_ffff);
    // |y/x| = 2^-1022 (1 - 2^-53): equal to the threshold of k = 53 (and below
    // the one of k = 54, which is 2^-1022 (1 - 2^-54)).
    assert!(ratio_below(y, x, 53, true));
    assert!(!ratio_below(y, x, 53, false));
    assert!(ratio_below(y, x, 54, false));
    let above = f64::from_bits(y.to_bits() + 1);
    assert!(!ratio_below(above, x, 53, true));
    assert!(!ratio_below(above, x, 54, false));
    // 2^-1022 itself: above both thresholds.
    let least_normal = f64::from_bits(0x0010_0000_0000_0000);
    assert!(!ratio_below(least_normal, 1.0, 53, true));
    assert!(!ratio_below(least_normal, 1.0, 54, true));
    // far below and far above
    assert!(ratio_below(f64::from_bits(1), 1.0, 53, false));
    assert!(!ratio_below(1.0, 1e300, 54, true));
    assert!(!ratio_below(1.0, 1e-300, 54, true));
    // the largest subnormal over 1: 2^-1022 (1 - 2^-52), below both
    let largest_subnormal = f64::from_bits(0x000f_ffff_ffff_ffff);
    assert!(ratio_below(largest_subnormal, 1.0, 53, false));
    assert!(ratio_below(largest_subnormal, 1.0, 54, false));
}
