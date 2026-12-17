//! Correctly rounded inverse hyperbolic cosine of a binary64 value in each of
//! the four rounding modes: the directed modes' body and entry points.
//!
//! CORE-MATH's `cr_acosh` follows the mode of `fesetround`. Here the fast path
//! runs in round-to-nearest (`approximate`, the plain function's own code),
//! because CORE-MATH's error bound `eps` is stated for the arithmetic of the
//! approximation, and the mode decides what the C's rounding test decides:
//! the two sums `h + (l - eps)` and `h + (l + eps)`. The accurate paths
//! (`as_acosh_one`, `as_acosh_refine`) are double-double arithmetic in
//! round-to-nearest up to their last sum, and the exceptional cases' sums,
//! which are the mode's.
//!
//! Where the port's result in a directed mode rests on CORE-MATH's bounds: the
//! C computes its fast path and its accurate path in the directed arithmetic
//! of `fesetround`, the port in round-to-nearest, and both return the double
//! the mode rounds acosh(x) to whenever their error bounds hold (CORE-MATH's
//! analysis, stated for round-to-nearest arithmetic; the oracle compares the
//! two in every mode).

use super::acosh;
use super::exact::first_branch_root;
use super::fast::{INV_LOG2, Retry, approximate};
use super::refine::{as_acosh_one, as_acosh_refine};
use crate::b;
use crate::nan::{DEFAULT_NAN, quieted};
use crate::rounding::{
    Downward, Rounding, RoundingMode, TowardZero, Upward, round_pair_scaled, round_product,
    round_sum,
};

/// The correctly rounded inverse hyperbolic cosine of `x` in the rounding mode
/// `R`: the result of CORE-MATH's `cr_acosh` run under `fesetround` of that
/// mode, bit for bit, with the mode chosen by the type `R`
/// ([`Nearest`](crate::Nearest), [`Upward`], [`Downward`] or [`TowardZero`])
/// and never by the hardware.
///
/// The result is the double that mode rounds the exact acosh(`x`) to.
/// `acosh(1)` is +0 in every mode (never -0, even downward), `acosh(+inf)` is
/// +inf, an argument below 1 (-inf and the zeros included) gives
/// `DEFAULT_NAN`, and a NaN argument gives that NaN quieted, in every mode.
pub fn acosh_with<R: Rounding>(x: f64) -> f64 {
    // One function for each mode, each a copy of the body with the mode folded
    // in. `acosh_with` must not hold the body itself: the nearest mode calls
    // `acosh`, which stays the code it was.
    match R::MODE {
        RoundingMode::Nearest => acosh(x),
        RoundingMode::Upward => acosh_upward(x),
        RoundingMode::Downward => acosh_downward(x),
        RoundingMode::TowardZero => acosh_toward_zero(x),
    }
}

#[inline(never)]
fn acosh_upward(x: f64) -> f64 {
    acosh_in::<Upward>(x)
}

#[inline(never)]
fn acosh_downward(x: f64) -> f64 {
    acosh_in::<Downward>(x)
}

#[inline(never)]
fn acosh_toward_zero(x: f64) -> f64 {
    acosh_in::<TowardZero>(x)
}

/// `cr_acosh` of CORE-MATH in the mode `R`, for the directed modes.
///
/// The test of the fast path is `round_pair_scaled`: the C's two sums with the
/// interval moved half a gap in the direction of the mode, which gives the
/// result of the C's test whenever it answers (its contract: `h` normal with a
/// normal half gap, `eps` at least four units in the last place of
/// `|l|` plus the half gap). It takes `|eps|`: the C's `eps` is negative
/// where `ds` is (1 < x < 0x1.1e83e425aee63p+0), and the test is the same
/// with `eps` or `-eps`. Where it declines, `c_test` runs the C's own test.
#[inline(always)]
fn acosh_in<R: Rounding>(x: f64) -> f64 {
    let ix = x.to_bits();
    if ix >= 0x7ff0000000000000 {
        // x<0 or NaN/Inf
        let aix = ix << 1;
        if ix == 0x7ff0000000000000 || aix > 0x7ff_u64 << 53 {
            return quieted(x); // +inf or nan
        }
        return DEFAULT_NAN; // x < 0, -inf and -0 included
    }
    if (ix as i64) <= 0x3ff0000000000000 {
        // 0 <= x <= 1
        if ix == 0x3ff0000000000000 {
            return 0.0; // x=1, +0 in every mode
        }
        return DEFAULT_NAN; // 0 <= x < 1
    }
    let fast = approximate(x);
    if let Some(result) = decide::<R>(fast.h, fast.l, fast.eps) {
        return result;
    }
    c_test::<R>(x, fast.h, fast.l, fast.eps, fast.retry)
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

/// The C's `eps` of the first branch, `ds * 2^-50 - 2^-104 * sh`, with `h`
/// and `l` for `sh` and `ds`: both products are exact (a power of two), the
/// difference is rounded in the mode.
#[inline(always)]
fn first_eps<R: Rounding>(h: f64, l: f64) -> f64 {
    round_sum::<R>(l * b(0x3cd0000000000000), -(b(0x3970000000000000) * h))
}

/// The C's own test of the fast path in the mode, and the accurate path: what
/// `round_pair_scaled` could not settle. Out of line, so that the code of the
/// common case stays small.
///
/// The C's `eps` of the branch for 1 < x < 0x1.1e83e425aee63p+0 is itself a
/// difference computed in the mode (`first_eps`); the other branches' is a
/// constant.
#[inline(never)]
#[cold]
fn c_test<R: Rounding>(x: f64, h: f64, l: f64, eps: f64, retry: Retry) -> f64 {
    let eps = match retry {
        Retry::One { .. } => first_eps::<R>(h, l),
        Retry::Refine => eps,
    };
    let (lb, ub) = c_sums::<R>(h, l, eps);
    if lb == ub {
        return lb;
    }
    // `lb`, the lower sum, also gives the index of the accurate path.
    match retry {
        Retry::One { z } => {
            let (sh, sl) = first_branch_root::<R>(z);
            as_acosh_one::<R>(z, sh, sl)
        }
        Retry::Refine => as_acosh_refine::<R>(x, round_product::<R>(INV_LOG2, lb)),
    }
}

#[cfg(test)]
mod tests;
