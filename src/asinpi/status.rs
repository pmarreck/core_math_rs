//! The exception flags of `asinpi`, computed from its own logic.
//!
//! The C raises them in the hardware status word as a side effect of the
//! arithmetic it runs; none of that can be read back from Rust (see
//! `crate::status`). Each flag is decided here from what the function knows,
//! and the oracle compares the result with the C's flags under `fesetround` of
//! each of the four modes, on every input of the rounding-mode comparison.

use super::asinpi_with;
use crate::atanpi::status::inexact_flags;
use crate::rounding::Rounding;
use crate::status::Status;

/// `asinpi(x)` in the rounding mode `R` and the exception flags it raises:
/// the result is bit for bit that of [`asinpi_with`], and the flags are those
/// that CORE-MATH's `cr_asinpi` raises under `fesetround` of the mode (read
/// there with `fetestexcept`), with underflow after rounding as the type
/// [`Status`] documents.
///
/// - A NaN argument gives a NaN: invalid for a signaling NaN (quiet bit
///   clear), silent for a quiet one.
/// - An argument beyond 1 in magnitude, and an infinity, are outside the
///   domain: invalid, and a NaN.
/// - Zero (a zero of the same sign) and +-1 (+-1/2) give exact results: no
///   flag. By Niven's theorem asin(x)/pi is irrational for every other
///   rational x, and these are the only exact ones.
/// - Every other argument raises inexact, in every mode.
/// - A tiny argument has the result asin(x)/pi, just above |x|/pi: underflow
///   when that is below 2^-1022 after rounding to 53 bits, as for atanpi
///   (`crate::atanpi::status`): every result below 2^-1022, and 2^-1022
///   itself for the argument 0x1.921fb54442d17p-1021 rounded away from zero.
/// - asinpi never overflows or divides by zero.
pub fn asinpi_status<R: Rounding>(x: f64) -> (f64, Status) {
    let result = asinpi_with::<R>(x);
    (result, flags(x, result))
}

/// The flags of `asinpi(x)` given its rounded result.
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
    // Beyond 1 in magnitude, including the infinities: no value.
    if aix > 0x3ff0_0000_0000_0000 {
        return Status::INVALID;
    }
    // Zero and +-1.
    if aix == 0 || aix == 0x3ff0_0000_0000_0000 {
        return Status::NONE;
    }
    inexact_flags(aix, result)
}
