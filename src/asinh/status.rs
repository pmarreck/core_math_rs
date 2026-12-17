//! The exception flags of `asinh`, computed from its own logic.
//!
//! The C raises them in the hardware status word as a side effect of the
//! arithmetic it runs; none of that can be read back from Rust (see
//! `crate::status`). Each flag is decided here from what the function knows,
//! and the oracle compares the result with the C's flags under `fesetround` of
//! each of the four modes, on every input of the rounding-mode comparison.

use super::asinh_with;
use crate::rounding::{Rounding, RoundingMode};
use crate::status::Status;

/// `asinh(x)` in the rounding mode `R` and the exception flags it raises: the
/// result is bit for bit that of [`asinh_with`], and the flags are those that
/// CORE-MATH's `cr_asinh` raises under `fesetround` of the mode (read there
/// with `fetestexcept`).
///
/// - A NaN argument gives a NaN: invalid for a signaling NaN (quiet bit
///   clear), silent for a quiet one.
/// - `asinh(+-0)` is `+-0` and `asinh(+-inf)` is `+-inf`, exact: no flag.
/// - Every other argument has a transcendental result (Lindemann-Weierstrass),
///   which is never a double: inexact, in any mode.
/// - Underflow, with inexact, for a nonzero argument below 2^-1022 in
///   magnitude, where the result (x - x^3/6 + ..., just below |x|) is the
///   argument or the double just before it toward zero, a subnormal or a
///   zero. For the argument 2^-1022 itself the result rounded with an
///   unbounded exponent range is 2^-1022 (and the flag is not raised) unless
///   the mode rounds the magnitude down, where it is just below 2^-1022:
///   toward zero, downward for a positive argument, upward for a negative
///   one. Nothing larger in magnitude has a tiny result: the double just below
///   a double above 2^-1022 is at least 2^-1022.
/// - Never overflow: asinh of the largest double is 710.48.
pub fn asinh_status<R: Rounding>(x: f64) -> (f64, Status) {
    let result = asinh_with::<R>(x);
    (result, flags::<R>(x))
}

/// The flags of `asinh(x)`.
fn flags<R: Rounding>(x: f64) -> Status {
    let bits = x.to_bits();
    let magnitude = bits & (!0u64 >> 1);
    if magnitude > 0x7ff0_0000_0000_0000 {
        // NaN: a signaling one (quiet bit clear) is invalid.
        return if bits & (1 << 51) == 0 {
            Status::INVALID
        } else {
            Status::NONE
        };
    }
    if magnitude == 0 || magnitude == 0x7ff0_0000_0000_0000 {
        // asinh(+-0) = +-0 and asinh(+-inf) = +-inf are exact.
        return Status::NONE;
    }
    let negative = bits >> 63 != 0;
    let toward_zero = match R::MODE {
        RoundingMode::Nearest => false,
        RoundingMode::Upward => negative,
        RoundingMode::Downward => !negative,
        RoundingMode::TowardZero => true,
    };
    // |x| < 2^-1022, or 2^-1022 exactly with the result below it.
    if magnitude < 0x0010_0000_0000_0000 || (magnitude == 0x0010_0000_0000_0000 && toward_zero) {
        return Status::INEXACT | Status::UNDERFLOW;
    }
    Status::INEXACT
}
