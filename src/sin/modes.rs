//! Correctly rounded sine of a binary64 value in each of the four rounding
//! modes: the directed modes' fast path and entry points.
//!
//! The fast path's approximation `fh + fl` (see `approx`) stays in
//! round-to-nearest arithmetic: CORE-MATH's error bound `eps` holds in every
//! mode, so it holds there. Only the rounding test is the mode's, and it is
//! not the C's test: the C rounds `fh + (fl - eps)` and `fh + (fl + eps)` in
//! the mode and returns the result when they agree. Here TwoSum splits the
//! sum `fh + fl` into the double nearest to it, `s`, and its error `e`
//! exactly. When `|e| > eps` the exact sine, which is within `eps` of
//! `fh + fl`, is on the side of `s` that `e`'s sign says, and no double lies
//! between it and `s`, so the result of any mode is `s` or the double next to
//! it on that side. When `|e| <= eps` the approximation is within `eps` of a
//! double and the accurate path decides. The C goes to its accurate path for
//! the same inputs, a few in a thousand.
//!
//! The accurate paths do not depend on the mode up to their last addition
//! (see `accurate`), so the result is correctly rounded in each mode whenever
//! the C's is.

use super::accurate::{sin_large_accurate_with, sin_small_accurate_with};
use super::approx::{self, EPS_LARGE, EPS_MODERATE};
use super::sin;
use crate::b;
use crate::nan::{DEFAULT_NAN, quieted};
use crate::rounding::{Downward, Rounding, RoundingMode, TowardZero, Upward, round_pair_scaled};

/// The correctly rounded sine of `x` in the rounding mode `R`: the result of
/// CORE-MATH's `cr_sin` run under `fesetround` of that mode, bit for bit,
/// with the mode chosen by the type `R` ([`Nearest`](crate::Nearest),
/// [`Upward`], [`Downward`] or [`TowardZero`]) and never by the hardware.
///
/// The result is the double that mode rounds the exact sin(`x`) to. For a
/// tiny `x` (|x| < 2^-26) that is `x`, or the double next to `x` toward zero
/// (zero for the least subnormal), as the mode says: sin(`x`) is just below
/// `x` in magnitude. `sin(+0.0)` and `sin(-0.0)` are the zeros themselves,
/// and an infinity or a NaN gives a NaN, in every mode.
pub fn sin_with<R: Rounding>(x: f64) -> f64 {
    // One function for each mode, each a copy of the body with the mode
    // folded in. `sin_with` must not hold the body itself: a function it
    // reaches would be exported, called through the symbol table, and no
    // longer the code of `sin`.
    match R::MODE {
        RoundingMode::Nearest => sin(x),
        RoundingMode::Upward => sin_upward(x),
        RoundingMode::Downward => sin_downward(x),
        RoundingMode::TowardZero => sin_toward_zero(x),
    }
}

#[inline(never)]
fn sin_upward(x: f64) -> f64 {
    sin_in::<Upward>(x)
}

#[inline(never)]
fn sin_downward(x: f64) -> f64 {
    sin_in::<Downward>(x)
}

#[inline(never)]
fn sin_toward_zero(x: f64) -> f64 {
    sin_in::<TowardZero>(x)
}

/// `cr_sin` of CORE-MATH in the mode `R`, for the directed modes.
#[inline(always)]
fn sin_in<R: Rounding>(x: f64) -> f64 {
    let t = x.to_bits();
    let e = ((t >> 52) & 0x7ff) as i32;
    if e < 0x3ff - 26 {
        // |x| < 2^-26
        if t << 1 == 0 {
            return x;
        }
        return tiny::<R>(x);
    }
    if e < 0x3ff + 31 {
        // |x| < 2^31
        let (fh, fl) = approx::moderate(x, (t >> 63) as usize);
        if let Some(r) = decide::<R>(fh, fl, EPS_MODERATE) {
            return r;
        }
        if x.abs() < b(0x3ef0000000000000) {
            // 0x1p-16
            return sin_small_accurate_with::<R>(x);
        }
        return sin_large_accurate_with::<R>(x);
    }
    if e == 0x7ff {
        // NaN, +Inf and -Inf: an infinity is invalid, a NaN quieted (nan.rs).
        if t << 1 == 0x7ffu64 << 53 {
            return DEFAULT_NAN; // +Inf or -Inf
        }
        return quieted(x); // NaN
    }
    sin_large_in::<R>(x)
}

/// `cr_sin_large` of CORE-MATH in the mode `R`: the fast path for |x| >= 2^31.
#[inline(never)]
fn sin_large_in<R: Rounding>(x: f64) -> f64 {
    let (fh, fl) = approx::large(x);
    if let Some(r) = decide::<R>(fh, fl, EPS_LARGE) {
        return r;
    }
    sin_large_accurate_with::<R>(x)
}

