//! Correctly rounded tangent of a binary64 value in each of the four rounding
//! modes: the directed modes' fast path and entry points.
//!
//! The fast path, `tan_fast`, ends with its division of double-doubles (the
//! C's `fast_div`), and returns the quotient `h + l` with the bound `err` of
//! the whole computation: |h + l - tan(x)| < err. The path is not copied: it
//! does not contain the rounding test (that is the caller's `left == right`),
//! and it runs in round-to-nearest arithmetic here, the arithmetic its bound
//! `err` was proved for (the same argument as for `sin` and `cos`: the
//! approximation stays in round-to-nearest, the error bound holds, only the
//! test is the mode's). So the division needs no emulation: it is part of the
//! approximation, whose result is whatever it is, with its bound.
//!
//! The rounding test is the mode's, and it is not the C's test: it is
//! [`decide`] of `src/rounding/decide.rs`, which `sin` and `cos` share. It gives
//! the result of the mode when `h + l` is further than `err` from a double and
//! otherwise sends the argument to the accurate path (the C goes there for the
//! same inputs, a few in a thousand).
//!
//! The accurate path does not depend on the mode up to the conversion of its
//! 128-bit result to a double and its table of exceptions (see `accurate` and
//! `dint`), which are the mode's, so the result is correctly rounded in each
//! mode whenever the C's is.

use super::accurate::tan_accurate;
use super::tan;
use super::tan_fast;
use crate::b;
use crate::nan::{DEFAULT_NAN, quieted};
use crate::rounding::{Downward, Rounding, RoundingMode, TowardZero, Upward, decide, round_fma};

/// The correctly rounded tangent of `x` in the rounding mode `R`: the result
/// of CORE-MATH's `cr_tan` run under `fesetround` of that mode, bit for bit,
/// with the mode chosen by the type `R` ([`Nearest`](crate::Nearest),
/// [`Upward`], [`Downward`] or [`TowardZero`]) and never by the hardware.
///
/// The result is the double that mode rounds the exact tan(`x`) to. For a tiny
/// `x` (|x| <= 0x1.d12ed0af1a27ep-27) tan(`x`) is just beyond `x` in magnitude
/// (it is `x + x^3/3 + ...`), so the result is `x` or the double next to it
/// away from zero, as the mode says: `tan(+-0.0)` is the zero itself. An
/// infinity or a NaN gives a NaN, in every mode.
pub fn tan_with<R: Rounding>(x: f64) -> f64 {
    // One function for each mode, each a copy of the body with the mode
    // folded in. `tan_with` must not hold the body itself: a function it
    // reaches would be exported, called through the symbol table, and no
    // longer the code of `tan`.
    match R::MODE {
        RoundingMode::Nearest => tan(x),
        RoundingMode::Upward => tan_upward(x),
        RoundingMode::Downward => tan_downward(x),
        RoundingMode::TowardZero => tan_toward_zero(x),
    }
}

#[inline(never)]
fn tan_upward(x: f64) -> f64 {
    tan_in::<Upward>(x)
}

#[inline(never)]
fn tan_downward(x: f64) -> f64 {
    tan_in::<Downward>(x)
}

#[inline(never)]
fn tan_toward_zero(x: f64) -> f64 {
    tan_in::<TowardZero>(x)
}

/// `cr_tan` of CORE-MATH in the mode `R`, for the directed modes.
#[inline(always)]
fn tan_in<R: Rounding>(x: f64) -> f64 {
    if !x.is_finite() {
        // NaN, +Inf and -Inf: an infinity is invalid, a NaN quieted (nan.rs).
        if x.is_infinite() {
            return DEFAULT_NAN;
        }
        return quieted(x);
    }
    if x.abs() <= b(0x3e4d12ed0af1a27e) {
        if x == 0.0 {
            return x;
        }
        // The C's `fma(x, 0x1p-54, x)` in the mode: x (1 + 2^-54) rounded
        // as the helper does, exactly for every x (a subnormal one included).
        return round_fma::<R>(x, b(0x3c90000000000000), x);
    }
    let (h, l, err) = tan_fast(x);
    // `err` has the sign of `h` (it is `h` times a positive constant).
    if let Some(r) = decide::<R>(h, l, err.abs()) {
        return r;
    }
    tan_accurate::<R>(x)
}

#[cfg(test)]
mod tests;
