//! Tests of the exact path against the fast path, in every mode.

use super::as_hypot_hard;
use crate::hypot::hypot_with;
use crate::rounding::{Downward, Nearest, Rounding, RoundingMode, TowardZero, Upward};

/// splitmix64, so that the inputs are the same on every run.
fn next(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

/// The exact path, which the fast path calls only where its double-double is
/// within 2^-99 of a double, is correct for every pair: it gives the
/// fast path's result where the fast path decides, in each mode. The pairs
/// are scaled as the C scales them (x in [1, 2), y not above x and above
/// 2^-27 x), the squares' sum below and above 4 (the root's significand has 53
/// and 54 bits there, where the last step of the directed modes differs).
fn exact_path_is_the_fast_path<R: Rounding>() {
    let mut state = 0x4859_5045_5254_0001;
    for _ in 0..400_000 {
        let x = f64::from_bits(0x3ff0_0000_0000_0000 | next(&mut state) >> 12);
        let shift = next(&mut state) % 27;
        let y = f64::from_bits((0x3ff0_0000_0000_0000 - (shift << 52)) | next(&mut state) >> 12);
        let y = if y > x { x } else { y };
        let (hard, fast) = (as_hypot_hard::<R, ()>(x, y, &mut ()), hypot_with::<R>(x, y));
        assert!(
            hard.to_bits() == fast.to_bits(),
            "hypot({x:e}, {y:e}): the exact path gives {hard:e}, the fast path {fast:e}"
        );
    }
}

#[test]
fn the_exact_path_is_the_fast_path_to_nearest() {
    exact_path_is_the_fast_path::<Nearest>();
}

#[test]
fn the_exact_path_is_the_fast_path_upward() {
    exact_path_is_the_fast_path::<Upward>();
}

#[test]
fn the_exact_path_is_the_fast_path_downward() {
    exact_path_is_the_fast_path::<Downward>();
}

#[test]
fn the_exact_path_is_the_fast_path_toward_zero() {
    exact_path_is_the_fast_path::<TowardZero>();
}

/// The significand of a double in [1, 4) in units of 2^-52 (a value in [2^52,
/// 2^54]).
fn units(x: f64) -> u64 {
    let (exponent, mantissa) = ((x.to_bits() >> 52) & 0x7ff, x.to_bits() & ((1 << 52) - 1));
    (mantissa | 1 << 52) << (exponent - 0x3ff)
}

/// The double of `n` units of 2^-52 (n even from 2^53).
fn of_units(n: u64) -> f64 {
    let shift = 63 - n.leading_zeros() - 52;
    f64::from_bits(((0x3ff + u64::from(shift)) << 52) | ((n >> shift) & ((1 << 52) - 1)))
}

/// `sqrt(x^2 + y^2)` rounded in the mode, by exact integer arithmetic, for
/// `x` in [1, 2) and `y` in [2^-8 x, x]: x^2 + y^2 in units of 2^-120 fits a
/// 128-bit integer, as does the square of every candidate.
fn reference<R: Rounding>(x: f64, y: f64) -> f64 {
    let mx = u128::from(units(x));
    let ey = i32::try_from((y.to_bits() >> 52) & 0x7ff).unwrap() - 0x3ff;
    let my = u128::from(y.to_bits() & ((1 << 52) - 1) | 1 << 52);
    let sum = ((mx * mx) << 16) + ((my * my) << (2 * ey + 16));
    let square = |n: u64| (u128::from(n) * u128::from(n)) << 16;
    let estimate = units((x * x + y * y).sqrt());
    // The greatest n (a candidate, even from 2^53) whose square is at most the sum.
    let step = |n: u64| if n >= 1 << 53 { 2 } else { 1 };
    let mut low = (estimate - 8) & !1;
    while square(low + step(low)) <= sum {
        low += step(low);
    }
    assert!(square(low) <= sum);
    let high = low + step(low);
    let exact = square(low) == sum;
    let upward = match R::MODE {
        RoundingMode::Nearest => {
            let double = u128::from(low + high);
            let midpoint = (double * double) << 14;
            !exact && (sum > midpoint || (sum == midpoint && (low / step(low)) % 2 == 1))
        }
        RoundingMode::Upward => !exact,
        RoundingMode::Downward | RoundingMode::TowardZero => false,
    };
    of_units(if upward { high } else { low })
}

/// The exact path against exact integer arithmetic, in every mode, on random
/// pairs and on pairs whose root is within a few ulps of 2 (where the
/// candidates of the directed modes cross into the binade above).
fn exact_path_is_exact<R: Rounding>() {
    let mut state = 0x4859_5045_5254_0002;
    for k in 0..300_000 {
        let (x, y) = if k % 2 == 0 {
            let x = f64::from_bits(0x3ff0_0000_0000_0000 | next(&mut state) >> 12);
            let y = f64::from_bits(
                (0x3ff0_0000_0000_0000 - ((next(&mut state) % 8) << 52)) | next(&mut state) >> 12,
            );
            (x, y.min(x))
        } else {
            // x^2 + y^2 within a few ulps of 4
            let y = f64::from_bits(0x3ff0_0000_0000_0000 | next(&mut state) >> 12) * 0.9;
            let root = (4.0 - y * y).sqrt();
            let x = f64::from_bits(root.to_bits() + next(&mut state) % 5 - 2);
            if x < 1.0 || x >= 2.0 || y < x * 0.004 || y > x {
                continue;
            }
            (x, y)
        };
        let (hard, want) = (as_hypot_hard::<R, ()>(x, y, &mut ()), reference::<R>(x, y));
        assert!(
            hard.to_bits() == want.to_bits(),
            "hypot({x:e}, {y:e}): the exact path gives {hard:e}, exact arithmetic {want:e}"
        );
    }
}

#[test]
fn the_exact_path_is_exact_to_nearest() {
    exact_path_is_exact::<Nearest>();
}

#[test]
fn the_exact_path_is_exact_upward() {
    exact_path_is_exact::<Upward>();
}

#[test]
fn the_exact_path_is_exact_downward() {
    exact_path_is_exact::<Downward>();
}

#[test]
fn the_exact_path_is_exact_toward_zero() {
    exact_path_is_exact::<TowardZero>();
}
