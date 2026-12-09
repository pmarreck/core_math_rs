//! The exception flags of `exp2`, computed from its own logic.
//!
//! The C raises them in the hardware status word as a side effect of the
//! arithmetic it runs; none of that can be read back from Rust (see
//! `crate::status`). Each flag is decided here from what the function knows,
//! in the same places the C raises it, and the oracle compares the result
//! with the C's flags under `fesetround` of each of the four modes, on every
//! input of the rounding-mode comparison.

use super::exp2_with;
use crate::rounding::Rounding;
use crate::status::Status;

/// 2^`x` in the rounding mode `R` and the exception flags it raises: the
/// result is bit for bit that of [`exp2_with`], and the flags are those that
/// CORE-MATH's `cr_exp2` raises under `fesetround` of the mode (read there
/// with `fetestexcept`), with underflow after rounding as the type
/// [`Status`] documents.
///
/// - A NaN argument gives a NaN: invalid for a signaling NaN (quiet bit
///   clear), silent for a quiet one. The infinities and the zeros give exact
///   results (`exp2(-inf)` is +0, `exp2(+inf)` is +inf, `exp2(+-0)` is 1)
///   and raise nothing.
/// - An integer argument from -1074 to 1023 has a result that is a double
///   (a power of two, subnormal below -1022), so it raises nothing, in every
///   mode: 2^x is exact there, and a subnormal result that is exact is not
///   an underflow.
/// - Every other argument raises inexact: 2^x is irrational for a rational
///   `x` that is not an integer, and for an integer it is a power of two that
///   is a double only in the range above (the integers from 1024 overflow,
///   and those from -1075 have a result below the least subnormal). That
///   includes the tiny arguments whose result rounds to 1.
/// - Overflow, with inexact, for `x` of at least 1024: 2^x is then at least
///   2^1024, beyond the largest double in every mode (the largest finite
///   double itself is the result toward zero and downward, but the flag is
///   raised all the same). The doubles below 1024 have 2^x below 2^1024 by a
///   relative 8e-14, which no mode rounds up to 2^1024.
/// - Underflow, with inexact, when the result is inexact and below 2^-1022 in
///   magnitude (a subnormal or a zero). A result that is subnormal as rounded
///   to the least subnormal's grid is also below 2^-1022 as rounded to 53
///   bits, since the first is a subset of the second's grid and 2^-1022 is on
///   both. No inexact argument has a result of exactly 2^-1022 (the double
///   after -1022 below it, -1022 - 2^-43, gives 2^-1022 (1 - 8e-14)), so this
///   is also what tininess before rounding would give.
pub fn exp2_status<R: Rounding>(x: f64) -> (f64, Status) {
    let result = exp2_with::<R>(x);
    (result, flags(x, result))
}

/// The flags of 2^`x` given its rounded result.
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
        // exp2(+-inf) and exp2(+-0) are exact.
        return Status::NONE;
    }
    // An integer from -1074 to 1023 gives a power of two that is a double.
    if x == x.trunc() && (-1074.0..=1023.0).contains(&x) {
        return Status::NONE;
    }
    let mut status = Status::INEXACT;
    // x >= 1024 (positive, so the sign bit is clear).
    if ix >= 0x4090_0000_0000_0000 && ix >> 63 == 0 {
        status |= Status::OVERFLOW;
    }
    // |result| < 2^-1022.
    if result.to_bits() & (!0u64 >> 1) < 0x0010_0000_0000_0000 {
        status |= Status::UNDERFLOW;
    }
    status
}
