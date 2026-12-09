//! The exception flags of `exp10`, computed from its own logic.
//!
//! The C raises them in the hardware status word as a side effect of the
//! arithmetic it runs; none of that can be read back from Rust (see
//! `crate::status`). Each flag is decided here from what the function knows,
//! in the same places the C raises it, and the oracle compares the result
//! with the C's flags under `fesetround` of each of the four modes, on every
//! input of the rounding-mode comparison.

use super::exp10_with;
use crate::rounding::Rounding;
use crate::status::Status;

/// 10^`x` in the rounding mode `R` and the exception flags it raises: the
/// result is bit for bit that of [`exp10_with`], and the flags are those that
/// CORE-MATH's `cr_exp10` raises under `fesetround` of the mode (read there
/// with `fetestexcept`), with underflow after rounding as the type
/// [`Status`] documents.
///
/// - A NaN argument gives a NaN: invalid for a signaling NaN (quiet bit
///   clear), silent for a quiet one. The infinities and the zeros give exact
///   results (`exp10(-inf)` is +0, `exp10(+inf)` is +inf, `exp10(+-0)` is 1)
///   and raise nothing.
/// - The integers from 1 to 22 have a result that is a double (10^22 =
///   2^22 * 5^22 and 5^22 < 2^53), so they raise nothing, in every mode.
/// - Every other argument raises inexact: 10^x is irrational for a rational
///   `x` that is not an integer, a power of ten that is not a double above
///   22 (and below 0, where it is not a dyadic rational). That includes the
///   tiny arguments whose result rounds to 1.
/// - Overflow, with inexact, for `x` above 0x1.34413509f79fep+8: 10^x is
///   then beyond 2^1024 in every mode (the largest finite double itself is
///   the result toward zero and downward, but the flag is raised all the
///   same). That `x` itself has 10^x below 2^1024 by a relative 1.2e-13,
///   which no mode rounds up.
/// - Underflow, with inexact, when the result is below 2^-1022 in magnitude
///   (a subnormal or a zero). A result that is subnormal as rounded to the
///   least subnormal's grid is also below 2^-1022 as rounded to 53 bits,
///   since the first is a subset of the second's grid and 2^-1022 is on
///   both. No argument has a result of exactly 2^-1022: the double
///   -0x1.33a7146f72a42p+8 has 10^x = 2^-1022 (1 - 6.3e-15) and the next
///   one up 2^-1022 (1 + 1.2e-13), so this is also what tininess before
///   rounding would give.
pub fn exp10_status<R: Rounding>(x: f64) -> (f64, Status) {
    let result = exp10_with::<R>(x);
    (result, flags(x, result))
}

/// The flags of 10^`x` given its rounded result.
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
    if aix == 0x7ff0_0000_0000_0000 || aix == 0 {
        // exp10(+-inf) and exp10(+-0) are exact.
        return Status::NONE;
    }
    // An integer from 1 to 22 gives a power of ten that is a double.
    if x == x.trunc() && (1.0..=22.0).contains(&x) {
        return Status::NONE;
    }
    let mut status = Status::INEXACT;
    // x > 0x1.34413509f79fep+8 (positive, so the sign bit is clear).
    if ix > 0x4073_4413_509f_79fe && ix >> 63 == 0 {
        status |= Status::OVERFLOW;
    }
    // |result| < 2^-1022.
    if result.to_bits() & (!0u64 >> 1) < 0x0010_0000_0000_0000 {
        status |= Status::UNDERFLOW;
    }
    status
}
