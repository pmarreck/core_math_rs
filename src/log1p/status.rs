//! The exception flags of `log1p`, computed from its own logic.
//!
//! The C raises them in the hardware status word as a side effect of the
//! arithmetic it runs; none of that can be read back from Rust (see
//! `crate::status`). Each flag is decided here from what the function knows,
//! and the oracle compares the result with the C's flags under `fesetround` of
//! each of the four modes, on every input of the rounding-mode comparison.

use super::log1p_with;
use crate::rounding::{Rounding, RoundingMode};
use crate::status::Status;

/// `log1p(x)` in the rounding mode `R` and the exception flags it raises: the
/// result is bit for bit that of [`log1p_with`], and the flags are those that
/// CORE-MATH's `cr_log1p` raises under `fesetround` of the mode (read there
/// with `fetestexcept`).
///
/// - A NaN argument gives a NaN: invalid for a signaling NaN (quiet bit
///   clear), silent for a quiet one.
/// - `log1p(+-0)` is `+-0` and `log1p(+inf)` is +inf, exact: no flag.
/// - `log1p(-1)` is -inf, an exact infinite result of a finite operand:
///   division by zero.
/// - An argument below -1, -inf included, has no real logarithm: invalid.
/// - Every other argument has a transcendental result (Lindemann-Weierstrass),
///   which is never a double: inexact, in any mode.
/// - Underflow, with inexact, for a nonzero argument below 2^-1022 in
///   magnitude, where the result is the argument or the double just below it
///   (a subnormal, or a zero). For the argument +2^-1022 itself the result
///   rounded with an unbounded exponent range is 2^-1022 (and the flag is not
///   raised) unless the mode rounds down (downward, toward zero), where it is
///   just below 2^-1022; for -2^-1022 the double below is farther from zero.
///   Nothing larger in magnitude has a tiny result: the double just below a
///   positive double above 2^-1022 is at least 2^-1022.
/// - Never overflow: log1p of the largest double is 709.78.
pub fn log1p_status<R: Rounding>(x: f64) -> (f64, Status) {
    let result = log1p_with::<R>(x);
    (result, flags::<R>(x))
}

/// The flags of `log1p(x)`.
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
    if magnitude == 0 || bits == 0x7ff0_0000_0000_0000 {
        // log1p(+-0) = +-0 and log1p(+inf) = +inf are exact.
        return Status::NONE;
    }
    if bits == 0xbff0_0000_0000_0000 {
        return Status::DIVIDE_BY_ZERO;
    }
    if bits >> 63 != 0 && magnitude >= 0x3ff0_0000_0000_0000 {
        // Below -1 (and -inf).
        return Status::INVALID;
    }
    let below =
        bits >> 63 == 0 && matches!(R::MODE, RoundingMode::Downward | RoundingMode::TowardZero);
    // |x| < 2^-1022, or +2^-1022 exactly with the result below it.
    if magnitude < 0x0010_0000_0000_0000 || (magnitude == 0x0010_0000_0000_0000 && below) {
        return Status::INEXACT | Status::UNDERFLOW;
    }
    Status::INEXACT
}
