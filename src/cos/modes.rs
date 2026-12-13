//! Correctly rounded cosine of a binary64 value in each of the four rounding
//! modes: the directed modes' fast path and entry points.
//!
//! The fast path's approximation `fh + fl` (see `approx`) stays in
//! round-to-nearest arithmetic: CORE-MATH's error bound `eps` holds in every
//! mode, so it holds there. Only the rounding test is the mode's, and it is
//! not the C's test: it is the one `sin` has, [`decide`] of
//! `src/rounding/decide.rs`, which gives the mode's result when the
//! approximation is further than `eps` from a double and otherwise sends the
//! argument to the accurate path (the C goes there for the same inputs, a few
//! in a thousand).
//!
//! The accurate path does not depend on the mode up to its last addition and
//! its table of exceptions (see `accurate`), so the result is correctly
//! rounded in each mode whenever the C's is.

use super::accurate::cos_large_accurate_with;
use super::approx::{self, EPS_LARGE, EPS_MODERATE};
use super::cos;
use crate::nan::{DEFAULT_NAN, quieted};
use crate::rounding::{Downward, Rounding, RoundingMode, TowardZero, Upward, decide, round_fma};

/// The correctly rounded cosine of `x` in the rounding mode `R`: the result of
/// CORE-MATH's `cr_cos` run under `fesetround` of that mode, bit for bit,
/// with the mode chosen by the type `R` ([`Nearest`](crate::Nearest),
/// [`Upward`], [`Downward`] or [`TowardZero`]) and never by the hardware.
///
/// The result is the double that mode rounds the exact cos(`x`) to. For a
/// tiny `x` (|x| < 2^-27) that is 1, or the double just below 1 in the modes
/// that round down (cos(`x`) is just below 1): `cos(+-0.0)` is 1 exactly. An
/// infinity or a NaN gives a NaN, in every mode.
pub fn cos_with<R: Rounding>(x: f64) -> f64 {
    // One function for each mode, each a copy of the body with the mode
    // folded in. `cos_with` must not hold the body itself: a function it
    // reaches would be exported, called through the symbol table, and no
    // longer the code of `cos`.
    match R::MODE {
        RoundingMode::Nearest => cos(x),
        RoundingMode::Upward => cos_upward(x),
        RoundingMode::Downward => cos_downward(x),
        RoundingMode::TowardZero => cos_toward_zero(x),
    }
}

#[inline(never)]
fn cos_upward(x: f64) -> f64 {
    cos_in::<Upward>(x)
}

#[inline(never)]
fn cos_downward(x: f64) -> f64 {
    cos_in::<Downward>(x)
}

#[inline(never)]
fn cos_toward_zero(x: f64) -> f64 {
    cos_in::<TowardZero>(x)
}

/// `cr_cos` of CORE-MATH in the mode `R`, for the directed modes.
#[inline(always)]
fn cos_in<R: Rounding>(x: f64) -> f64 {
    let z = x.abs();
    let t = z.to_bits();
    let e = (t >> 52) as i32;
    if e < 0x3ff - 27 {
        // |x| < 2^-27: the C's `fma(x, -x, 1.0)` in the mode, which the
        // helper rounds exactly for every x, including the products it
        // cannot represent (it emulates the fused operation).
        return round_fma::<R>(x, -x, 1.0);
    }
    if e < 0x3ff + 31 {
        // |x| < 2^31
        let (fh, fl) = approx::moderate(z);
        if let Some(r) = decide::<R>(fh, fl, EPS_MODERATE) {
            return r;
        }
        return cos_large_accurate_with::<R>(z);
    }
    if e == 0x7ff {
        // NaN, +Inf and -Inf: an infinity is invalid, a NaN quieted (nan.rs).
        if t == 0x7ffu64 << 52 {
            return DEFAULT_NAN; // +Inf or -Inf
        }
        return quieted(x); // NaN
    }
    cos_large_in::<R>(z)
}

/// `cr_cos_large` of CORE-MATH in the mode `R`: the fast path for |x| >= 2^31
/// (`z` is |x|).
#[inline(never)]
fn cos_large_in<R: Rounding>(z: f64) -> f64 {
    let (fh, fl) = approx::large(z);
    if let Some(r) = decide::<R>(fh, fl, EPS_LARGE) {
        return r;
    }
    cos_large_accurate_with::<R>(z)
}

#[cfg(test)]
mod tests;
