//! The exception flags of `cospi`, computed from its own logic.
//!
//! The C raises them in the hardware status word as a side effect of the
//! arithmetic it runs; none of that can be read back from Rust (see
//! `crate::status`). Each flag is decided here from what the function knows,
//! and the oracle compares the result with the C's flags under `fesetround` of
//! each of the four modes, on every input of the rounding-mode comparison.

use super::cospi_with;
use crate::rounding::Rounding;
use crate::sinpi::status::is_half_multiple;
use crate::status::Status;

/// `cospi(x)` in the rounding mode `R` and the exception flags it raises: the
/// result is bit for bit that of [`cospi_with`], and the flags are those that
/// CORE-MATH's `cr_cospi` raises under `fesetround` of the mode (read there
/// with `fetestexcept`).
///
/// - A NaN argument gives a NaN: invalid for a signaling NaN (quiet bit
///   clear), silent for a quiet one. An infinity has no cosine: invalid, and
///   a NaN.
/// - Zero, an integer (cospi is +-1) and a half-integer (cospi is +0) give
///   exact results: no flag. Every double of magnitude 2^52 and up is an
///   integer.
/// - Every other argument raises inexact: cos(pi x) is transcendental for
///   each rational x that is not a multiple of 1/2 (Lindemann-Weierstrass
///   and Niven's theorem), so it is never a double, in any mode.
/// - cospi never underflows: its smallest nonzero result is cos of pi times
///   a double next to a half-integer, at least pi 2^-53 in magnitude. It
///   never overflows or divides by zero.
pub fn cospi_status<R: Rounding>(x: f64) -> (f64, Status) {
    let result = cospi_with::<R>(x);
    (result, flags(x))
}

/// The flags of `cospi(x)`.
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
    if aix == 0 || is_half_multiple(aix) {
        return Status::NONE;
    }
    Status::INEXACT
}
