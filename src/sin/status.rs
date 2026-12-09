//! The exception flags of `sin`, computed from its own logic.
//!
//! The C raises them in the hardware status word as a side effect of the
//! arithmetic it runs; none of that can be read back from Rust (see
//! `crate::status`). Each flag is decided here from what the function knows,
//! and the oracle compares the result with the C's flags under `fesetround` of
//! each of the four modes, on every input of the rounding-mode comparison.

use super::sin_with;
use crate::rounding::Rounding;
use crate::status::Status;

/// `sin(x)` in the rounding mode `R` and the exception flags it raises: the
/// result is bit for bit that of [`sin_with`], and the flags are those that
/// CORE-MATH's `cr_sin` raises under `fesetround` of the mode (read there
/// with `fetestexcept`), with underflow after rounding as the type
/// [`Status`] documents.
///
/// - A NaN argument gives a NaN: invalid for a signaling NaN (quiet bit
///   clear), silent for a quiet one. An infinity has no sine: invalid, and a
///   NaN. The zeros give themselves, exactly, and raise nothing.
/// - Every other argument raises inexact: sin(x) is transcendental for each
///   nonzero finite x (Lindemann-Weierstrass), so it is never a double and
///   the rounding is never exact, in any mode.
/// - Underflow, with inexact, when the result is below 2^-1022 in magnitude
///   (a subnormal): only a subnormal or the least normal's argument can have
///   such a result, as it is `x` or the double next to it toward zero. The
///   exact sine of 2^-1022 is just below it, so the unbounded-exponent
///   rounding to 53 bits is 2^-1022 (not tiny) to nearest and away from zero,
///   and the double below (tiny) toward zero, and the result is in the same
///   place, so the test on the result is the test of tininess after rounding.
/// - sin never overflows or divides by zero.
pub fn sin_status<R: Rounding>(x: f64) -> (f64, Status) {
    let result = sin_with::<R>(x);
    (result, flags(x, result))
}

/// The flags of `sin(x)` given its rounded result.
fn flags(x: f64, result: f64) -> Status {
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
    // |result| < 2^-1022.
    if result.to_bits() & (!0u64 >> 1) < 0x0010_0000_0000_0000 {
        status |= Status::UNDERFLOW;
    }
    status
}
