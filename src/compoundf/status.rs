//! The exception flags of `compoundf`: `compoundf_status`, and what it adds to the body of
//! `cr_compoundf` (`compoundf_in`).
//!
//! The flags are IEEE 754's, recorded where the C's flow decides them (`Flags`): invalid for a
//! signaling NaN argument and for `x < -1`, division by zero for `compound(-1, y)` with a finite
//! `y < 0`, overflow and underflow with inexact for the results that leave the range, inexact for
//! every other result, and none for an exact result that is not a midpoint. Overflow and underflow
//! of the results the C converts from a double are decided by `convert_flags`
//! (`src/rounding/record.rs`): the result rounded to 24 bits with an unbounded exponent range
//! against the thresholds of the mode, on the double that CORE-MATH's rounding test shows to round
//! as the exact value does. Where the C restores the flags for a midpoint (a result that is half
//! way between two floats is inexact), the port raises inexact, as IEEE 754 requires.

use super::compoundf_in;
use crate::rounding::{Downward, Nearest, Rounding, RoundingMode, TowardZero, Upward};
use crate::status::Status;

/// `compoundf(x, y)` in the rounding mode `R` and the exception flags it raises: the result is bit
/// for bit that of [`compoundf_with`](super::compoundf_with), and the flags are those of IEEE
/// 754-2019 (9.2.1: `compound`) with underflow after rounding as the type [`Status`] documents
/// (for binary32, below 2^-126). A nonzero addend lost when computing
/// `1 + x` in binary64 does not make the power exact. The pinned C
/// implementation can clear inexact in this case.
///
/// - A signaling NaN in either argument gives a quiet NaN and raises invalid.
///   Otherwise `compoundf(±0, y)` returns 1, as does `compoundf(x, ±0)` for
///   `x >= -1` or a quiet NaN base. Other quiet NaNs propagate silently.
/// - For `x < -1` and a non-NaN exponent, the result is the default NaN with
///   invalid. For `x = -1`, a finite negative exponent gives positive infinity
///   with division by zero. Negative infinity as exponent gives the same result
///   silently. Positive exponents give zero. For `x = +∞`, a positive exponent
///   gives positive infinity and a negative exponent gives zero, both exact.
/// - Exactly representable finite results raise no flags. Other finite mathematical
///   results raise inexact. Rounding to 24 bits with unbounded exponent range determines
///   overflow (above the largest finite float) and underflow (below 2^-126).
pub fn compoundf_status<R: Rounding>(x: f32, y: f32) -> (f32, Status) {
    // As in `compoundf_with`: the generic function reaches no more than these.
    match R::MODE {
        RoundingMode::Nearest => status_nearest(x, y),
        RoundingMode::Upward => status_upward(x, y),
        RoundingMode::Downward => status_downward(x, y),
        RoundingMode::TowardZero => status_toward_zero(x, y),
    }
}

/// `compoundf_in` in the mode `R` with the flags it raises.
#[inline(always)]
fn status_in<R: Rounding>(x: f32, y: f32) -> (f32, Status) {
    let mut flags = Status::NONE;
    let result = compoundf_in::<R, Status>(x, y, &mut flags);
    (result, flags)
}

#[inline(never)]
fn status_nearest(x: f32, y: f32) -> (f32, Status) {
    status_in::<Nearest>(x, y)
}

#[inline(never)]
fn status_upward(x: f32, y: f32) -> (f32, Status) {
    status_in::<Upward>(x, y)
}

#[inline(never)]
fn status_downward(x: f32, y: f32) -> (f32, Status) {
    status_in::<Downward>(x, y)
}

#[inline(never)]
fn status_toward_zero(x: f32, y: f32) -> (f32, Status) {
    status_in::<TowardZero>(x, y)
}
