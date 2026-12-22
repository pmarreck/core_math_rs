//! The exception flags of `expf`, computed from its own logic.
//!
//! The C raises them in the hardware status word as a side effect of the
//! arithmetic it runs; none of that can be read back from Rust (see
//! `crate::status`). Each flag is decided here from what the function knows,
//! and the oracle compares the result with the C's flags under `fesetround` of
//! each of the four modes, on every input of the rounding-mode comparison (and
//! the exhaustive campaign on all 2^32 of them).

use super::expf_with;
use crate::rounding::Rounding;
use crate::status::Status;

/// `expf(x)` in the rounding mode `R` and the exception flags it raises: the
/// result is bit for bit that of [`expf_with`], and the flags are those that
/// CORE-MATH's `cr_expf` raises under `fesetround` of the mode (read there
/// with `fetestexcept`), with underflow after rounding as the type
/// [`Status`] documents (for binary32: below 2^-126).
///
/// - A NaN argument gives a NaN: invalid for a signaling NaN (quiet bit
///   clear), silent for a quiet one. The infinities and the zeros give exact
///   results (`expf(-inf)` is +0, `expf(+inf)` is +inf, `expf(+-0)` is 1) and
///   raise nothing.
/// - Every other argument raises inexact: exp(x) is transcendental for each
///   nonzero finite x (Lindemann-Weierstrass), so it is never a float and the
///   rounding is never exact, in any mode. That includes the tiny arguments
///   whose result rounds to 1.
/// - Overflow, with inexact, for x of at least 0x1.62e430p+6, the least float
///   above 128 ln 2 - 2^-24...: exp(x) then exceeds 2^128, so the result
///   rounded with an unbounded exponent range is beyond the largest float in
///   every mode. The float before it, 0x1.62e42ep+6, has an exp below the
///   largest float.
/// - Underflow, with inexact, when the result is below 2^-126 in magnitude (a
///   subnormal or a zero): a result that rounds to the least normal float
///   is not tiny after rounding.
pub fn expf_status<R: Rounding>(x: f32) -> (f32, Status) {
    let result = expf_with::<R>(x);
    (result, flags(x, result))
}

/// The flags of `expf(x)` given its rounded result.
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
    if aix == 0x7f80_0000 || aix == 0 {
        // expf(+-inf) and expf(+-0) are exact.
        return Status::NONE;
    }
    let mut status = Status::INEXACT;
    // x > 0x1.62e42ep+6 (positive, so the sign bit is clear).
    if ix > 0x42b1_7217 && ix >> 31 == 0 {
        status |= Status::OVERFLOW;
    }
    // |result| < 2^-126.
    if result.to_bits() & (!0u32 >> 1) < 0x0080_0000 {
        status |= Status::UNDERFLOW;
    }
    status
}
