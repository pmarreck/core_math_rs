//! The exception flags of `atan`, computed from its own logic.
//!
//! The C raises them in the hardware status word as a side effect of the
//! arithmetic it runs; none of that can be read back from Rust (see
//! `crate::status`). Each flag is decided here from what the function knows,
//! and the oracle compares the result with the C's flags under `fesetround` of
//! each of the four modes, on every input of the rounding-mode comparison.

use super::atan_with;
use crate::rounding::{Rounding, RoundingMode};
use crate::status::Status;

/// The least normal double, 2^-1022, as bits: a nonzero argument below it is
/// subnormal.
const LEAST_NORMAL: u64 = 0x0010_0000_0000_0000;

/// `atan(x)` in the rounding mode `R` and the exception flags it raises: the
/// result is bit for bit that of [`atan_with`], and the flags are those that
/// CORE-MATH's `cr_atan` raises under `fesetround` of the mode (read there
/// with `fetestexcept`), with underflow after rounding as the type
/// [`Status`] documents.
///
/// - A NaN argument gives a NaN: invalid for a signaling NaN (quiet bit
///   clear), silent for a quiet one. The zeros give themselves, exactly, and
///   raise nothing.
/// - Every other argument raises inexact, an infinity included: atan(x) is
///   transcendental for each nonzero finite x (Lindemann-Weierstrass), and
///   atan(+-inf) is +-pi/2, which is not a double. So the result is never
///   exact, in any mode.
/// - Underflow, with inexact, for every nonzero subnormal argument. There
///   atan(x) = x - x^3/3 + ... is just below `x` in magnitude, and rounded to
///   53 bits with an unbounded exponent range (tininess after rounding) it
///   is `x` or the double next to it toward zero, below 2^-1022 either way.
///   For |x| = 2^-1022 the value is just below 2^-1022: rounded to nearest, or
///   in the direction that does not move toward zero, it is 2^-1022 itself
///   (not tiny, no underflow); in a mode that moves toward zero (toward zero,
///   downward for a positive `x`, upward for a negative one) it is the
///   double below 2^-1022 on the grid of the binade under it, tiny. For
///   every larger argument the result is not below 2^-1022 (the double
///   below `x` is at least 2^-1022).
/// - atan never overflows (|atan(x)| < pi/2) and never divides by zero.
pub fn atan_status<R: Rounding>(x: f64) -> (f64, Status) {
    (atan_with::<R>(x), flags::<R>(x))
}

/// The flags of `atan(x)`.
fn flags<R: Rounding>(x: f64) -> Status {
    let ix = x.to_bits();
    let aix = ix & (!0u64 >> 1);
    if aix > 0x7ff0_0000_0000_0000 {
        // NaN: a signaling one (quiet bit clear) is invalid.
        return if ix & (1 << 51) == 0 {
            Status::INVALID
        } else {
            Status::NONE
        };
    }
    if aix == 0 {
        return Status::NONE;
    }
    // The mode moves the result of 2^-1022 below it: toward zero always, and
    // downward for a positive argument, upward for a negative one.
    let negative = ix >> 63 != 0;
    let below = match R::MODE {
        RoundingMode::Nearest => false,
        RoundingMode::Upward => negative,
        RoundingMode::Downward => !negative,
        RoundingMode::TowardZero => true,
    };
    if aix < LEAST_NORMAL || (aix == LEAST_NORMAL && below) {
        return Status::INEXACT | Status::UNDERFLOW;
    }
    Status::INEXACT
}
