//! Correctly rounded arctangent of a binary64 value in each of the four
//! rounding modes: the entry points and the rounding tests of `cr_atan`.
//!
//! The C never reads the mode: it relies on the hardware rounding every
//! operation under `fesetround`. Here the fast path runs in round-to-nearest
//! arithmetic, as CORE-MATH's error bounds (`epsp`, `epsm` and `e`, their
//! analysis for round-to-nearest arithmetic) are stated for it, and the
//! operations whose result the mode changes are emulated exactly:
//!
//! - the tiny argument, `fma(-2^-54, x, x)`, is [`round_fma`];
//! - the sum `ah + al` at the top of the range is [`round_sum`];
//! - the rounding tests of the fast path compare `ub` and `lb`, two sums each
//!   rounded in the mode. [`ends`] computes them as the C does, each sum a
//!   [`round_sum`]. The test of the central range first asks [`fast_form`],
//!   the shared [`round_pair_scaled`] for an interval `ah + al +- eps` (a
//!   result of it is one the C's test also gives), and runs the C's own,
//!   out of line ([`ends_directed`]), where it declines. The test of the small
//!   range has two different ends (`epsp` is twice `epsm` and both have the
//!   sign of `f`), which the shared helper does not state, so it is always the
//!   C's own;
//! - the accurate path's last sum and its table of exceptions (`refine.rs`).

use super::{atan, atan_in};
use crate::rounding::{
    Downward, Rounding, RoundingMode, TowardZero, Upward, round_pair_scaled, round_sum,
};

/// The correctly rounded arctangent of `x` in the rounding mode `R`: the
/// result of CORE-MATH's `cr_atan` run under `fesetround` of that mode, bit
/// for bit, with the mode chosen by the type `R` ([`Nearest`], [`Upward`],
/// [`Downward`] or [`TowardZero`]) and never by the hardware.
///
/// The result is the double that mode rounds the exact arctan(`x`) to.
/// `atan(+-0.0)` is the zero itself (exact). For 0 < |`x`| < 2^-27 the
/// arctangent is just below `x` in magnitude, so the result is `x` or, in a
/// mode that rounds below it, the double next to `x` toward zero. For
/// |`x`| at least 0x1.d02967c31cdb5p+53, up to infinity, it is the double
/// next to pi/2 that the mode chooses (pi/2 and its neighbor above, or pi/2's
/// double and the one below, with the sign of `x`). A NaN gives a quiet NaN
/// (its own payload), in every mode.
pub fn atan_with<R: Rounding>(x: f64) -> f64 {
    // One function for each mode, each a copy of the body with the mode
    // folded in. `atan_with` must not hold the body itself: a function it
    // reaches would be exported, called through the symbol table, and no
    // longer the code of `atan`.
    match R::MODE {
        RoundingMode::Nearest => atan(x),
        RoundingMode::Upward => atan_upward(x),
        RoundingMode::Downward => atan_downward(x),
        RoundingMode::TowardZero => atan_toward_zero(x),
    }
}

#[inline(never)]
fn atan_upward(x: f64) -> f64 {
    atan_in::<Upward>(x)
}

#[inline(never)]
fn atan_downward(x: f64) -> f64 {
    atan_in::<Downward>(x)
}

#[inline(never)]
fn atan_toward_zero(x: f64) -> f64 {
    atan_in::<TowardZero>(x)
}

/// The two ends of the C's rounding test, as it runs under `fesetround`: `ub`
/// is `(f + up) + outer` and `lb` is `(f + down) + outer`, each sum rounded in
/// the mode. The C returns `ub` when they agree, and otherwise calls its
/// accurate path with `ub`. To nearest the sums are plain additions.
#[inline(always)]
pub(super) fn ends<R: Rounding>(outer: f64, f: f64, up: f64, down: f64) -> (f64, f64) {
    let ub = round_sum::<R>(round_sum::<R>(f, up), outer);
    let lb = round_sum::<R>(round_sum::<R>(f, down), outer);
    (ub, lb)
}

/// [`ends`] out of line and cold, for the central range in a directed mode: the
/// fast form below decides all but a few calls in a thousand, and inlined at
/// its call the eight sums would grow the common path.
#[inline(never)]
#[cold]
pub(super) fn ends_directed<R: Rounding>(outer: f64, f: f64, up: f64, down: f64) -> (f64, f64) {
    ends::<R>(outer, f, up, down)
}

/// The shared fast form of the central range's test, in a directed mode:
/// [`round_pair_scaled`] on `|e|` (the C's `ub = (al + e) + ah` and `lb = (al -
/// e) + ah` are the same pair whatever the sign of `e`). It answers with the
/// result the C's test also gives, or declines (`None`, always for
/// round-to-nearest, where the C's test is two additions already) and the
/// caller runs the C's own test.
#[inline(always)]
pub(super) fn fast_form<R: Rounding>(ah: f64, al: f64, e: f64) -> Option<f64> {
    if R::MODE == RoundingMode::Nearest {
        return None;
    }
    round_pair_scaled::<R>(ah, al, e.abs())
}

#[cfg(test)]
mod tests;
