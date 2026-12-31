//! Binary16 results of the C's binary16 functions, which compute in `float`
//! (or, for a function that needs it, in `double`) under the caller's rounding
//! mode and return a `_Float16`.
//!
//! CORE-MATH's binary16 functions do their arithmetic in `float` (a product, a
//! sum or `fmaf` of tabulated values) and return the result as a `_Float16`:
//! the conversion happens in the rounding mode the caller set with
//! `fesetround`, like the float operation before it. GCC converts with the
//! hardware instruction (`vcvtps2ph` with the rounding bits of MXCSR) where the
//! target has F16C, and with libgcc's `__truncsfhf2` otherwise; both honor the
//! mode and raise the flags, and the two builds agree on every input in every
//! mode (docs/plan_context/binary16.md). Rust cannot read the mode, so the mode
//! is a type (`R`) and this module has the conversions the C's binary16
//! functions perform under it:
//!
//! - [`to_f16`]: a float converted to a binary16 in the mode, exactly, with the
//!   overflow, the subnormal range and the ties of the mode;
//! - [`to_f16_from_f64`]: the same for a double, rounded once (not through a
//!   float, which would round twice).
//!
//! The float operations that precede the conversion are [`super::mul32`],
//! [`super::add32`] and [`super::fma32`]; the two roundings (the float one and
//! the binary16 one) are the C's.
//!
//! No arithmetic is done on a binary16 value here or in the functions that use
//! it: LLVM may promote an `f16` operation to float and round each step, and
//! the bits are what matters. A value is made with `from_bits`, read with
//! `to_bits`, converted from a float or a double, and compared after a widening
//! (exact) conversion to a double.

use super::{Rounding, RoundingMode};

/// The bits of the binary16 after `s` toward positive infinity, for `s` not
/// a NaN or +infinity. Adding one to the bits of a positive value gives the
/// next one up (the largest finite value goes to infinity); a negative value
/// goes toward zero by subtracting one, the least negative subnormal to -0, and
/// either zero to the least subnormal.
#[inline(always)]
fn next_up16(s: u16) -> u16 {
    if s & 0x7fff == 0 {
        1
    } else if s >> 15 == 0 {
        s + 1
    } else {
        s - 1
    }
}

/// The bits of the binary16 after `s` toward negative infinity, for `s` not a
/// NaN or -infinity.
#[inline(always)]
fn next_down16(s: u16) -> u16 {
    next_up16(s ^ 0x8000) ^ 0x8000
}

/// The binary16 that mode `R` rounds the exact value `d` to, given `n`, the
/// binary16 nearest to `d` (ties to even, as the conversion `as f16` rounds).
///
/// The conversion to nearest is exactly rounded, with overflow to an infinity
/// and the subnormal range, and every binary16 is a double, so the nearest
/// value `n` is on one side of `d` or equal to it, and the neighbor of `n` on
/// the other side is the only other candidate: rounding up is `n` when `n >=
/// d` and the next value up otherwise, rounding down is symmetric, and
/// rounding toward zero is rounding down for a positive `d` and up for a
/// negative one. An `n` that is infinite for a finite `d` is the overflow: the
/// neighbor toward zero is the largest finite value, which is what the directed
/// modes that do not go to that infinity return. A `d` below half the least
/// subnormal rounds to a zero, and the modes that move away from zero move it
/// to the least subnormal. A NaN stays a NaN (its bits are the caller's
/// business, see `crate::nan`).
#[inline(always)]
fn directed<R: Rounding>(n: f16, d: f64) -> f16 {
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
    if up {
        f16::from_bits(next_up16(n.to_bits()))
    } else if down {
        f16::from_bits(next_down16(n.to_bits()))
    } else {
        n
    }
}

/// The float `x` converted to a binary16 in the mode `R`: what the C gets from
/// `(_Float16) x` under `fesetround` of that mode.
///
/// To nearest this is the cast of the language, which rounds once, ties to
/// even; in a directed mode [`directed`] steps from it.
#[inline(always)]
#[allow(
    dead_code,
    reason = "the first function that converts to binary16 lands in the next layer"
)]
pub(crate) fn to_f16<R: Rounding>(x: f32) -> f16 {
    let n = x as f16;
    if R::MODE == RoundingMode::Nearest {
        return n;
    }
    directed::<R>(n, f64::from(x))
}

/// The double `d` converted to a binary16 in the mode `R`, rounded once: what
/// the C gets from `(_Float16) d` under `fesetround` of that mode.
#[inline(always)]
#[allow(
    dead_code,
    reason = "the pilot's three functions compute in float; the functions that compute in double need it"
)]
pub(crate) fn to_f16_from_f64<R: Rounding>(d: f64) -> f16 {
    let n = d as f16;
    if R::MODE == RoundingMode::Nearest {
        return n;
    }
    directed::<R>(n, d)
}

#[cfg(test)]
mod tests;
