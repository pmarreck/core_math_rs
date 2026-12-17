//! The exception flags of `exp2m1`, computed from its own logic.
//!
//! The C raises them in the hardware status word as a side effect of the
//! arithmetic it runs; none of that can be read back from Rust (see
//! `crate::status`). Each flag is decided here from what the function knows,
//! and the oracle compares the result with the C's flags under `fesetround`
//! of each of the four modes, on every input of the rounding-mode comparison.

use super::exp2m1_with;
use crate::rounding::Rounding;
use crate::status::Status;

/// 2^`x` - 1 in the rounding mode `R` and the exception flags it raises: the
/// result is bit for bit that of [`exp2m1_with`], and the flags are those
/// that CORE-MATH's `cr_exp2m1` raises under `fesetround` of the mode (read
/// there with `fetestexcept`), with underflow after rounding as the type
/// [`Status`] documents.
///
/// - A NaN argument gives a NaN: invalid for a signaling NaN (quiet bit
///   clear), silent for a quiet one. The infinities and the zeros give exact
///   results (`exp2m1(-inf)` is -1, `exp2m1(+inf)` is +inf, `exp2m1(+-0)` is
///   `+-0`) and raise nothing.
/// - An integer argument from -53 to 53 has a result that is a double
///   (2^n - 1, exact with at most 53 bits), so it raises nothing, in every
///   mode. Every other argument raises inexact: 2^x - 1 is irrational for a
///   rational `x` that is not an integer, and for an integer beyond that
///   range it needs more than 53 bits (or, from 1024, overflows). That
///   includes the arguments of -54 and below, whose result rounds to -1 or
///   the double after it.
/// - Overflow, with inexact, for `x` above 1024, and for `x` = 1024 where
///   the result is infinite (to nearest and upward): 2^1024 - 1 is above the
///   largest double 2^1024 - 2^971 by less than half the gap to 2^1024 only
///   from below that rounding point, but rounded downward with an unbounded
///   exponent range it is the largest double itself, which is not beyond
///   the range, so downward and toward zero raise inexact only.
/// - Underflow, with inexact, for a tiny argument whose result, rounded to
///   53 bits with an unbounded exponent range, is below 2^-1022: |x| at most
///   0x1.71547652b82fdp-1022 in every mode, and in the modes that round the
///   magnitude down (toward zero, and upward for a negative argument) the
///   one argument above that whose result is just below 2^-1022 too, which is
///   a result below 2^-1022 as returned.
pub fn exp2m1_status<R: Rounding>(x: f64) -> (f64, Status) {
    let result = exp2m1_with::<R>(x);
    (result, flags(x, result))
}

/// The flags of 2^`x` - 1 given its rounded result.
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
        // exp2m1(+-inf) and exp2m1(+-0) are exact.
        return Status::NONE;
    }
    // 2^n - 1 for an integer n from -53 to 53 is a double.
    if x == x.trunc() && (-53.0..=53.0).contains(&x) {
        return Status::NONE;
    }
    let mut status = Status::INEXACT;
    if ix >> 63 == 0 && (x > 1024.0 || (x == 1024.0 && result.is_infinite())) {
        status |= Status::OVERFLOW;
    }
    // Tiny after rounding: |x| <= 0x1.71547652b82fdp-1022 in every mode, and
    // a result below 2^-1022 as returned.
    if aix <= 0x0017_1547_652b_82fd || result.to_bits() & (!0u64 >> 1) < 0x0010_0000_0000_0000 {
        status |= Status::UNDERFLOW;
    }
    status
}
