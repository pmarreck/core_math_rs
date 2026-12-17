//! The exception flags of `acospi`, computed from its own logic.
//!
//! The C raises them in the hardware status word as a side effect of the
//! arithmetic it runs; none of that can be read back from Rust (see
//! `crate::status`). Each flag is decided here from what the function knows,
//! and the oracle compares the result with the C's flags under `fesetround` of
//! each of the four modes, on every input of the rounding-mode comparison.

use super::acospi_with;
use crate::rounding::Rounding;
use crate::status::Status;

/// `acospi(x)` in the rounding mode `R` and the exception flags it raises:
/// the result is bit for bit that of [`acospi_with`], and the flags are those
/// that CORE-MATH's `cr_acospi` raises under `fesetround` of the mode (read
/// there with `fetestexcept`).
///
/// - A NaN argument gives a NaN: invalid for a signaling NaN (quiet bit
///   clear), silent for a quiet one.
/// - An argument beyond 1 in magnitude, and an infinity, are outside the
///   domain: invalid, and a NaN.
/// - Zero (acospi is 1/2), 1 (+0) and -1 (1) give exact results: no flag. By
///   Niven's theorem acos(x)/pi is irrational for every other rational x, and
///   these are the only exact ones.
/// - Every other argument raises inexact, in every mode.
/// - acospi never overflows, underflows or divides by zero: its smallest
///   nonzero result is acospi(1 - 2^-53), about 2^-26.
pub fn acospi_status<R: Rounding>(x: f64) -> (f64, Status) {
    let result = acospi_with::<R>(x);
    (result, flags(x))
}

/// The flags of `acospi(x)`.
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
    // Beyond 1 in magnitude, including the infinities: no value.
    if aix > 0x3ff0_0000_0000_0000 {
        return Status::INVALID;
    }
    // Zero, 1 and -1.
    if aix == 0 || aix == 0x3ff0_0000_0000_0000 {
        return Status::NONE;
    }
    Status::INEXACT
}
