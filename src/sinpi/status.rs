//! The exception flags of `sinpi`, computed from its own logic.
//!
//! The C raises them in the hardware status word as a side effect of the
//! arithmetic it runs; none of that can be read back from Rust (see
//! `crate::status`). Each flag is decided here from what the function knows,
//! and the oracle compares the result with the C's flags under `fesetround` of
//! each of the four modes, on every input of the rounding-mode comparison.

use super::sinpi_with;
use crate::rounding::Rounding;
use crate::status::Status;

/// `sinpi(x)` in the rounding mode `R` and the exception flags it raises: the
/// result is bit for bit that of [`sinpi_with`], and the flags are those that
/// CORE-MATH's `cr_sinpi` raises under `fesetround` of the mode (read there
/// with `fetestexcept`), with underflow after rounding as the type
/// [`Status`] documents.
///
/// - A NaN argument gives a NaN: invalid for a signaling NaN (quiet bit
///   clear), silent for a quiet one. An infinity has no sine: invalid, and a
///   NaN. The zeros give themselves, exactly, and raise nothing.
/// - An integer gives a zero and a half-integer gives +-1: exact, no flag.
///   Every integer and half-integer is one of these cases, and every `x` of
///   magnitude 2^52 and up is an integer.
/// - Every other argument raises inexact: sin(pi x) is transcendental for
///   each rational x that is not a multiple of 1/2 (Lindemann-Weierstrass
///   and Niven's theorem), so it is never a double.
/// - Underflow, with inexact, when the result is below 2^-1022 in magnitude
///   (a subnormal or a zero is impossible: the result is nonzero): only a
///   tiny argument has such a result (pi x rounded in the mode). The exact
///   value is just below pi |x|, and no result is exactly 2^-1022 from below,
///   so the test on the result is the test of tininess after rounding.
/// - sinpi never overflows or divides by zero.
pub fn sinpi_status<R: Rounding>(x: f64) -> (f64, Status) {
    let result = sinpi_with::<R>(x);
    (result, flags(x, result))
}

/// The flags of `sinpi(x)` given its rounded result.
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
    if aix == 0 || is_half_multiple(aix) {
        return Status::NONE;
    }
    let mut status = Status::INEXACT;
    // |result| < 2^-1022.
    if result.to_bits() & (!0u64 >> 1) < 0x0010_0000_0000_0000 {
        status |= Status::UNDERFLOW;
    }
    status
}

/// Whether sin(pi x) is exact for the finite |x| with the bits `aix`: x is an
/// integer or a half-integer, that is, it has no bit of weight below 1/2.
pub(crate) fn is_half_multiple(aix: u64) -> bool {
    let e = (aix >> 52) as i32;
    // |x| = m 2^(e - 1075) with m the 53-bit significand: a multiple of 1/2
    // exactly when e - 1075 >= -1, or when the low bits of m below 2^(1074 - e)
    // are zero.
    if e >= 1074 {
        return true;
    }
    if e < 1022 {
        return false; // 0 < |x| < 1/2
    }
    let m = (aix & ((1 << 52) - 1)) | (1 << 52);
    let below = 1074 - e; // the number of low bits of m with weight under 1/2
    m & ((1u64 << below) - 1) == 0
}
