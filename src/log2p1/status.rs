//! The exception flags of `log2p1`, computed from its own logic.
//!
//! The C raises them in the hardware status word as a side effect of the
//! arithmetic it runs; none of that can be read back from Rust (see
//! `crate::status`). Each flag is decided here from what the function knows,
//! and the oracle compares the result with the C's flags under `fesetround` of
//! each of the four modes, on every input of the rounding-mode comparison.

use super::log2p1_with;
use super::tables::T;
use super::tiny::{CLOSED_BELOW, tiny_after_rounding};
use crate::rounding::Rounding;
use crate::status::Status;

/// `log2p1(x)` in the rounding mode `R` and the exception flags it raises: the
/// result is bit for bit that of [`log2p1_with`], and the flags are those that
/// CORE-MATH's `cr_log2p1` raises under `fesetround` of the mode (read there
/// with `fetestexcept`).
///
/// - A NaN argument gives a NaN: invalid for a signaling NaN (quiet bit
///   clear), silent for a quiet one.
/// - `log2p1(+-0)` is `+-0` and `log2p1(+inf)` is +inf, exact: no flag.
/// - `log2p1(-1)` is -inf, an exact infinite result of a finite operand:
///   division by zero.
/// - An argument below -1, -inf included, has no real logarithm: invalid.
/// - The result is the integer `k` where `1 + x` is `2^k` (`x` is `2^k - 1`
///   for `k` from -53 to 53, `k` not 0): exact, no flag, in every mode.
/// - Every other argument has a transcendental result (Lindemann-Weierstrass),
///   which is never a double: inexact, in any mode.
/// - Underflow, with inexact, where the result is tiny: below 2^-1022 in
///   magnitude after rounding to 53 bits with an unbounded exponent. That is
///   every result that is a subnormal or zero, and a result of exactly 2^-1022
///   that the 53-bit rounding of the exact value (a little below it) puts below
///   2^-1022 (`tiny_after_rounding`); no other result is tiny.
/// - Never overflow: log2 of the largest double is 1024, and a result of
///   `log2p1` is at most 1024.
pub fn log2p1_status<R: Rounding>(x: f64) -> (f64, Status) {
    let result = log2p1_with::<R>(x);
    (result, flags::<R>(x, result))
}

/// Whether `log2(1 + x)` is an integer, for `x > -1`, `x` not zero.
fn is_exact(x: f64) -> bool {
    let e = ((x.to_bits() >> 52) & 0x7ff) as i32 - 0x3ff;
    // 2^n - 1 for 1 <= n <= 53
    if (0..=52).contains(&e) && x == T[e as usize] {
        return true;
    }
    // 2^k - 1 for -53 <= k <= -1: 1 + x is a power of two
    e == -1 && x < 0.0 && (1.0 + x).to_bits() << 12 == 0
}

/// The flags of `log2p1(x)`, whose result in the mode is `result`.
fn flags<R: Rounding>(x: f64, result: f64) -> Status {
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
    if magnitude == 0 || bits == 0x7ff0_0000_0000_0000 {
        // log2p1(+-0) = +-0 and log2p1(+inf) = +inf are exact.
        return Status::NONE;
    }
    if bits == 0xbff0_0000_0000_0000 {
        return Status::DIVIDE_BY_ZERO;
    }
    if bits >> 63 != 0 && magnitude >= 0x3ff0_0000_0000_0000 {
        // Below -1 (and -inf).
        return Status::INVALID;
    }
    if is_exact(x) {
        return Status::NONE;
    }
    let result_magnitude = result.to_bits() & (!0u64 >> 1);
    // A subnormal result, or the least normal one reached from below by
    // a rounding that the 53-bit grid does not make.
    if result_magnitude < 0x0010_0000_0000_0000
        || (result_magnitude == 0x0010_0000_0000_0000
            && magnitude < CLOSED_BELOW
            && tiny_after_rounding::<R>(x))
    {
        return Status::INEXACT | Status::UNDERFLOW;
    }
    Status::INEXACT
}
