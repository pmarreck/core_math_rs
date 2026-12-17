//! The rounding modes and the exception flags of `hypot`: `hypot_with` and
//! `hypot_status`, and the recorder of flags that `hypot_in` writes to.
//!
//! The flags are IEEE 754's: inexact for every result that is not exact (the
//! exact ones are the zero cases, the Pythagorean pairs and the arguments
//! with a zero, which the C marks by restoring the flags its square root
//! raised), overflow when the rounded result with an unbounded exponent
//! range exceeds the largest double, underflow when it is tiny after
//! rounding (two subnormal arguments only) and inexact, invalid for a
//! signaling NaN. They are those of CORE-MATH's `cr_hypot` under `fesetround`
//! of the mode.

use super::{hypot, hypot_in};
use crate::rounding::{Downward, Nearest, Rounding, RoundingMode, TowardZero, Upward};
use crate::status::Status;

/// A recorder of the exception flags of a call: `()` records nothing, and
/// [`Status`] accumulates them.
pub(super) trait Flags {
    /// Whether anything is recorded: code that only computes flags is
    /// guarded by it, and vanishes from the functions that record nothing.
    const ON: bool;

    /// Records that the C raises `flag` here.
    fn raise(&mut self, flag: Status);
}

impl Flags for () {
    const ON: bool = false;

    #[inline(always)]
    fn raise(&mut self, _flag: Status) {}
}

impl Flags for Status {
    const ON: bool = true;

    #[inline(always)]
    fn raise(&mut self, flag: Status) {
        *self |= flag;
    }
}

/// The correctly rounded `sqrt(x^2 + y^2)` in the rounding mode `R`: the
/// result of CORE-MATH's `cr_hypot` run under `fesetround` of that mode, bit
/// for bit, with the mode chosen by the type `R` ([`Nearest`], [`Upward`],
/// [`Downward`] or [`TowardZero`]) and never by the hardware.
///
/// The result is the double that the mode rounds the exact value to. A
/// result beyond the largest double is an infinity or the largest finite
/// double, as the mode says.
///
/// [`Upward`]: crate::Upward
/// [`Downward`]: crate::Downward
/// [`TowardZero`]: crate::TowardZero
pub fn hypot_with<R: Rounding>(x: f64, y: f64) -> f64 {
    // One function for each mode, each a copy of the body with the mode
    // folded in.
    match R::MODE {
        RoundingMode::Nearest => hypot(x, y),
        RoundingMode::Upward => hypot_upward(x, y),
        RoundingMode::Downward => hypot_downward(x, y),
        RoundingMode::TowardZero => hypot_toward_zero(x, y),
    }
}

#[inline(never)]
fn hypot_upward(x: f64, y: f64) -> f64 {
    hypot_in::<Upward, ()>(x, y, &mut ())
}

#[inline(never)]
fn hypot_downward(x: f64, y: f64) -> f64 {
    hypot_in::<Downward, ()>(x, y, &mut ())
}

#[inline(never)]
fn hypot_toward_zero(x: f64, y: f64) -> f64 {
    hypot_in::<TowardZero, ()>(x, y, &mut ())
}

/// `sqrt(x^2 + y^2)` in the rounding mode `R` and the exception flags it
/// raises: the result is bit for bit that of [`hypot_with`], and the flags
/// are IEEE 754's, those that CORE-MATH's `cr_hypot` raises under
/// `fesetround` of the mode (read there with `fetestexcept`), with underflow
/// after rounding as the type [`Status`] documents.
///
/// - A signaling NaN in either argument is invalid and gives a NaN; a quiet
///   NaN gives a NaN silently, except next to an infinity, where the result
///   is `+inf`. The infinities give `+inf`, exactly.
/// - A zero argument gives the absolute value of the other, exactly.
/// - A result that is a double (`hypot(3, 4) = 5`, two subnormals whose
///   squares sum to a square) is exact and raises nothing. Every other
///   finite result raises inexact, with overflow when the result rounded
///   with an unbounded exponent range exceeds the largest double, and with
///   underflow when that rounded result is below 2^-1022 (possible only for
///   two subnormal arguments).
pub fn hypot_status<R: Rounding>(x: f64, y: f64) -> (f64, Status) {
    match R::MODE {
        RoundingMode::Nearest => status_nearest(x, y),
        RoundingMode::Upward => status_upward(x, y),
        RoundingMode::Downward => status_downward(x, y),
        RoundingMode::TowardZero => status_toward_zero(x, y),
    }
}

#[inline(always)]
fn status_in<R: Rounding>(x: f64, y: f64) -> (f64, Status) {
    let mut flags = Status::NONE;
    let result = hypot_in::<R, Status>(x, y, &mut flags);
    (result, flags)
}

#[inline(never)]
fn status_nearest(x: f64, y: f64) -> (f64, Status) {
    status_in::<Nearest>(x, y)
}

#[inline(never)]
fn status_upward(x: f64, y: f64) -> (f64, Status) {
    status_in::<Upward>(x, y)
}

#[inline(never)]
fn status_downward(x: f64, y: f64) -> (f64, Status) {
    status_in::<Downward>(x, y)
}

#[inline(never)]
fn status_toward_zero(x: f64, y: f64) -> (f64, Status) {
    status_in::<TowardZero>(x, y)
}
