//! The exception flags of `tan`, computed from its own logic.
//!
//! The C raises them in the hardware status word as a side effect of the
//! arithmetic it runs; none of that can be read back from Rust (see
//! `crate::status`). Each flag is decided here from what the function knows,
//! and the oracle compares the result with the C's flags under `fesetround` of
//! each of the four modes, on every input of the rounding-mode comparison.

use super::tan_with;
use crate::rounding::Rounding;
use crate::status::Status;

/// The least normal double, 2^-1022, as bits: a nonzero argument below it is
/// subnormal.
const LEAST_NORMAL: u64 = 0x0010_0000_0000_0000;

/// `tan(x)` in the rounding mode `R` and the exception flags it raises: the
/// result is bit for bit that of [`tan_with`], and the flags are those that
/// CORE-MATH's `cr_tan` raises under `fesetround` of the mode (read there
/// with `fetestexcept`), with underflow after rounding as the type
/// [`Status`] documents.
///
/// - A NaN argument gives a NaN: invalid for a signaling NaN (quiet bit
///   clear), silent for a quiet one. An infinity has no tangent: invalid, and
///   a NaN. The zeros give themselves, exactly, and raise nothing.
/// - Every other argument raises inexact: tan(x) is transcendental for each
///   nonzero finite x (Lindemann-Weierstrass), so it is never a double and
///   the rounding is never exact, in any mode.
/// - Underflow, with inexact, for every nonzero subnormal argument and no
///   other. tan(x) is `x + x^3/3 + ...` there, just beyond `x` in magnitude.
///   Rounded to 53 bits with an unbounded exponent range (tininess after
///   rounding) the result is `x` or the double next to it away from zero, and
///   for |x| < 2^-1022 that is below 2^-1022 in magnitude, tiny, in every
///   mode: even when the mode rounds the largest subnormal up, the value
///   with unbounded exponent range is the double above it in the grid of the
///   binade below 2^-1022, still below 2^-1022 (the result itself, 2^-1022,
///   is then a normal number: the test is on the argument, not on the
///   result). For |x| = 2^-1022 and above the result is normal and the
///   unbounded-range value is not below 2^-1022. Every other result is far
///   from the subnormal range: |tan(x)| is at least |x| for |x| < 1 and, for
///   larger arguments, no double is within 2^-60.888 of a multiple of pi/2
///   (CORE-MATH's comment on its reduction), so the tangent is neither
///   below 2^-61 nor above 2^61 in magnitude.
/// - tan never overflows (|tan(x)| < 2^61, as just said, against 2^1024) and
///   never divides by zero (no double is a multiple of pi/2).
pub fn tan_status<R: Rounding>(x: f64) -> (f64, Status) {
    (tan_with::<R>(x), flags(x))
}

/// The flags of `tan(x)`.
fn flags(x: f64) -> Status {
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
    if aix == 0x7ff0_0000_0000_0000 {
        return Status::INVALID;
    }
    if aix == 0 {
        return Status::NONE;
    }
    let mut status = Status::INEXACT;
    if aix < LEAST_NORMAL {
        status |= Status::UNDERFLOW;
    }
    status
}