/// The sine of a nonzero `x` with |x| < 2^-26, which the C computes as
/// `fma(x, -0x1p-54, x)` under the mode: the exact value x (1 - 2^-54) rounded
/// in the mode.
///
/// That value is below |x| in magnitude and above the double next to `x`
/// toward zero, call it `p`: |x| 2^-54 is less than the gap between `p` and
/// `x`, even where |x| is a power of two and the gap below it is the smaller
/// one, and the neighbor of the least subnormal is zero. So rounding away from
/// zero gives `x`, and rounding toward zero gives `p`, which is one less in the
/// bits. The sine itself, x - x^3/6 + ..., lies between the same two doubles,
/// so the correctly rounded sine is the same. This needs none of the helpers'
/// limits on the size of a product (|x| can be subnormal). `Nearest` is not
/// used (it is `sin`'s own fused multiply-add) and gives `x`: the value is
/// within half a gap of `x`, with a tie only at a power of two, where `x` is
/// the even one.
#[inline(always)]
fn tiny<R: Rounding>(x: f64) -> f64 {
    let toward_zero = match R::MODE {
        RoundingMode::Nearest => false,
        RoundingMode::Upward => x < 0.0,
        RoundingMode::Downward => x > 0.0,
        RoundingMode::TowardZero => true,
    };
    if toward_zero {
        f64::from_bits(x.to_bits() - 1)
    } else {
        x
    }
}

/// The result of the mode `R` for a value within `eps` of `fh + fl`, when
/// that is certain; `None` when `fh + fl` is within `eps` of a double.
/// Exact for any `fh` and `fl`, with a chain of seven dependent operations
/// between the sum and the result.
///
/// `fh + fl = s + e` exactly (TwoSum is exact for finite operands), `s` the
/// double nearest to it, so `|e|` is at most half the gap between `s` and its
/// neighbor on `e`'s side. If `|e| > eps`, the value `v` is within `eps` of
/// `s + e` and so strictly on `e`'s side of `s`, and short of that neighbor
/// (`|e| + eps` is less than the gap); and it is not `s`, nor a double: it is
/// a sine of a nonzero argument. The result is then `s` or that neighbor, as
/// the mode chooses: `s` itself when the mode rounds from `v` toward `s`, the
/// neighbor when it rounds the other way. The choice is made without a branch
/// on the random sign of `e`, as a change to the bits of `s`: one more is the
/// next double away from zero, one less the next toward zero.
#[inline(always)]
fn decide_exact<R: Rounding>(fh: f64, fl: f64, eps: f64) -> Option<f64> {
    let s = fh + fl;
    let z = s - fh;
    let e = (fh - (s - z)) + (fl - z);
    // Only a tail above `eps` decides: a NaN one (from a sum or a TwoSum that
    // is not finite, or a NaN `fh` or `fl`) fails the comparison and declines,
    // as any does against a NaN `eps`.
    let decides = e.abs() > eps;
    if !decides {
        return None;
    }
    let s_positive = s > 0.0;
    let e_positive = e > 0.0;
    // The change to the magnitude of s, as a change to its bits: +1 away
    // from zero, -1 toward it. Upward moves up in value when e > 0, which
    // is away from zero for a positive s and toward it for a negative s.
    let sign = 2 * i64::from(s_positive) - 1;
    let delta = match R::MODE {
        RoundingMode::Nearest => 0,
        RoundingMode::Upward => i64::from(e_positive) * sign,
        RoundingMode::Downward => i64::from(!e_positive) * -sign,
        RoundingMode::TowardZero => -i64::from(s_positive != e_positive),
    };
    Some(f64::from_bits(s.to_bits().wrapping_add(delta as u64)))
}

/// The result of the mode `R` for a value within `eps` of `fh + fl`, when
/// that is certain; `None` when `fh + fl` is within `eps` of a double.
///
/// The fast form is [`round_pair_scaled`]: the same two additions as the C's
/// test, with the interval moved half a gap in the direction of the mode (the
/// half gap computed from the exponent of `fh`, early, off the chain that
/// follows `fl`), so the dependent chain is two additions long, as the C's. It
/// declines where the sum leaves the binade of `fh` or lands on its power of
/// two (about 1 argument in 20 here), and then [`decide_exact`] runs.
#[inline(always)]
fn decide<R: Rounding>(fh: f64, fl: f64, eps: f64) -> Option<f64> {
    match round_pair_scaled::<R>(fh, fl, eps) {
        Some(r) => Some(r),
        None => decide_exact::<R>(fh, fl, eps),
    }
}

#[cfg(test)]
mod tests;
