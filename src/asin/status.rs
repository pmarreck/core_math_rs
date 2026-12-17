//! The exception flags of `asin`, computed from its own logic.
//!
//! The C raises them in the hardware status word as a side effect of the
//! arithmetic it runs; none of that can be read back from Rust (see
//! `crate::status`). Each flag is decided here from what the function knows,
//! and the oracle compares the result with the C's flags under `fesetround` of
//! each of the four modes, on every input of the rounding-mode comparison.

use super::asin_with;
use crate::rounding::Rounding;
use crate::status::Status;

/// The least normal double, 2^-1022, as bits: a nonzero argument below it is
/// subnormal.
const LEAST_NORMAL: u64 = 0x0010_0000_0000_0000;
/// 1.0 as bits: a larger magnitude (up to the infinities) is outside the
/// domain.
const ONE: u64 = 0x3ff0_0000_0000_0000;

/// `asin(x)` in the rounding mode `R` and the exception flags it raises: the
/// result is bit for bit that of [`asin_with`], and the flags are those that
/// CORE-MATH's `cr_asin` raises under `fesetround` of the mode (read there
/// with `fetestexcept`), with underflow after rounding as the type
/// [`Status`] documents.
///
/// - A NaN argument gives a NaN: invalid for a signaling NaN (quiet bit
///   clear), silent for a quiet one. The zeros give themselves, exactly, and
///   raise nothing.
/// - An argument beyond 1 in magnitude, an infinity included, is outside the
///   domain: invalid, and a NaN.
/// - Every other argument raises inexact: asin(x) is transcendental for each
///   nonzero algebraic x in the domain (Lindemann-Weierstrass), and asin(+-1)
///   is +-pi/2, which is not a double. So the result is never exact, in any
///   mode.
/// - Underflow, with inexact, for every nonzero subnormal argument and no
///   other. asin(x) is `x + x^3/6 + ...` there, just beyond `x` in magnitude.
///   Rounded to 53 bits with an unbounded exponent range (tininess after
///   rounding) the result is `x` or the double next to it away from zero, and
///   for |x| < 2^-1022 that is below 2^-1022 in magnitude, tiny, in every
///   mode: even when the mode rounds the largest subnormal up, the value
///   with unbounded exponent range is the double above it on the 53-bit grid
///   of the binade below 2^-1022 (the result itself, 2^-1022, is then a
///   normal number: the test is on the argument, not on the result). For
///   |x| = 2^-1022 and above the value is not below 2^-1022.
/// - asin never overflows (|asin(x)| <= pi/2) and never divides by zero.
pub fn asin_status<R: Rounding>(x: f64) -> (f64, Status) {
    (asin_with::<R>(x), flags(x))
}

/// The flags of `asin(x)`.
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
    if aix > ONE {
        return Status::INVALID;
    }
    if aix == 0 {
        return Status::NONE;
    }
    if aix < LEAST_NORMAL {
        return Status::INEXACT | Status::UNDERFLOW;
    }
    Status::INEXACT
}
