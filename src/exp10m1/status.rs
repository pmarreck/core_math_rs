//! The exception flags of `exp10m1`, computed from its own logic.
//!
//! The C raises them in the hardware status word as a side effect of the
//! arithmetic it runs; none of that can be read back from Rust (see
//! `crate::status`). Each flag is decided here from what the function knows,
//! and the oracle compares the result with the C's flags under `fesetround`
//! of each of the four modes, on every input of the rounding-mode comparison.

use super::exp10m1_with;
use crate::rounding::Rounding;
use crate::status::Status;

/// 10^`x` - 1 in the rounding mode `R` and the exception flags it raises: the
/// result is bit for bit that of [`exp10m1_with`], and the flags are those
/// that CORE-MATH's `cr_exp10m1` raises under `fesetround` of the mode (read
/// there with `fetestexcept`), with underflow after rounding as the type
/// [`Status`] documents.
///
/// - A NaN argument gives a NaN: invalid for a signaling NaN (quiet bit
///   clear), silent for a quiet one. The infinities and the zeros give exact
///   results (`exp10m1(-inf)` is -1, `exp10m1(+inf)` is +inf,
///   `exp10m1(+-0)` is `+-0`) and raise nothing.
/// - An integer argument from 1 to 15 has a result that is a double (10^n -
///   1 has at most 50 bits), so it raises nothing, in every mode. Every other
///   argument raises inexact: 10^x - 1 is irrational for a rational `x` that
///   is not an integer, and for an integer beyond that range it needs more
///   than 53 bits, or is -1 plus a tiny amount, or overflows. That includes
///   the arguments of -0x1.041704c068efp+4 and below, whose result rounds to
///   -1 or the double after it.
/// - Overflow, with inexact, for `x` above 0x1.34413509f79fep+8, in every
///   mode: 10^x - 1 is then beyond the largest double (the next double above
///   0x1.34413509f79fep+8 is above log10(2^1024)).
/// - Underflow, with inexact, for a tiny argument whose result, rounded to
///   53 bits with an unbounded exponent range, is below 2^-1022: the result
///   returned below 2^-1022, and the arguments up to 0x1.bcb7b1526e50cp-1024
///   in every mode (the result is then below 2^-1022 even where it rounds up
///   to it in the subnormal grid).
pub fn exp10m1_status<R: Rounding>(x: f64) -> (f64, Status) {
    let result = exp10m1_with::<R>(x);
    (result, flags(x, result))
}

/// The flags of 10^`x` - 1 given its rounded result.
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
        // exp10m1(+-inf) and exp10m1(+-0) are exact.
        return Status::NONE;
    }
    // 10^n - 1 for an integer n from 1 to 15 is a double.
    if x == x.trunc() && (1.0..=15.0).contains(&x) {
        return Status::NONE;
    }
    let mut status = Status::INEXACT;
    if ix >> 63 == 0 && aix > 0x4073_4413_509f_79fe {
        status |= Status::OVERFLOW;
    }
    // Tiny after rounding: |x| <= 0x1.bcb7b1526e50cp-1024 in every mode, and
    // a result below 2^-1022 as returned.
    if aix <= 0x0006_f2de_c549_b943 || result.to_bits() & (!0u64 >> 1) < 0x0010_0000_0000_0000 {
        status |= Status::UNDERFLOW;
    }
    status
}
