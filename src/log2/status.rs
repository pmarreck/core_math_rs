//! The exception flags of `log2`, computed from its own logic.
//!
//! The C raises them in the hardware status word as a side effect of the
//! arithmetic it runs; none of that can be read back from Rust (see
//! `crate::status`). Each flag is decided here from what the function knows,
//! and the oracle compares the result with the C's flags under `fesetround` of
//! each of the four modes, on every input of the rounding-mode comparison.

use super::log2_with;
use crate::rounding::Rounding;
use crate::status::Status;

/// `log2(x)` in the rounding mode `R` and the exception flags it raises: the
/// result is bit for bit that of [`log2_with`], and the flags are those that
/// CORE-MATH's `cr_log2` raises under `fesetround` of the mode (read there
/// with `fetestexcept`).
///
/// - A NaN argument gives a NaN: invalid for a signaling NaN (quiet bit
///   clear), silent for a quiet one.
/// - `log2(+-0)` is -inf, an exact infinite result of finite operands:
///   division by zero. `log2(+inf)` is +inf, exact, with no flag.
/// - A negative argument, `-inf` included, has no logarithm: invalid.
/// - A positive power of two (`1` included, subnormal ones too) has an
///   integer logarithm, exact: no flag, in any mode.
/// - Every other argument is a positive finite double that is not a power of
///   two, whose logarithm is irrational (log2(x) = p/q would make x^q = 2^p,
///   and x would be a power of two), so never a double: inexact, in any mode.
/// - Never overflow or underflow: |log2(x)| is between 2^-53 and 1074 for a
///   positive finite double other than a power of two, so the result is a
///   normal double.
pub fn log2_status<R: Rounding>(x: f64) -> (f64, Status) {
    let result = log2_with::<R>(x);
    (result, flags(x))
}

/// The flags of `log2(x)`.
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
    if is_power_of_two(bits) {
        return Status::NONE;
    }
    Status::INEXACT
}

/// Whether the positive finite or infinite double with these bits is a power
/// of two (+inf is returned as exact too: log2(+inf) = +inf), subnormals
/// included.
fn is_power_of_two(bits: u64) -> bool {
    if bits >= 0x7ff0_0000_0000_0000 {
        return bits == 0x7ff0_0000_0000_0000;
    }
    if bits >> 52 == 0 {
        // A subnormal: its fraction is a single bit.
        return bits.is_power_of_two();
    }
    bits << 12 == 0
}
