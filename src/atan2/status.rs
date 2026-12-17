//! The exception flags of `atan2`, computed from its own logic.
//!
//! The C raises them in the hardware status word as a side effect of the
//! arithmetic it runs; none of that can be read back from Rust (see
//! `crate::status`). Each flag is decided here from the arguments and the
//! result, and the oracle compares the result and the flags with the C's under
//! `fesetround` of each of the four modes, on every input of the rounding-mode
//! comparison.

use super::modes::atan2_result;
use crate::RoundingUnproven;
use crate::rounding::{Rounding, RoundingMode};
use crate::status::Status;

/// The bits of +infinity, and of the sign bit's complement.
const INFINITY: u64 = 0x7ff0_0000_0000_0000;
const MAGNITUDE: u64 = !(1 << 63);
/// The quiet bit of a NaN.
const QUIET: u64 = 1 << 51;
/// The least normal double, 2^-1022, as bits.
const LEAST_NORMAL: u64 = 0x0010_0000_0000_0000;

/// `atan2(y, x)` in the rounding mode `R` and the exception flags it raises:
/// the result is bit for bit that of [`atan2_with`](crate::atan2_with), and
/// the flags are IEEE 754's, with underflow after rounding as the type
/// [`Status`] documents (those that CORE-MATH's `cr_atan2` raises under
/// `fesetround` of the mode, read with `fetestexcept`); or the error
/// [`RoundingUnproven`] where the C cannot establish the rounding.
///
/// - A NaN argument gives a NaN: invalid if either is a signaling NaN (quiet
///   bit clear), silent otherwise.
/// - The zero results are exact and raise nothing: `atan2(+-0, x)` for `x`
///   positive (an infinity included) or `+0`, and `atan2(y, +inf)` for a
///   finite `y`; `atan2(+-0, +0)` is `+-0`.
/// - Every other result is a multiple of pi (`+-pi` for a zero `y` with a
///   negative `x` or `-0`, or `x = -inf`; `+-pi/2` for a zero `x` or an
///   infinite `y`; `+-pi/4` and `+-3 pi/4` for two infinities), or the angle
///   of a pair of nonzero finite numbers: a transcendental number (the
///   Lindemann-Weierstrass theorem, for an `x`, `y` that are rationals), so
///   never a double, in any mode. Every such call raises inexact. Nothing is
///   invalid or divides by zero, and nothing overflows (the angle is at most
///   pi in magnitude).
/// - Underflow, with inexact, where the result rounded to 53 bits with an
///   unbounded exponent range is below 2^-1022 in magnitude: `atan2(y, x)` is
///   `y / x` minus a term of the order of its cube for a positive `x` and a
///   `y` far smaller than it, so a tiny result needs a tiny quotient, and
///   there the angle is just under the quotient. A result below 2^-1022 (a
///   subnormal or a zero) is tiny. A result of exactly 2^-1022 is tiny when the
///   mode has rounded it up from a value that the unbounded range would round
///   to the double below, which is decided by comparing the quotient with the
///   mode's threshold exactly (`below_threshold`).
pub fn atan2_status<R: Rounding>(y: f64, x: f64) -> Result<(f64, Status), RoundingUnproven> {
    match atan2_result::<R>(y, x) {
        Ok(result) => Ok((result, flags::<R>(y, x, result))),
        Err(approximation) => Err(RoundingUnproven::new(approximation)),
    }
}

/// The flags of `atan2(y0, x0)`, whose result in the mode `R` is `result`.
fn flags<R: Rounding>(y0: f64, x0: f64, result: f64) -> Status {
    let (iy, ix) = (y0.to_bits(), x0.to_bits());
    let (aiy, aix) = (iy & MAGNITUDE, ix & MAGNITUDE);
    if aiy > INFINITY || aix > INFINITY {
        // A NaN: a signaling one is invalid.
        let signaling = (aiy > INFINITY && iy & QUIET == 0) || (aix > INFINITY && ix & QUIET == 0);
        return if signaling {
            Status::INVALID
        } else {
            Status::NONE
        };
    }
    if aiy == 0 {
        // atan2(+-0, x): +-0 for x positive or +0, +-pi for x negative or -0.
        return zero_or_pi(ix); // y is a zero
    }
    if aix == INFINITY && aiy != INFINITY {
        // atan2(y, +inf) is +-0, atan2(y, -inf) is +-pi, for a finite y.
        return zero_or_pi(ix); // x is an infinity
    }
    if aiy == INFINITY || aix == INFINITY || aix == 0 {
        // +-pi/2 (an infinite y, or a zero x), +-pi/4 and +-3 pi/4.
        return Status::INEXACT;
    }
    // Two nonzero finite numbers.
    let magnitude = result.to_bits() & MAGNITUDE;
    let tiny = magnitude < LEAST_NORMAL
        || (magnitude == LEAST_NORMAL && rounded_up_to_least_normal::<R>(y0, x0, result));
    if tiny {
        Status::UNDERFLOW | Status::INEXACT
    } else {
        Status::INEXACT
    }
}

