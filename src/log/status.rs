//! The exception flags of `log`, computed from its own logic.
//!
//! The C raises them in the hardware status word as a side effect of the
//! arithmetic it runs; none of that can be read back from Rust (see
//! `crate::status`). Each flag is decided here from what the function knows,
//! and the oracle compares the result with the C's flags under `fesetround` of
//! each of the four modes, on every input of the rounding-mode comparison.

use super::log_with;
use crate::rounding::Rounding;
use crate::status::Status;

/// `log(x)` in the rounding mode `R` and the exception flags it raises: the
/// result is bit for bit that of [`log_with`], and the flags are those that
/// CORE-MATH's `cr_log` raises under `fesetround` of the mode (read there
/// with `fetestexcept`).
///
/// - A NaN argument gives a NaN: invalid for a signaling NaN (quiet bit
///   clear), silent for a quiet one.
/// - `log(+-0)` is -inf, an exact infinite result of finite operands: division
///   by zero. `log(+inf)` is +inf, exact, with no flag.
/// - A negative argument, `-inf` included, has no logarithm: invalid.
/// - `log(1)` is +0, exact: no flag, in any mode.
/// - Every other argument is a positive finite double other than 1, whose
///   logarithm is transcendental (Lindemann-Weierstrass) and so never a double:
///   inexact, in any mode.
/// - Never overflow or underflow: `|log(x)|` is between 2^-53 and 745.2 for a
///   positive finite double other than 1, so the result is a normal double.
pub fn log_status<R: Rounding>(x: f64) -> (f64, Status) {
    let result = log_with::<R>(x);
    (result, flags(x))
}

/// The flags of `log(x)`.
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
        return Status::DIVIDE_BY_ZERO;
    }
    if bits >> 63 != 0 {
        // A negative number, -inf included.
        return Status::INVALID;
    }
    if bits == 0x7ff0_0000_0000_0000 || bits == 0x3ff0_0000_0000_0000 {
        // log(+inf) = +inf and log(1) = +0 are exact.
        return Status::NONE;
    }
    Status::INEXACT
}
