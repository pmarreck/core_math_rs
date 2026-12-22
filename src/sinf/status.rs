//! The exception flags of `sinf`, computed from its own logic.
//!
//! The C raises them in the hardware status word as a side effect of the
//! arithmetic it runs; none of that can be read back from Rust (see
//! `crate::status`). Each flag is decided here from what the function knows,
//! and the oracle compares the result with the C's flags under `fesetround` of
//! each of the four modes, on every input of the rounding-mode comparison (and
//! the exhaustive campaign on all 2^32 of them).

use super::sinf_with;
use crate::rounding::Rounding;
use crate::status::Status;

/// `sinf(x)` in the rounding mode `R` and the exception flags it raises: the
/// result is bit for bit that of [`sinf_with`], and the flags are those that
/// CORE-MATH's `cr_sinf` raises under `fesetround` of the mode (read there
/// with `fetestexcept`), with underflow after rounding as the type
/// [`Status`] documents (for binary32: below 2^-126).
///
/// - A NaN argument gives a NaN: invalid for a signaling NaN (quiet bit
///   clear), silent for a quiet one. An infinity has no sine: invalid, and a
///   NaN. The zeros give themselves, exactly, and raise nothing.
/// - Every other argument raises inexact: sin(x) is transcendental for each
///   nonzero finite x (Lindemann-Weierstrass), so it is never a float and the
///   rounding is never exact, in any mode.
/// - Underflow, with inexact, when the result is below 2^-126 in magnitude (a
///   subnormal): only a subnormal or the least normal's argument can have such
///   a result, as it is `x` or the float next to it toward zero. The exact sine
///   of 2^-126 is just below it, so the unbounded-exponent rounding to 24 bits
///   is 2^-126 (not tiny) to nearest and away from zero, and the float below
///   (tiny) toward zero, and the result is in the same place, so the test on
///   the result is the test of tininess after rounding.
/// - sinf never overflows or divides by zero.
pub fn sinf_status<R: Rounding>(x: f32) -> (f32, Status) {
    let result = sinf_with::<R>(x);
    (result, flags(x, result))
}

/// The flags of `sinf(x)` given its rounded result.
fn flags(x: f32, result: f32) -> Status {
    let ix = x.to_bits();
    let aix = ix & (!0u32 >> 1);
    if aix > 0x7f80_0000 {
        // NaN: a signaling one (quiet bit clear) is invalid.
        return if ix & (1 << 22) == 0 {
            Status::INVALID
        } else {
            Status::NONE
        };
    }
    if aix == 0x7f80_0000 {
        return Status::INVALID;
    }
    if aix == 0 {
        return Status::NONE;
    }
    let mut status = Status::INEXACT;
    // |result| < 2^-126.
    if result.to_bits() & (!0u32 >> 1) < 0x0080_0000 {
        status |= Status::UNDERFLOW;
    }
    status
}