/// The flags of a result that is `+-0` (exact) for the bits `ix` of a positive
/// `x` and `+-pi` (inexact) for a negative one.
fn zero_or_pi(ix: u64) -> Status {
    if ix >> 63 == 0 {
        Status::NONE
    } else {
        Status::INEXACT
    }
}

/// Whether the result 2^-1022 (in magnitude) of the mode `R` is a value that
/// the unbounded exponent range would not have rounded to 2^-1022: the exact
/// angle is below 2^-1022 in magnitude and the mode, with the finer grid under
/// 2^-1022 (spacing 2^-1075 there), gives a double below it.
///
/// The angle is `|y / x|` less a relative 2^-2000 or so, never a double, and
/// `|y / x|` is at least 2^-110 (relative) from either threshold below unless
/// it equals one, in which case the angle is just under it. The thresholds are
/// 2^-1022 - 2^-1076 to nearest (the midpoint of the grid under 2^-1022: below
/// it the unbounded rounding is below 2^-1022, and the angle is never on it)
/// and 2^-1022 - 2^-1075 when the mode rounds away from zero (the unbounded
/// rounding is below 2^-1022 for an angle at or under that double, and an
/// angle just under a quotient that equals it is under it). Toward zero the
/// result 2^-1022 means the angle is at least 2^-1022.
fn rounded_up_to_least_normal<R: Rounding>(y0: f64, x0: f64, result: f64) -> bool {
    let negative = result < 0.0;
    match R::MODE {
        RoundingMode::Nearest => ratio_below(y0, x0, 54, false),
        RoundingMode::Upward if !negative => ratio_below(y0, x0, 53, true),
        RoundingMode::Downward if negative => ratio_below(y0, x0, 53, true),
        _ => false,
    }
}

/// A finite nonzero double as `(m, e)` with `|x| = m 2^e` and `m` in
/// [2^52, 2^53), a subnormal one normalized.
fn normalized(x: f64) -> (u64, i32) {
    let bits = x.to_bits() & MAGNITUDE;
    let (mut m, mut e) = match (bits >> 52) as i32 {
        0 => (bits, -1074),
        field => ((bits & ((1 << 52) - 1)) | 1 << 52, field - 1075),
    };
    let shift = m.leading_zeros() - 11;
    m <<= shift;
    e -= shift as i32;
    (m, e)
}

/// Whether `|y / x|` is below (or equal to, with `or_equal`) the double-width
/// number 2^-1022 (1 - 2^-`k`), for finite nonzero `y` and `x`, exactly.
///
/// With `|y| = my 2^ey` and `|x| = mx 2^ex` (`my`, `mx` in [2^52, 2^53)) the
/// comparison is `my 2^s` against `mx (2^k - 1)` for `s = ey - ex + 1022 + k`.
/// The left side is at least 2^(52 + s) and below 2^(53 + s), the right side
/// at least 2^(52 + k - 1) and below 2^(53 + k), so the integers are compared
/// only for `s` within 5 of `k`.
fn ratio_below(y: f64, x: f64, k: i32, or_equal: bool) -> bool {
    let ((my, ey), (mx, ex)) = (normalized(y), normalized(x));
    let s = ey - ex + 1022 + k;
    if s < k - 5 {
        return true;
    }
    if s > k + 5 {
        return false;
    }
    let left = u128::from(my) << s;
    let right = u128::from(mx) * ((1u128 << k) - 1);
    if or_equal {
        left <= right
    } else {
        left < right
    }
}

#[cfg(test)]
mod tests;
