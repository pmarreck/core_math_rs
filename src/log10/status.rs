//! The exception flags of `log10`, computed from its own logic.
//!
//! The C raises them in the hardware status word as a side effect of the
//! arithmetic it runs; none of that can be read back from Rust (see
//! `crate::status`). Each flag is decided here from what the function knows,
//! and the oracle compares the result with the C's flags under `fesetround` of
//! each of the four modes, on every input of the rounding-mode comparison.

use super::log10_with;
use crate::rounding::Rounding;
use crate::status::Status;

/// `log10(x)` in the rounding mode `R` and the exception flags it raises: the
/// result is bit for bit that of [`log10_with`], and the flags are those that
/// CORE-MATH's `cr_log10` raises under `fesetround` of the mode (read there
/// with `fetestexcept`).
///
/// - A NaN argument gives a NaN: invalid for a signaling NaN (quiet bit
///   clear), silent for a quiet one.
/// - `log10(+-0)` is -inf, an exact infinite result of finite operands:
///   division by zero. `log10(+inf)` is +inf, exact, with no flag.
/// - A negative argument, `-inf` included, has no logarithm: invalid.
/// - `10^n` for `n` from 0 to 22 (all exactly representable: 10^22 = 2^22 *
///   5^22 and 5^22 < 2^53) has the integer logarithm `n`, exact: no flag, in
///   any mode; `log10(1)` is +0.
/// - Every other argument is a positive finite double that is not such a
///   power of ten, whose logarithm is irrational: log10(x) = p/q would make
///   x^q = 10^p, so x would be 10^(p/q) for a rational x, and a rational
///   power of 10 is rational only when it is an integer power of 10. The
///   negative powers 10^-k are not doubles (a double is a dyadic rational)
///   and the powers above 10^22 are not either (5^23 > 2^53). So the result
///   is never a double: inexact, in any mode.
/// - Never overflow or underflow: |log10(x)| is between 4.8e-17 and 323.4
///   for a positive finite double other than 1, so the result is a normal
///   double.
pub fn log10_status<R: Rounding>(x: f64) -> (f64, Status) {
    let result = log10_with::<R>(x);
    (result, flags(x))
}

/// Whether `x` is 10^n for some n from 0 to 22. Each of those is exactly a
/// double (10^22 = 2^22 * 5^22 and 5^22 < 2^53), and so is each product of one
/// by 10 up to 10^22, so repeated multiplication reaches them all exactly (the
/// port's table is not consulted).
fn is_power_of_ten(x: f64) -> bool {
    let mut power = 1.0;
    for _ in 0..=22 {
        if x == power {
            return true;
        }
        power *= 10.0;
    }
    false
}

/// The flags of `log10(x)`.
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
    if x == f64::INFINITY || is_power_of_ten(x) {
        // log10(+inf) = +inf and log10(10^n) = n are exact.
        return Status::NONE;
    }
    Status::INEXACT
}
