//! The exception flags of `atanh`, computed from its own logic.
//!
//! The C raises them in the hardware status word as a side effect of the
//! arithmetic it runs; none of that can be read back from Rust (see
//! `crate::status`). Each flag is decided here from what the function knows,
//! and the oracle compares the result with the C's flags under `fesetround` of
//! each of the four modes, on every input of the rounding-mode comparison.

use super::atanh_with;
use crate::rounding::Rounding;
use crate::status::Status;

/// `atanh(x)` in the rounding mode `R` and the exception flags it raises: the
/// result is bit for bit that of [`atanh_with`], and the flags are those that
/// CORE-MATH's `cr_atanh` raises under `fesetround` of the mode (read there
/// with `fetestexcept`).
///
/// - A NaN argument gives a NaN: invalid for a signaling NaN (quiet bit
///   clear), silent for a quiet one.
/// - `atanh(+-0)` is `+-0`, exact: no flag.
/// - `atanh(+-1)` is `+-inf`, an exact infinite result of a finite operand:
///   division by zero.
/// - An argument of magnitude above 1, an infinity included, has no real
///   inverse hyperbolic tangent: invalid.
/// - Every other argument has a transcendental result (Lindemann-Weierstrass),
///   which is never a double: inexact, in any mode.
/// - Underflow, with inexact, for a nonzero argument below 2^-1022 in
///   magnitude, where the result x + x^3/3 + ... is beyond |x| by less than
///   the least subnormal: the argument or the double just beyond it away from
///   zero, whichever the mode picks, a subnormal or (for the largest
///   subnormal, upward) the least normal 2^-1022. The result rounded with an
///   unbounded exponent range is still below 2^-1022 there (the C's comment:
///   atanh(2^-1022 - 2^-1074) rounds upward to 2^-1022 - 2^-1075), so the
///   flag depends on the argument, not on the result. For |x| = 2^-1022 and
///   above the result is not tiny.
/// - Never overflow: atanh of the doubles just below 1 is 18.72.
pub fn atanh_status<R: Rounding>(x: f64) -> (f64, Status) {
    let result = atanh_with::<R>(x);
    (result, flags(x))
}

/// The flags of `atanh(x)`.
fn flags(x: f64) -> Status {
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
    if magnitude == 0 {
        // atanh(+-0) = +-0 is exact.
        return Status::NONE;
    }
    if magnitude == 0x3ff0_0000_0000_0000 {
        return Status::DIVIDE_BY_ZERO;
    }
    if magnitude > 0x3ff0_0000_0000_0000 {
        // Beyond 1 in magnitude, the infinities included.
        return Status::INVALID;
    }
    // 0 < |x| < 2^-1022.
    if magnitude < 0x0010_0000_0000_0000 {
        return Status::INEXACT | Status::UNDERFLOW;
    }
    Status::INEXACT
}
