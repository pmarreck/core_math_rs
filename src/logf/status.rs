//! The exception flags of `logf`, computed from its own logic.
//!
//! The C raises them in the hardware status word as a side effect of the
//! arithmetic it runs; none of that can be read back from Rust (see
//! `crate::status`). Each flag is decided here from what the function knows,
//! and the oracle compares the result with the C's flags under `fesetround` of
//! each of the four modes, on every input of the rounding-mode comparison (and
//! the exhaustive campaign on all 2^32 of them).

use super::logf_with;
use crate::rounding::Rounding;
use crate::status::Status;

/// `logf(x)` in the rounding mode `R` and the exception flags it raises: the
/// result is bit for bit that of [`logf_with`], and the flags are those that
/// CORE-MATH's `cr_logf` raises under `fesetround` of the mode (read there
/// with `fetestexcept`).
///
/// - A NaN argument gives a NaN: invalid for a signaling NaN (quiet bit
///   clear), silent for a quiet one.
/// - A zero (either sign) gives -infinity and divides by zero, exactly.
/// - A negative argument, -infinity included, has no logarithm: invalid, and
///   the default NaN.
/// - +infinity gives +infinity, and 1 gives +0, both exactly, raising nothing.
/// - Every other argument (a positive finite one but 1) raises inexact: the
///   logarithm of an algebraic number but 1 is transcendental
///   (Lindemann-Weierstrass), so it is never a float and the rounding is
///   never exact, in any mode.
/// - logf never overflows or underflows: its results are between about -103.3
///   and 88.8 in magnitude, and the least in magnitude (for the float next to
///   1) is about 1.2e-7.
pub fn logf_status<R: Rounding>(x: f32) -> (f32, Status) {
    (logf_with::<R>(x), flags(x))
}

/// The flags of `logf(x)`.
fn flags(x: f32) -> Status {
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
    if aix == 0 {
        return Status::DIVIDE_BY_ZERO;
    }
    if ix >> 31 != 0 {
        // Negative, -inf included.
        return Status::INVALID;
    }
    if ix == 0x7f80_0000 || ix == 0x3f80_0000 {
        // logf(+inf) and logf(1) are exact.
        return Status::NONE;
    }
    Status::INEXACT
}
