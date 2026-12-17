//! The exception flags of `atanpi`, computed from its own logic.
//!
//! The C raises them in the hardware status word as a side effect of the
//! arithmetic it runs; none of that can be read back from Rust (see
//! `crate::status`). Each flag is decided here from what the function knows,
//! and the oracle compares the result with the C's flags under `fesetround` of
//! each of the four modes, on every input of the rounding-mode comparison.

use super::atanpi_with;
use crate::rounding::Rounding;
use crate::status::Status;

/// `atanpi(x)` in the rounding mode `R` and the exception flags it raises:
/// the result is bit for bit that of [`atanpi_with`], and the flags are those
/// that CORE-MATH's `cr_atanpi` raises under `fesetround` of the mode (read
/// there with `fetestexcept`), with underflow after rounding as the type
/// [`Status`] documents.
///
/// - A NaN argument gives a NaN: invalid for a signaling NaN (quiet bit
///   clear), silent for a quiet one.
/// - Zero (a zero of the same sign), +-1 (+-1/4) and an infinity (+-1/2) give
///   exact results: no flag. By Niven's theorem atan(x)/pi is irrational
///   for every other rational x, and these are the only exact ones.
/// - Every other argument raises inexact, in every mode.
/// - A tiny argument has the result atan(x)/pi, just below |x|/pi: underflow
///   when that is below 2^-1022 after rounding to 53 bits. The exact value
///   for the argument 0x1.921fb54442d18p-1021 is 2^-1022 (1 - 2^-54.5): it
///   rounds to 2^-1022 to nearest and upward (not tiny), and below it downward
///   and toward zero, where the result is below 2^-1022. For the argument
///   before it, 0x1.921fb54442d17p-1021, the exact value is 2^-1022 (1 -
///   2^-52.3): it is tiny in every mode, but rounded to the grid of the
///   subnormals it is 2^-1022 upward (for a positive argument), where the
///   53-bit rounding is below 2^-1022. No other argument has a result that
///   rounds to exactly 2^-1022 from below, so the test on the result is the
///   test of tininess after rounding, with this one argument.
/// - atanpi never overflows or divides by zero.
pub fn atanpi_status<R: Rounding>(x: f64) -> (f64, Status) {
    let result = atanpi_with::<R>(x);
    (result, flags(x, result))
}

/// The flags of `atanpi(x)` given its rounded result.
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
    // Zero, an infinity and +-1.
    if aix == 0 || aix == 0x7ff0_0000_0000_0000 || aix == 0x3ff0_0000_0000_0000 {
        return Status::NONE;
    }
    inexact_flags(aix, result)
}

/// The flags of an inexact result `result` for the argument of magnitude bits
/// `aix`, which is tiny (underflow too) when the result is below 2^-1022 or
/// is 2^-1022 reached from below (shared with asinpi, whose tiny results are
/// the same).
pub(crate) fn inexact_flags(aix: u64, result: f64) -> Status {
    let mut status = Status::INEXACT;
    let magnitude = result.to_bits() & (!0u64 >> 1);
    // |result| < 2^-1022, or 2^-1022 reached from below when the argument is
    // 0x1.921fb54442d17p-1021 (see above).
    if magnitude < 0x0010_0000_0000_0000
        || (magnitude == 0x0010_0000_0000_0000 && aix == 0x0029_21fb_5444_2d17)
    {
        status |= Status::UNDERFLOW;
    }
    status
}
