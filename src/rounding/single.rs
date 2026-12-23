//! Binary32 results of the C's binary32 functions, which compute in double
//! (or in float) under the caller's rounding mode.
//!
//! CORE-MATH's binary32 functions do their arithmetic in `double` and return
//! it as a `float`: the conversion happens in the rounding mode the caller set
//! with `fesetround`, like every operation before it. Rust cannot read that
//! mode, so the mode is a type (`R`) and this module has the operations the
//! C's binary32 functions perform under it:
//!
//! - [`to_f32`]: a double converted to a float in the mode, exactly, with the
//!   overflow, the subnormal range and the ties of the mode;
//! - [`mul32`], [`add32`] and [`fma32`]: the float operations of the C (a
//!   `float` product, sum or `fmaf`) in the mode.
//!
//! Where a function's double arithmetic runs in round-to-nearest in the port
//! and only the last conversion is in the mode, the port's result equals the
//! C's wherever the two roundings of the double operations do not move the
//! exact result across a float, and the exhaustive campaign
//! (`docs/plan_context/binary32.md`) checks that on every input.

use super::{Rounding, RoundingMode, round_sum, step32, sum_to_odd};
use crate::fma::fmaf;

// The two functions below are the reference of the tests: `to_f32` steps with `step32`, which
// tests/proofs/step_f32.smt2 states equal to `if up { next_up32(s) } else if down { next_down32(s) }
// else { s }`.
/// The float after `s` toward positive infinity, for a float that is not a
/// NaN or +infinity. Adding one to the bits of a positive float gives the next
/// one up (the largest finite float goes to infinity); a negative float goes
/// toward zero by subtracting one, the least negative subnormal to -0, and
/// either zero to the least subnormal.
#[cfg(test)]
#[inline(always)]
fn next_up32(s: f32) -> f32 {
    if s == 0.0 {
        f32::from_bits(1)
    } else if s > 0.0 {
        f32::from_bits(s.to_bits() + 1)
    } else {
        f32::from_bits(s.to_bits() - 1)
    }
}

/// The float after `s` toward negative infinity, for a float that is not a NaN
/// or -infinity.
#[cfg(test)]
#[inline(always)]
fn next_down32(s: f32) -> f32 {
    -next_up32(-s)
}

/// The double `d` converted to a float in the mode `R`: what the C gets from
/// `(float) d` under `fesetround` of that mode.
///
/// The conversion to nearest (ties to even) is exactly rounded, with
/// overflow to an infinity and the subnormal range, and every float is a
/// double, so the nearest float `n` is on one side of `d` or equal to it, and
/// the neighbor of `n` on the other side is the only other candidate: rounding
/// up is `n` when `n >= d` and the next float up otherwise, rounding down is
/// symmetric, and rounding toward zero is rounding down for a positive `d` and
/// up for a negative one. An `n` that is infinite for a finite `d` is the
/// overflow: the neighbor toward zero is the largest finite float, which
/// is what the directed modes that do not go to that infinity return. A `d`
/// below half the least subnormal rounds to a zero, and the modes that move
/// away from zero move it to the least subnormal. A NaN stays a NaN (its
/// bits are the caller's business, see `crate::nan`).
#[inline(always)]
pub(crate) fn to_f32<R: Rounding>(d: f64) -> f32 {
    let n = d as f32;
    if R::MODE == RoundingMode::Nearest {
        return n;
    }
    let m = f64::from(n);
    // An exact conversion, which includes the infinities and the zeros (a NaN
    // fails every comparison below and stays `n`).
    if m == d {
        return n;
    }
    let up = match R::MODE {
        RoundingMode::Nearest | RoundingMode::Downward => false,
        RoundingMode::Upward => m < d,
        RoundingMode::TowardZero => d < 0.0 && m < d,
    };
    let down = match R::MODE {
        RoundingMode::Nearest | RoundingMode::Upward => false,
        RoundingMode::Downward => m > d,
        RoundingMode::TowardZero => d > 0.0 && m > d,
    };
    step32(n, up, down)
}

/// `a * b` for floats, rounded in the mode: the C's float product under
/// `fesetround`. The product of two floats is exact in a double (48
/// significant bits, and a range far inside the double's), so one conversion
/// rounds it once.
#[inline(always)]
pub(crate) fn mul32<R: Rounding>(a: f32, b: f32) -> f32 {
    if R::MODE == RoundingMode::Nearest {
        a * b
    } else {
        to_f32::<R>(f64::from(a) * f64::from(b))
    }
}

/// `a + b` for floats, rounded in the mode: the C's float sum under
/// `fesetround`.
///
/// The sum is rounded in the mode to a double and then to a float. In a
/// directed mode that is the same as rounding the exact sum once: the double
/// `D` that rounds the exact sum `v` upward is the least double not below it,
/// every float is a double, so the least float not below `D` is the least
/// float not below `v`; downward and toward zero are the mirror image. (To
/// nearest the plain float sum is used.)
#[inline(always)]
pub(crate) fn add32<R: Rounding>(a: f32, b: f32) -> f32 {
    if R::MODE == RoundingMode::Nearest {
        a + b
    } else {
        to_f32::<R>(round_sum::<R>(f64::from(a), f64::from(b)))
    }
}

/// `a * b + c` for floats with a single rounding in the mode: the C's `fmaf`
/// under `fesetround`, without a fused multiply-add instruction.
///
/// To nearest this is the fused multiply-add of the crate (`crate::fma::fmaf`).
/// In the other modes the product is exact in a double. The sum of the product and `c` is rounded
/// to odd in a double (keeping a sticky bit below its last place), and that
/// rounds in the mode to a float. Rounding to odd at 53 bits and then to a
/// float, which has at most 24 bits and so at least two fewer than the double,
/// gives the same result as rounding the exact value once, ties of
/// round-to-nearest included (Boldo and Melquiond, as for `round_fma`).
///
/// Two kinds of operands take another path. An infinite or NaN operand (the
/// product of floats is finite unless a factor is, an infinity times zero
/// being a NaN) gives an infinity or a NaN, the same in every mode, which is
/// the fused multiply-add to nearest. An exact zero (zero operands, or an
/// exact cancellation) has the sign of the mode: +0, or -0 downward, and x + x
/// keeps the sign of x, which [`round_sum`] gives. A sum that is not zero is a
/// multiple of 2^-298 (a float's last place is at least 2^-149), far above
/// the least double, so its rounding to odd is not zero either.
#[inline(always)]
pub(crate) fn fma32<R: Rounding>(a: f32, b: f32, c: f32) -> f32 {
    let (product, addend) = (f64::from(a) * f64::from(b), f64::from(c));
    if R::MODE == RoundingMode::Nearest || !(product.is_finite() && addend.is_finite()) {
        return fmaf(a, b, c);
    }
    let sum = sum_to_odd(product, addend);
    if sum == 0.0 {
        return round_sum::<R>(product, addend) as f32;
    }
    to_f32::<R>(sum)
}

#[cfg(test)]
mod tests;
