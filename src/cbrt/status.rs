//! The exception flags of `cbrt`, computed from its own logic.
//!
//! The C raises them in the hardware status word as a side effect of the
//! arithmetic it runs; none of that can be read back from Rust (see
//! `crate::status`). Each flag is decided here from what the function knows,
//! and the oracle compares the result with the C's flags under `fesetround` of
//! each of the four modes, on every input of the rounding-mode comparison.

use super::cbrt_with;
use crate::rounding::Rounding;
use crate::status::Status;

/// `cbrt(x)` in the rounding mode `R` and the exception flags it raises: the
/// result is bit for bit that of [`cbrt_with`], and the flags are those that
/// CORE-MATH's `cr_cbrt` leaves under `fesetround` of the mode (read there
/// with `fetestexcept`).
///
/// - A NaN argument gives a NaN: invalid for a signaling NaN (quiet bit
///   clear), silent for a quiet one.
/// - `cbrt(+-0)` and `cbrt(+-inf)` are exact: no flag.
/// - The cube root of a finite nonzero double is exact exactly when the
///   argument is a perfect cube of a double (the cube of a number of at most
///   18 significant bits, scaled by a power of two, subnormal arguments
///   included): no flag, in any mode (the C restores the flags it raised
///   in that case). Every other cube root is irrational and so inexact, in
///   any mode.
/// - Never overflow or underflow: the cube root of a finite double is
///   between 2^-359 and 2^342 in magnitude.
pub fn cbrt_status<R: Rounding>(x: f64) -> (f64, Status) {
    let result = cbrt_with::<R>(x);
    (result, flags(x, result))
}

/// The flags of `cbrt(x)` given its rounded result.
fn flags(x: f64, result: f64) -> Status {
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
    if magnitude == 0 || magnitude == 0x7ff0_0000_0000_0000 || is_cube(x, result) {
        return Status::NONE;
    }
    Status::INEXACT
}

/// Whether the finite nonzero `x` is the cube of `root`, which is the cube
/// root of `x` correctly rounded in some mode (so `root` is `x`'s cube root
/// itself when `x` is a perfect cube).
///
/// `x` is a significand times a power of two, and so is `root`; each is
/// reduced to an odd significand. The cube of an odd significand of 18 bits
/// or fewer fits in 54 bits, and `x` is the cube of `root` exactly when the
/// odd significand of `x` is that cube and the exponent of `x` is three
/// times the exponent of the root. The second condition holds whenever the
/// first does: `root` is within an ulp of the true cube root of `x`, so its
/// cube is within a few ulps of `x`, and two numbers with the same odd
/// significand that are that close have the same exponent. So only the
/// significands are compared.
fn is_cube(x: f64, root: f64) -> bool {
    let odd_root = odd_significand(root);
    odd_root < 1 << 18 && odd_root.pow(3) == odd_significand(x)
}

/// The odd `m` with `|x| = m * 2^e`, for a finite nonzero `x`.
fn odd_significand(x: f64) -> u64 {
    let bits = x.to_bits();
    let fraction = bits & ((1 << 52) - 1);
    // A subnormal has no implicit leading bit.
    let significand = if bits >> 52 & 0x7ff == 0 {
        fraction
    } else {
        fraction | (1 << 52)
    };
    significand >> significand.trailing_zeros()
}
