//! A recorder of the exception flags of a call, for the functions whose flags
//! follow their code (`powf`, `compoundf`): `()` records nothing, so that the
//! plain functions compile to the code they have without flags, and
//! [`Status`] accumulates what the C raises.

use super::{Rounding, RoundingMode, to_f32};
use crate::status::Status;

/// A recorder of the exception flags of a call.
pub(crate) trait Flags {
    /// Whether anything is recorded: code that only computes flags is guarded
    /// by it, and vanishes from the functions that record nothing.
    const ON: bool;

    /// Records that the C raises `flag` here.
    fn raise(&mut self, flag: Status);

    /// Forgets what was recorded (the C's `set_flag(flag)` that restores the
    /// flags of the entry of the call).
    fn clear(&mut self);
}

impl Flags for () {
    const ON: bool = false;

    #[inline(always)]
    fn raise(&mut self, _flag: Status) {}

    #[inline(always)]
    fn clear(&mut self) {}
}

impl Flags for Status {
    const ON: bool = true;

    #[inline(always)]
    fn raise(&mut self, flag: Status) {
        *self |= flag;
    }

    #[inline(always)]
    fn clear(&mut self) {
        *self = Status::NONE;
    }
}

/// The overflow and underflow flags of converting the double `d`, which
/// approximates a result that is not a float (so the conversion is inexact), to
/// a float in the mode `R`.
///
/// Overflow is raised when the result rounded with an unbounded exponent range
/// exceeds the largest float, which for a magnitude `a` is `a >= 0x1.ffffffp+127`
/// to nearest, `a > 0x1.fffffep+127` where the mode rounds the magnitude up, and
/// `a >= 2^128` where it rounds the magnitude down. Underflow, with the inexact
/// flag the caller raises, when that rounded result is below 2^-126: `a <
/// 0x1.ffffffp-127` to nearest, `a < 0x1.fffffep-127` where the mode rounds the
/// magnitude up, `a < 2^-126` where it rounds it down. A positive result rounds
/// its magnitude up in the mode `Upward`, and a negative one in `Downward`;
/// `TowardZero` rounds it down. The caller guarantees that `d` is on the same side
/// of each threshold as the exact result (CORE-MATH's rounding test excludes the
/// neighborhood of the float grid and its midpoints, which the thresholds are).
#[inline(always)]
pub(crate) fn convert_flags<R: Rounding>(d: f64) -> Status {
    let a = d.abs();
    let up = match R::MODE {
        RoundingMode::Nearest | RoundingMode::TowardZero => false,
        RoundingMode::Upward => d > 0.0,
        RoundingMode::Downward => d < 0.0,
    };
    let (huge, tiny) = match (R::MODE, up) {
        (RoundingMode::Nearest, _) => (
            a >= f64::from_bits(0x47ef_ffff_f000_0000),
            a < f64::from_bits(0x380f_ffff_f000_0000),
        ),
        (_, true) => (
            a > f64::from_bits(0x47ef_ffff_e000_0000),
            a < f64::from_bits(0x380f_ffff_e000_0000),
        ),
        (_, false) => (
            a >= f64::from_bits(0x47f0_0000_0000_0000),
            a < f64::from_bits(0x3810_0000_0000_0000),
        ),
    };
    let mut status = Status::NONE;
    if huge {
        status |= Status::OVERFLOW;
    }
    if tiny {
        status |= Status::UNDERFLOW;
    }
    status
}

/// The flags of converting the double `d` to a float in the mode `R`, as the hardware raises them:
/// none where the float is `d`, else inexact with the overflow and underflow of [`convert_flags`].
/// For a result that the C converts after it has restored the flags (an exact or midpoint result).
#[inline(always)]
pub(crate) fn convert_status<R: Rounding>(d: f64) -> Status {
    if f64::from(to_f32::<R>(d)) == d {
        Status::NONE
    } else {
        Status::INEXACT | convert_flags::<R>(d)
    }
}

#[cfg(test)]
mod tests {
    use super::{convert_flags, convert_status};
    use crate::rounding::{Downward, Nearest, TowardZero, Upward};
    use crate::status::Status;

    #[test]
    fn the_thresholds_of_each_mode_and_sign_are_those_of_the_unbounded_rounding() {
        let f = f64::from_bits;
        let (o, u) = (Status::OVERFLOW, Status::UNDERFLOW);
        // Overflow: to nearest from 0x1.ffffffp+127, upward (for a positive value) from above
        // the largest float, and toward zero and downward from 2^128.
        assert_eq!(convert_flags::<Nearest>(f(0x47ef_ffff_f000_0000)), o);
        assert_eq!(
            convert_flags::<Nearest>(f(0x47ef_ffff_efff_ffff)),
            Status::NONE
        );
        assert_eq!(
            convert_flags::<Upward>(f(0x47ef_ffff_e000_0000)),
            Status::NONE
        );
        assert_eq!(convert_flags::<Upward>(f(0x47ef_ffff_e000_0001)), o);
        assert_eq!(
            convert_flags::<Downward>(f(0x47ef_ffff_e000_0001)),
            Status::NONE
        );
        assert_eq!(convert_flags::<Downward>(f(0x47f0_0000_0000_0000)), o);
        assert_eq!(
            convert_flags::<TowardZero>(f(0x47ef_ffff_ffff_ffff)),
            Status::NONE
        );
        // The negative value mirrors upward and downward.
        assert_eq!(convert_flags::<Downward>(-f(0x47ef_ffff_e000_0001)), o);
        assert_eq!(
            convert_flags::<Upward>(-f(0x47ef_ffff_e000_0001)),
            Status::NONE
        );
        // Underflow: below 0x1.ffffffp-127 to nearest, 0x1.fffffep-127 away from zero, 2^-126
        // toward zero.
        assert_eq!(convert_flags::<Nearest>(f(0x380f_ffff_efff_ffff)), u);
        assert_eq!(
            convert_flags::<Nearest>(f(0x380f_ffff_f000_0000)),
            Status::NONE
        );
        assert_eq!(convert_flags::<Upward>(f(0x380f_ffff_dfff_ffff)), u);
        assert_eq!(
            convert_flags::<Upward>(f(0x380f_ffff_e000_0000)),
            Status::NONE
        );
        assert_eq!(convert_flags::<Downward>(f(0x380f_ffff_ffff_ffff)), u);
        assert_eq!(
            convert_flags::<Downward>(f(0x3810_0000_0000_0000)),
            Status::NONE
        );
        assert_eq!(convert_flags::<TowardZero>(-f(0x380f_ffff_ffff_ffff)), u);
        assert_eq!(convert_flags::<Downward>(-f(0x380f_ffff_dfff_ffff)), u);
        assert_eq!(
            convert_flags::<Downward>(-f(0x380f_ffff_e000_0000)),
            Status::NONE
        );
        assert_eq!(convert_flags::<Upward>(-f(0x380f_ffff_ffff_ffff)), u);
        // A conversion that is exact raises nothing, any other is inexact.
        assert_eq!(convert_status::<Nearest>(1.5), Status::NONE);
        assert_eq!(
            convert_status::<Upward>(1.0 + 2f64.powi(-40)),
            Status::INEXACT
        );
        assert_eq!(
            convert_status::<Nearest>(f(0x47ef_ffff_f000_0000)),
            o | Status::INEXACT
        );
        // A zero is below every threshold.
        assert_eq!(convert_flags::<Nearest>(0.0), u);
    }
}
