//! The exception flags of `atan2f`, computed from its own logic.
//!
//! The C raises them in the hardware status word as a side effect of the
//! arithmetic it runs; none of that can be read back from Rust (see
//! `crate::status`). Each flag is decided here from what the function knows,
//! and the oracle compares the result with the C's flags under `fesetround` of
//! each of the four modes, on every input of the rounding-mode comparison.

use super::atan2f_with;
use crate::rounding::{Rounding, RoundingMode};
use crate::status::Status;

/// `atan2f(y, x)` in the rounding mode `R` and the exception flags it raises:
/// the result is bit for bit that of [`atan2f_with`], and the flags are those
/// that CORE-MATH's `cr_atan2f` raises under `fesetround` of the mode (read
/// there with `fetestexcept`), with underflow after rounding as the type
/// [`Status`] documents (for binary32: below 2^-126).
///
/// - A NaN argument gives a NaN: invalid for a signaling NaN (quiet bit
///   clear) in either argument, silent for a quiet one.
/// - `atan2(+-0, x)` is `+-0` for `x` positive or +0, exact; `atan2(y, +inf)`
///   is `+-0` for a finite `y`, exact. Every other result is an angle that is
///   not a float (a multiple of pi, pi/2 or pi/4, or an arctangent of a
///   float, which is transcendental): inexact, in every mode.
/// - Underflow, with inexact, when the result rounded with an unbounded
///   exponent range is below 2^-126. For `x > 0` and tiny `t = |y/x|`,
///   `0 < t - atan(t) < t^3/3`. At the normal boundary this difference
///   is too small to cross a rounding threshold unless `t` equals it.
///   The thresholds are `0x1.ffffffp-127`
///   to nearest, `0x1.fffffep-127` away from zero and 2^-126 toward zero. A result
///   that is below 2^-126 is tiny; one that is 2^-126 is tiny where `|y| < T |x|` for
///   that threshold `T` (or equal to it: `T |x|` can be exactly `|y|` for the two thresholds of
///   24 bits, and the arctangent is below its argument, so the result is then below `T`).
pub fn atan2f_status<R: Rounding>(y: f32, x: f32) -> (f32, Status) {
    let result = atan2f_with::<R>(y, x);
    (result, flags::<R>(y, x, result))
}

/// The flags of `atan2f(y, x)` given its rounded result.
fn flags<R: Rounding>(y: f32, x: f32, result: f32) -> Status {
    let (uy, ux) = (y.to_bits(), x.to_bits());
    let (ay, ax) = (uy & (!0u32 >> 1), ux & (!0u32 >> 1));
    let signaling = |bits: u32| bits > 0x7f80_0000 && bits & (1 << 22) == 0;
    if signaling(ay) || signaling(ax) {
        return Status::INVALID;
    }
    if ay > 0x7f80_0000 || ax > 0x7f80_0000 {
        return Status::NONE;
    }
    // atan2(+-0, x) for x positive or +0, and atan2(y, +inf) for finite y: +-0, exact.
    let positive_x = ux >> 31 == 0;
    if (ay == 0 && positive_x) || (ay < 0x7f80_0000 && ax == 0x7f80_0000 && positive_x) {
        return Status::NONE;
    }
    let mut status = Status::INEXACT;
    let magnitude = result.to_bits() & (!0u32 >> 1);
    if magnitude < 0x0080_0000 || (magnitude == 0x0080_0000 && below_threshold::<R>(y, x)) {
        status |= Status::UNDERFLOW;
    }
    status
}

/// Whether the angle, of magnitude about `|y/x|` and rounded to 2^-126, is below the least
/// value that rounds to 2^-126 in the mode: `|y| <= T |x|` for the threshold `T` of the mode
/// and the sign of the result. For `x < 0` or `|y| >= |x|` the angle is not tiny.
fn below_threshold<R: Rounding>(y: f32, x: f32) -> bool {
    if x < 0.0 || y.abs() >= x.abs() {
        return false;
    }
    let negative = y.is_sign_negative();
    // The threshold for the magnitude: the least v whose unbounded rounding to 24 bits is 2^-126.
    let threshold = match (R::MODE, negative) {
        (RoundingMode::Nearest, _) => f64::from_bits(0x380f_ffff_f000_0000), // 0x1.ffffffp-127
        (RoundingMode::Upward, false) | (RoundingMode::Downward, true) => {
            f64::from_bits(0x380f_ffff_e000_0000) // 0x1.fffffep-127
        }
        _ => f64::from_bits(0x3810_0000_0000_0000), // 2^-126
    };
    // T|x| has at most 49 bits: exact in a double.
    f64::from(y.abs()) <= threshold * f64::from(x.abs())
}
