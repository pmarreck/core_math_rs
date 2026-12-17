//! The exception flags of `acosh`, computed from its own logic.
//!
//! The C raises them in the hardware status word as a side effect of the
//! arithmetic it runs; none of that can be read back from Rust (see
//! `crate::status`). Each flag is decided here from what the function knows,
//! and the oracle compares the result with the C's flags under `fesetround` of
//! each of the four modes, on every input of the rounding-mode comparison.

use super::acosh_with;
use crate::rounding::Rounding;
use crate::status::Status;

/// `acosh(x)` in the rounding mode `R` and the exception flags it raises: the
/// result is bit for bit that of [`acosh_with`], and the flags are those that
/// CORE-MATH's `cr_acosh` raises under `fesetround` of the mode (read there
/// with `fetestexcept`).
///
/// - A NaN argument gives a NaN: invalid for a signaling NaN (quiet bit
///   clear), silent for a quiet one.
/// - An argument below 1 has no real inverse hyperbolic cosine: invalid. That
///   is every negative argument (-inf and -0 included) and every argument in
///   [+0, 1).
/// - `acosh(1)` is +0 and `acosh(+inf)` is +inf, exact: no flag, in any mode.
/// - Every other argument (a finite double above 1) has a transcendental
///   result (Lindemann-Weierstrass), which is never a double: inexact, in any
///   mode.
/// - Never overflow or underflow, and never division by zero: for a finite
///   double above 1 the result is between 2^-26 (acosh of 1 + 2^-52 is
///   about sqrt(2 * 2^-52) = 2^-25.5) and 710.5, so it is a normal double.
pub fn acosh_status<R: Rounding>(x: f64) -> (f64, Status) {
    let result = acosh_with::<R>(x);
    (result, flags(x))
}

/// The flags of `acosh(x)`.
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
    if bits == 0x7ff0_0000_0000_0000 || bits == 0x3ff0_0000_0000_0000 {
        // acosh(+inf) = +inf and acosh(1) = +0 are exact.
        return Status::NONE;
    }
    if bits >> 63 != 0 || bits < 0x3ff0_0000_0000_0000 {
        // Below 1: a negative number (-0 and -inf included), or in [+0, 1).
        return Status::INVALID;
    }
    Status::INEXACT
}
