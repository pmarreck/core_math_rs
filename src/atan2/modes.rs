//! Correctly rounded atan2 of two binary64 values in each of the four rounding
//! modes: the entry points.
//!
//! The body is `atan2_in` of mod.rs, `cr_atan2` with the mode a type. Its fast
//! path runs in round-to-nearest arithmetic, the arithmetic its error bounds
//! were established for (CORE-MATH's analysis, and for the first stage's `eps`
//! its measurement over 1.1e10 random pairs in the round-up mode), and each of
//! the two rounding tests is the mode's: to nearest the C's own test, and in a
//! directed mode [`decide`](crate::rounding::decide), which gives the result of
//! the mode where `h + l` is further than `eps` from a double (atan2 of two
//! nonzero finite doubles is never a double: it is a transcendental number) and
//! otherwise sends the pair on, to the second stage and then to the accurate
//! path, as the C does for the same inputs. The accurate path is integer
//! arithmetic and does not depend on the mode up to the operations listed at
//! `atan2_accurate` and `tint_tod`; the zeros and the infinities are the
//! sums of the two parts of a multiple of pi, rounded in the mode.
//!
//! So where the match with the C in a directed mode rests on CORE-MATH's error
//! bounds (their analysis for round-to-nearest arithmetic, and the first
//! stage's empirical bound), it rests on them being true bounds of the
//! approximation the port computes, which is the C's own round-to-nearest
//! computation; the C run under a directed mode computes its approximation in
//! that mode, and the oracle compares the two.

use super::{atan2, atan2_in};
use crate::rounding::{Downward, Nearest, Rounding, RoundingMode, TowardZero, Upward};

/// The correctly rounded `atan2(y, x)` in the rounding mode `R`: the result of
/// CORE-MATH's `cr_atan2` run under `fesetround` of that mode, bit for bit,
/// with the mode chosen by the type `R` ([`Nearest`](crate::Nearest),
/// [`Upward`], [`Downward`] or [`TowardZero`]) and never by the hardware.
///
/// The result is the double that the mode rounds the exact angle to, the
/// multiples of pi (`+-pi`, `+-pi/2`, `+-pi/4`, `+-3 pi/4`) included: each is
/// the double above or below the real number, as the mode says. A pair of
/// zeros or of infinities, or a zero with an infinity, has the value the C99
/// standard gives it. A tiny `y / x` gives a result next to `y / x` (a zero or
/// the least subnormal where it is below half of it). A NaN argument gives a
/// quiet NaN, as for [`atan2`](crate::atan2).
///
/// Where CORE-MATH cannot establish the rounding (on 32 known inputs to
/// nearest and on 164 in each directed mode, all with a subnormal `y`) the
/// result is the closest one its accurate path reached, as for
/// [`atan2`](crate::atan2); [`atan2_status`](crate::atan2_status) reports such
/// inputs.
pub fn atan2_with<R: Rounding>(y: f64, x: f64) -> f64 {
    // One function for each mode, each a copy of the body with the mode
    // folded in. `atan2_with` must not hold the body itself: a function it
    // reaches would be exported, called through the symbol table, and no
    // longer the code of `atan2`.
    match R::MODE {
        RoundingMode::Nearest => atan2(y, x),
        RoundingMode::Upward => {
            let (Ok(r) | Err(r)) = atan2_upward(y, x);
            r
        }
        RoundingMode::Downward => {
            let (Ok(r) | Err(r)) = atan2_downward(y, x);
            r
        }
        RoundingMode::TowardZero => {
            let (Ok(r) | Err(r)) = atan2_toward_zero(y, x);
            r
        }
    }
}

/// `cr_atan2` in the mode `R`: the result, or the closest result as the error
/// where the C gives up. Reaches only the functions below, one per mode.
pub(super) fn atan2_result<R: Rounding>(y: f64, x: f64) -> Result<f64, f64> {
    match R::MODE {
        RoundingMode::Nearest => atan2_nearest(y, x),
        RoundingMode::Upward => atan2_upward(y, x),
        RoundingMode::Downward => atan2_downward(y, x),
        RoundingMode::TowardZero => atan2_toward_zero(y, x),
    }
}

/// The nearest mode's copy for the status, which keeps the plain function's
/// own (`atan2`, `try_atan2`) free of it.
#[inline(never)]
fn atan2_nearest(y: f64, x: f64) -> Result<f64, f64> {
    atan2_in::<Nearest>(y, x)
}

#[inline(never)]
fn atan2_upward(y: f64, x: f64) -> Result<f64, f64> {
    atan2_in::<Upward>(y, x)
}

#[inline(never)]
fn atan2_downward(y: f64, x: f64) -> Result<f64, f64> {
    atan2_in::<Downward>(y, x)
}

#[inline(never)]
fn atan2_toward_zero(y: f64, x: f64) -> Result<f64, f64> {
    atan2_in::<TowardZero>(y, x)
}

#[cfg(test)]
mod tests;
