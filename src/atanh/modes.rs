//! Correctly rounded inverse hyperbolic tangent of a binary64 value in each of
//! the four rounding modes: the directed modes' body and entry points.
//!
//! CORE-MATH's `cr_atanh` follows the mode of `fesetround`. Here the fast path
//! runs in round-to-nearest (`approximate`, the plain function's own code),
//! because CORE-MATH's error bound `eps` is stated for the arithmetic of the
//! approximation, and the mode decides what the C's rounding test decides:
//! the two sums `h + (l - eps)` and `h + (l + eps)`. The accurate paths
//! (`as_atanh_zero`, `as_atanh_refine`) are double-double arithmetic in
//! round-to-nearest up to their last sum, and the exceptional cases' sums,
//! which are the mode's. The tiny range is the C's `fma(x, 2^-55, x)` in the
//! mode.
//!
//! Where the port's result in a directed mode rests on CORE-MATH's bounds: the
//! C computes its fast path and its accurate paths in the directed arithmetic
//! of `fesetround`, the port in round-to-nearest, and both return the double
//! the mode rounds atanh(x) to whenever their error bounds hold (CORE-MATH's
//! analysis, stated for round-to-nearest arithmetic; the oracle compares the
//! two in every mode).

use super::atanh;
use super::fast::{Approx, Fast, Retry, TINY_SCALE, approximate};
use crate::b;
use crate::rounding::{
    Downward, Rounding, RoundingMode, TowardZero, Upward, round_fma, round_pair_scaled,
    round_product, round_sum,
};

/// The correctly rounded inverse hyperbolic tangent of `x` in the rounding mode
/// `R`: the result of CORE-MATH's `cr_atanh` run under `fesetround` of that
/// mode, bit for bit, with the mode chosen by the type `R`
/// ([`Nearest`](crate::Nearest), [`Upward`], [`Downward`] or [`TowardZero`])
/// and never by the hardware.
///
/// The result is the double that mode rounds the exact atanh(`x`) to.
/// `atanh(+-0)` is `+-0` (exact), `atanh(+-1)` is `+-inf` (division by zero),
/// an argument of magnitude above 1 (an infinity included) gives
/// `DEFAULT_NAN`, and a NaN argument gives that NaN quieted, in every mode.
/// For 0 < |`x`| < 0x1.d12ed0af1a27fp-27 atanh(x) = x + x^3/3 + ... is just
/// beyond |`x`|, so the result is `x` or, in a mode that rounds away from zero
/// for the sign of `x`, the double just beyond it.
pub fn atanh_with<R: Rounding>(x: f64) -> f64 {
    // One function for each mode, each a copy of the body with the mode folded
    // in. `atanh_with` must not hold the body itself: the nearest mode calls
    // `atanh`, which stays the code it was.
    match R::MODE {
        RoundingMode::Nearest => atanh(x),
        RoundingMode::Upward => atanh_upward(x),
        RoundingMode::Downward => atanh_downward(x),
        RoundingMode::TowardZero => atanh_toward_zero(x),
    }
}

#[inline(never)]
fn atanh_upward(x: f64) -> f64 {
    atanh_in::<Upward>(x)
}

#[inline(never)]
fn atanh_downward(x: f64) -> f64 {
    atanh_in::<Downward>(x)
}

#[inline(never)]
fn atanh_toward_zero(x: f64) -> f64 {
    atanh_in::<TowardZero>(x)
}

/// `cr_atanh` of CORE-MATH in the mode `R`, for the directed modes.
///
/// The test of the fast path is `round_pair_scaled`: the C's two sums with the
/// interval moved half a gap in the direction of the mode, which gives the
/// result of the C's test whenever it answers (its contract: `h` normal with a
/// normal half gap, `eps` at least four units in the last place of
/// `|l|` plus the half gap). It takes `|eps|`: the C's `eps` of the first
/// branch has the sign of `x`, and the test is the same with `eps` or `-eps`.
/// Where it declines, `c_test` runs the C's own test.
#[inline(always)]
fn atanh_in<R: Rounding>(x: f64) -> f64 {
    let fast = match approximate(x) {
        Approx::Done(result) => return result,
        Approx::Tiny => {
            // The C's `fma(x, 2^-55, x)` in the mode, exact for every x (a
            // zero or a subnormal one included): x or the double next to it
            // away from zero.
            return round_fma::<R>(x, TINY_SCALE, x);
        }
        Approx::Test(fast) => fast,
    };
    if let Some(result) = decide_fast::<R>(fast.h, fast.l, fast.eps) {
        return result;
    }
    c_test::<R>(x, &fast)
}

/// The result of the mode for a value within `|eps|` of `h + l` when that is
/// certain (`round_pair_scaled` on the magnitude of `eps`), and `None` when a
/// double lies within `|eps|` of `h + l` or the helper's conditions fail.
#[inline(always)]
fn decide_fast<R: Rounding>(h: f64, l: f64, eps: f64) -> Option<f64> {
    round_pair_scaled::<R>(h, l, eps.abs())
}

/// The C's `lb` and `ub`: `h + (l - eps)` and `h + (l + eps)` in the mode.
#[inline(always)]
fn c_sums<R: Rounding>(h: f64, l: f64, eps: f64) -> (f64, f64) {
    let lb = round_sum::<R>(h, round_sum::<R>(l, -eps));
    let ub = round_sum::<R>(h, round_sum::<R>(l, eps));
    (lb, ub)
}

/// The C's `eps` of the first branch, `x*(x4*0x1.dp-53 + 0x1p-103)`, with
/// `x4` the fast path's `x^4` (the nearest one: the test is on an
/// approximation either way, and its bound is the C's): a product, a sum and a
/// product, each rounded in the mode.
#[inline(always)]
fn first_eps<R: Rounding>(x: f64, x4: f64) -> f64 {
    let inner = round_sum::<R>(
        round_product::<R>(x4, b(0x3cad000000000000)),
        b(0x3980000000000000),
    );
    round_product::<R>(x, inner)
}

/// The C's `eps` of the second branch, `38e-24 + dx2*0x1p-49`: the product by
/// a power of two is exact, the sum is rounded in the mode.
#[inline(always)]
fn second_eps<R: Rounding>(dx2: f64) -> f64 {
    round_sum::<R>(38e-24, dx2 * b(0x3ce0000000000000))
}

/// The C's own test of the fast path in the mode, and the accurate paths:
/// what `round_pair_scaled` could not settle. Out of line, so that the code of the common
/// case stays small.
#[inline(never)]
#[cold]
fn c_test<R: Rounding>(x: f64, fast: &Fast) -> f64 {
    let eps = match fast.retry {
        Retry::Zero { x4 } => first_eps::<R>(x, x4),
        Retry::Refine { dx2, .. } => second_eps::<R>(dx2),
    };
    let (lb, ub) = c_sums::<R>(fast.h, fast.l, eps);
    if lb == ub {
        return lb;
    }
    fast.retry::<R>(x)
}

#[cfg(test)]
mod tests;
