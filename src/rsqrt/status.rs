//! The exception flags of `rsqrt`, computed from its own logic.
//!
//! The C raises them in the hardware status word as a side effect of the
//! arithmetic it runs; none of that can be read back from Rust (see
//! `crate::status`). Each flag is decided here from what the function knows,
//! and the oracle compares the result with the C's flags under `fesetround` of
//! each of the four modes, on every input of the rounding-mode comparison.

use super::rsqrt_with;
use crate::rounding::Rounding;
use crate::status::Status;

/// `rsqrt(x)` in the rounding mode `R` and the exception flags it raises: the
/// result is bit for bit that of [`rsqrt_with`], and the flags are those that
/// CORE-MATH's `cr_rsqrt` raises under `fesetround` of the mode (read there
/// with `fetestexcept`).
///
/// - A NaN argument gives a NaN: invalid for a signaling NaN (quiet bit
///   clear), silent for a quiet one.
/// - `rsqrt(+-0)` is +-inf, an exact infinite result of finite operands:
///   division by zero. `rsqrt(+inf)` is +0, exact, with no flag.
/// - A negative argument, `-inf` included, has no real reciprocal square
///   root: invalid.
/// - A positive finite argument has an exact result exactly when it is a
///   power of 4 (2^(2k), the subnormal ones included): 1/sqrt(x) is then
///   2^-k. Any other has an irrational one (or, for 2^odd, a result with
///   sqrt(2) in it), so it is inexact, in any mode.
/// - Never overflow or underflow: the result is between 2^-512 and 2^537.
pub fn rsqrt_status<R: Rounding>(x: f64) -> (f64, Status) {
    let result = rsqrt_with::<R>(x);
    (result, flags(x))
}

/// The flags of `rsqrt(x)`.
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
    if bits == 0x7ff0_0000_0000_0000 || is_power_of_four(bits) {
        return Status::NONE;
    }
    Status::INEXACT
}

/// Whether the positive finite nonzero double with these bits is 2^(2k).
fn is_power_of_four(bits: u64) -> bool {
    let field = (bits >> 52) as i32;
    let mantissa = bits & ((1 << 52) - 1);
    if field == 0 {
        // A subnormal: mantissa * 2^-1074, a power of two when one bit is set.
        mantissa.is_power_of_two() && (mantissa.trailing_zeros() as i32 - 1074) % 2 == 0
    } else {
        mantissa == 0 && (field - 1023) % 2 == 0
    }
}
