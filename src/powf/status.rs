//! The exception flags of `powf`: `powf_status`, and what it adds to the body of `cr_powf`
//! (`powf_in`).
//!
//! The flags are those of the C's own flow, recorded where the C raises them (`Flags`): invalid
//! for a signaling NaN argument and for a negative `x` with a `y` that is not an integer,
//! division by zero for `pow(+-0, y)` with `y < 0`, overflow and underflow with inexact for the
//! results that leave the range, inexact for every other result, and none for an exact result
//! (the C restores the flags of the entry of the call there: `set_flag`). Overflow and
//! underflow of the results the C converts from a double are decided by `convert_flags`
//! (`src/rounding/record.rs`): the result rounded to 24 bits with an unbounded exponent range
//! against the thresholds of the mode, on the double that CORE-MATH's rounding test shows to
//! round as the exact value does.

use super::powf_in;
use crate::rounding::{Downward, Nearest, Rounding, RoundingMode, TowardZero, Upward};
use crate::status::Status;

/// `powf(x, y)` in the rounding mode `R` and the exception flags it raises: the result is bit
/// for bit that of [`powf_with`](super::powf_with), and the flags are those that CORE-MATH's
/// `cr_powf` raises under `fesetround` of the mode (read there with `fetestexcept`), with
/// underflow after rounding as the type [`Status`] documents (for binary32: below 2^-126).
///
/// - A signaling NaN in either argument gives a quiet NaN and raises invalid.
///   Otherwise `powf(x, ±0)` and `powf(1, y)` return 1 without raising flags, even
///   when the other argument is a quiet NaN. Other quiet NaNs propagate silently.
/// - A negative finite `x` with a finite noninteger `y` gives a NaN and raises invalid.
///   `powf(+-0, y)` for a finite `y < 0` is an infinity and raises division by zero; the
///   infinities and the other zero results are exact and raise nothing.
/// - An exactly representable finite result raises nothing, even if subnormal.
///   Other finite mathematical results raise inexact. Rounding the magnitude to
///   24 bits with an unbounded exponent range determines overflow (above the largest
///   finite float) and underflow (below 2^-126), using the sign and rounding mode.
pub fn powf_status<R: Rounding>(x: f32, y: f32) -> (f32, Status) {
    // As in `powf_with`: the generic function reaches no more than these.
    match R::MODE {
        RoundingMode::Nearest => status_nearest(x, y),
        RoundingMode::Upward => status_upward(x, y),
        RoundingMode::Downward => status_downward(x, y),
        RoundingMode::TowardZero => status_toward_zero(x, y),
    }
}

/// `powf_in` in the mode `R` with the flags it raises.
#[inline(always)]
fn status_in<R: Rounding>(x: f32, y: f32) -> (f32, Status) {
    let mut flags = Status::NONE;
    let result = powf_in::<R, Status>(x, y, &mut flags);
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
