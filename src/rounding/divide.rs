//! A quotient rounded in the mode: the C's `a / b` under `fesetround`, for the
//! accurate paths that emulate the C's directed arithmetic operation by
//! operation (`round_sum`, `round_product` and `round_fma` are the others).
//!
//! The quotient is computed exactly in integers: the significands' quotient to
//! 64 or more bits with a sticky bit for the remainder, which
//! [`round_scaled`] rounds once in the mode, with the overflow and the
//! subnormal range of the hardware's operation. Slow (a 128-bit division),
//! which only the accurate paths, run on a few arguments in a thousand,
//! can afford; to nearest it is the plain division.

use super::scale::round_scaled;
use super::{Rounding, RoundingMode};

/// `a / b` rounded in the mode, for any doubles: a NaN, an infinity or a zero
/// operand gives what the division to nearest gives (the same in every mode),
/// and so does a finite nonzero quotient to nearest.
#[inline(always)]
pub(crate) fn round_div<R: Rounding>(a: f64, b: f64) -> f64 {
    let q = a / b;
    if R::MODE == RoundingMode::Nearest || !a.is_finite() || !b.is_finite() || a == 0.0 || b == 0.0
    {
        return q;
    }
    divide_exactly::<R>(a, b)
}

/// The significand and the exponent of its least bit of a finite nonzero
/// double: `|x| = m * 2^e`.
fn parts(x: f64) -> (u64, i64) {
    let bits = x.to_bits();
    let field = ((bits >> 52) & 0x7ff) as i64;
    let mantissa = bits & ((1 << 52) - 1);
    if field == 0 {
        (mantissa, -1074)
    } else {
        (mantissa | 1 << 52, field - 1075)
    }
}

/// `a / b` for finite nonzero operands, rounded once in the mode.
///
/// `|a| = ma 2^ea` and `|b| = mb 2^eb`. With `ma` shifted left by `s` to 64
/// bits, `ma 2^s 2^63 = quotient * mb + remainder` has a quotient of at least
/// 73 bits, so a sticky bit below it (one when the remainder is not zero)
/// stays far beyond the 53 bits, and the 54 or more bits the subnormal range
/// leaves, that the rounding keeps. The value is then `m * 2^(ea - s - 63 - eb
/// - 1)` for `m = 2 quotient + sticky`.
#[cold]
#[inline(never)]
fn divide_exactly<R: Rounding>(a: f64, b: f64) -> f64 {
    let (ma, ea) = parts(a);
    let (mb, eb) = parts(b);
    let shift = i64::from(ma.leading_zeros());
    let numerator = u128::from(ma << shift) << 63;
    let (quotient, remainder) = (numerator / u128::from(mb), numerator % u128::from(mb));
    let m = (quotient << 1) | u128::from(remainder != 0);
    let negative = a.is_sign_negative() != b.is_sign_negative();
    round_scaled::<R>(negative, m, ea - shift - 63 - 1 - eb).0
}

#[cfg(test)]
mod tests;
