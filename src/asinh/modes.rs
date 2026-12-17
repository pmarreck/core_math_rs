//! Correctly rounded inverse hyperbolic sine of a binary64 value in each of
//! the four rounding modes: the directed modes' body and entry points.
//!
//! CORE-MATH's `cr_asinh` follows the mode of `fesetround`. Here the fast path
//! runs in round-to-nearest (`approximate`, the plain function's own code),
//! because CORE-MATH's error bound `eps` is stated for the arithmetic of the
//! approximation, and the mode decides what the C's rounding test decides:
//! the two sums `h + (l - eps)` and `h + (l + eps)`. The accurate paths
//! (`as_asinh_zero`, `as_asinh_refine`) are double-double arithmetic in
//! round-to-nearest up to their last sum, and the exceptional cases' sums,
//! which are the mode's. The tiny range is the C's `fma(-2^-60, x, x)` in the
//! mode.
//!
//! Where the port's result in a directed mode rests on CORE-MATH's bounds: the
//! C computes its fast path and its accurate paths in the directed arithmetic
//! of `fesetround`, the port in round-to-nearest, and both return the double
//! the mode rounds asinh(x) to whenever their error bounds hold (CORE-MATH's
//! analysis, stated for round-to-nearest arithmetic; the oracle compares the
//! two in every mode).

use super::asinh;
use super::fast::{Approx, Fast, TINY_SCALE, approximate};
use crate::b;
use crate::nan::quieted;
use crate::rounding::{
    Downward, Rounding, RoundingMode, TowardZero, Upward, round_fma, round_pair_scaled,
    round_product, round_sum,
};

/// The correctly rounded inverse hyperbolic sine of `x` in the rounding mode
/// `R`: the result of CORE-MATH's `cr_asinh` run under `fesetround` of that
/// mode, bit for bit, with the mode chosen by the type `R`
/// ([`Nearest`](crate::Nearest), [`Upward`], [`Downward`] or [`TowardZero`])
/// and never by the hardware.
///
/// The result is the double that mode rounds the exact asinh(`x`) to.
/// `asinh(+-0)` is `+-0` (exact) and `asinh(+-inf)` is `+-inf`, in every mode;
/// a NaN argument gives that NaN quieted. For 0 < |`x`| < 0x1.7137449123ef7p-26
/// asinh(x) = x - x^3/6 + ... is just below |`x`|, so the result is `x` or,
/// in a mode that rounds toward zero for the sign of `x`, the double just
/// before it on the side of zero.
pub fn asinh_with<R: Rounding>(x: f64) -> f64 {
    // One function for each mode, each a copy of the body with the mode folded
    // in. `asinh_with` must not hold the body itself: the nearest mode calls
    // `asinh`, which stays the code it was.
    match R::MODE {
        RoundingMode::Nearest => asinh(x),
        RoundingMode::Upward => asinh_upward(x),
        RoundingMode::Downward => asinh_downward(x),
        RoundingMode::TowardZero => asinh_toward_zero(x),
    }
}

#[inline(never)]
fn asinh_upward(x: f64) -> f64 {
    asinh_in::<Upward>(x)
}

#[inline(never)]
fn asinh_downward(x: f64) -> f64 {
    asinh_in::<Downward>(x)
}

#[inline(never)]
fn asinh_toward_zero(x: f64) -> f64 {
    asinh_in::<TowardZero>(x)
}

/// `cr_asinh` of CORE-MATH in the mode `R`, for the directed modes.
///
/// The test of the fast path is `round_pair_scaled`: the C's two sums with the
/// interval moved half a gap in the direction of the mode, which gives the
/// result of the C's test whenever it answers (its contract: `h` normal with a
/// normal half gap, `eps` at least four units in the last place of
/// `|l|` plus the half gap). It takes `|eps|`: the C's `eps` of the first
/// branch has the sign of `x`, and the test is the same with `eps` or `-eps`.
/// Where it declines, `c_test` runs the C's own test.
#[inline(always)]
fn asinh_in<R: Rounding>(x: f64) -> f64 {
    let fast = match approximate(x) {
        Approx::Tiny => {
            if x.to_bits() << 1 == 0 {
                return x; // +-0
            }
            // The C's `fma(-2^-60, x, x)` in the mode, exact for every x (a
            // subnormal one included): x or the double next to it toward zero.
            return round_fma::<R>(-TINY_SCALE, x, x);
        }
        Approx::NonFinite => return quieted(x), // +-inf or nan
        Approx::Test(fast) => fast,
    };
    if let Some(result) = decide::<R>(fast.h, fast.l, fast.eps) {
        return result;
    }
    c_test::<R>(x, &fast)
}

/// The result of the mode for a value within `|eps|` of `h + l` when that is
/// certain (`round_pair_scaled` on the magnitude of `eps`), and `None` when a
/// double lies within `|eps|` of `h + l` or the helper's conditions fail.
#[inline(always)]
fn decide<R: Rounding>(h: f64, l: f64, eps: f64) -> Option<f64> {
    round_pair_scaled::<R>(h, l, eps.abs())
}

/// The C's `lb` and `ub`: `h + (l - eps)` and `h + (l + eps)` in the mode.
#[inline(always)]
fn c_sums<R: Rounding>(h: f64, l: f64, eps: f64) -> (f64, f64) {
    let lb = round_sum::<R>(h, round_sum::<R>(l, -eps));
    let ub = round_sum::<R>(h, round_sum::<R>(l, eps));
    (lb, ub)
}

/// The C's `eps` of the first branch, `0x1.79p-53*x3h`, a product computed in
/// the mode, with `x3h = x2h * x` (the nearest one here: the test is on an
/// approximation either way, and its bound is the C's).
#[inline(always)]
fn first_eps<R: Rounding>(x2h: f64, x: f64) -> f64 {
    round_product::<R>(b(0x3ca7900000000000), x2h * x)
}

/// The C's own test of the fast path in the mode, and the accurate paths:
/// what `round_pair_scaled` could not settle. Out of line, so that the code
/// of the common case stays small.
///
/// The C's `eps` of the first branch is a product computed in the mode
/// (`first_eps`); the second branch's is a constant.
#[inline(never)]
#[cold]
fn c_test<R: Rounding>(x: f64, fast: &Fast) -> f64 {
    let eps = if x.abs() < b(0x3fbb000000000000) {
        first_eps::<R>(fast.x2h, x)
    } else {
        fast.eps
    };
    let (lb, ub) = c_sums::<R>(fast.h, fast.l, eps);
    if lb == ub {
        return lb;
    }
    fast.retry::<R>(x, lb)
}

#[cfg(test)]
mod tests;
