// Correctly rounded log2(1+x) for binary64 values.
//
// Copyright (c) 2022-2025 INRIA and CERN.
// Authors: Paul Zimmermann and Tom Hubrecht.
//
// This file is part of the CORE-MATH project
// (https://core-math.gitlabpages.inria.fr/).
//
// Permission is hereby granted, free of charge, to any person obtaining a copy
// of this software and associated documentation files (the "Software"), to deal
// in the Software without restriction, including without limitation the rights
// to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
// copies of the Software, and to permit persons to whom the Software is
// furnished to do so, subject to the following conditions:
//
// The above copyright notice and this permission notice shall be included in all
// copies or substantial portions of the Software.
//
// THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
// IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
// FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
// AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
// LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
// OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
// SOFTWARE.
//
// ExNative translated this file into Rust from src/binary64/log2p1/log2p1.c of CORE-MATH at the pinned revision 2a0cf1c8ae22c36ac3e6877ecad88447d8b18b1d.
// Source map: `tiny` is `cr_log2p1_accurate_tiny` (lines 1192-1219), in the mode `R`.

//! The accurate path of `log2p1` for tiny arguments, where `log2p1(x)` is
//! `x * (INVLOG2H + INVLOG2L)` (the logarithm's reciprocal as a double-double),
//! in each rounding mode.
//!
//! The C scales `x` by 2^106, forms the product as a double-double `h + l`,
//! rounds it to `res` and corrects `res` by the fused `l * 2^-106 + res`, every
//! operation in the hardware's mode. `tiny` runs those operations one by one in
//! the mode `R` with the helpers of `src/rounding.rs` (`round_sum`,
//! `round_product`, `round_fma`), each exact for every input: that includes the
//! operations whose products fall below 2^-969 (the subnormal results). It is
//! the C's sequence, not a closed form.
//!
//! The exact position of the product in units of 2^-1074 (`position`) is used
//! by the status function (underflow follows the tininess of the exact result
//! after rounding to 53 bits). In tests it also serves as an independent
//! reference for the results: the mode's rounding of that exact position
//! (`shortcut`), which the tests hold equal to `tiny` in every mode.

use super::accurate::s_mul_in;
#[cfg(test)]
use super::s_mul;
use super::{INVLOG2H, INVLOG2L};
use crate::b;
use crate::rounding::{Rounding, RoundingMode, round_fma, round_product, round_sum};

const SIGN: u64 = 1 << 63;

/// The exceptional value |x| = 0x0.2c316a14459d8p-1022, whose result the C
/// special-cases, and the double just below the exact result (0x1.fe0e7458ac1f8p-1025).
const EXCEPTION: u64 = 0x0002c316a14459d8;
const EXCEPTION_RESULT: u64 = 0x0003fc1ce8b1583f;

/// `INVLOG2H + INVLOG2L` is `C_INT * 2^-K`, exactly: the double-double constant as
/// an integer (`INVLOG2H` is a multiple of 2^-H_SHIFT, `INVLOG2L` of 2^-K).
pub(super) const C_INT: u128 = (0x171547652b82fe << 56) + 0x1777d0ffda0d24;
pub(super) const K: u32 = 108;

/// The bits of the magnitudes below which the result is in the closed
/// form: the arguments whose exponent field is below 1 (`CLOSED_BELOW >> 52`).
pub(super) const CLOSED_BELOW: u64 = 1 << 52;

#[cfg(test)]
/// Whether the mode rounds the magnitude of a result that is not exactly a
/// double away from zero when the result is not exact: upward for a positive
/// result, downward for a negative one.
#[inline(always)]
fn away<R: Rounding>(negative: bool) -> bool {
    match R::MODE {
        RoundingMode::Nearest | RoundingMode::TowardZero => false,
        RoundingMode::Upward => !negative,
        RoundingMode::Downward => negative,
    }
}

/// `m * (INVLOG2H + INVLOG2L)` in units of 2^-1074 for the magnitude `mag` (the
/// bits of a double below `CLOSED_BELOW`): its
/// integer part `n` and the fraction `frac`, in units of 2^-K.
fn position(mag: u64) -> (u64, u128) {
    let field = mag >> 52;
    let fraction = mag & ((1 << 52) - 1);
    // The argument in units of 2^-1074: below 2^54.
    let m = if field == 0 {
        fraction
    } else {
        (fraction | 1 << 52) << (field - 1)
    } as u128;
    let (high, low) = (C_INT >> 64, C_INT & u64::MAX as u128);
    let p_low = m * low; // below 2^118
    let p_high = m * high; // below 2^102
    // The product is p_high * 2^64 + p_low, below 2^166 (a u128 cannot hold it).
    let t = p_high + (p_low >> 64);
    let n = t >> (K - 64);
    let frac = ((t & ((1u128 << (K - 64)) - 1)) << 64) | (p_low & u64::MAX as u128);
    (n as u64, frac)
}

#[cfg(test)]
/// The least double of the magnitude of the mode's result, as an integer
/// count of 2^-1074, for the position `(n, frac)`.
#[inline(always)]
fn rounded<R: Rounding>(n: u64, frac: u128, negative: bool) -> u64 {
    let half = 1u128 << (K - 1);
    let up = if R::MODE == RoundingMode::Nearest {
        frac > half || (frac == half && n & 1 == 1)
    } else {
        away::<R>(negative) && frac != 0
    };
    n + up as u64
}

/// `cr_log2p1_accurate_tiny`: the result for a nonzero `x` with |x| < 2^-105, in
/// the mode `R`: the C's operations, one by one.
pub(super) fn tiny<R: Rounding>(x: f64) -> f64 {
    // exceptional values: the C returns fma(+-2^-600, 2^-600, +-0x1.fe0e7458ac1f8p-1025)
    if x.abs() == f64::from_bits(EXCEPTION) {
        let c = f64::from_bits(EXCEPTION_RESULT);
        return if x > 0.0 {
            round_fma::<R>(b(0x1a70000000000000), b(0x1a70000000000000), c)
        } else {
            round_fma::<R>(-b(0x1a70000000000000), b(0x1a70000000000000), -c)
        };
    }

    // first scale x to avoid truncation of l in the underflow region
    let sx = x * b(0x4690000000000000); // 0x1p106, exact
    let (h, l) = s_mul_in::<R>(sx, INVLOG2H, INVLOG2L);
    let res = round_product::<R>(round_sum::<R>(h, l), b(0x3950000000000000)); // (h + l) * 0x1p-106
    // the correction to apply to res is l * 2^-106
    let l = round_sum::<R>(round_fma::<R>(-res, b(0x4690000000000000), h), l);
    round_fma::<R>(l, b(0x3950000000000000), res)
}

/// Whether the result of `log2p1` for `x`, which is the least normal double 2^-1022
/// in magnitude, is tiny: the exact result, rounded to 53 bits with an
/// unbounded exponent in the mode, is below 2^-1022 (IEEE 754's tininess
/// after rounding). The caller knows the result is 2^-1022 and `x` has a
/// magnitude below `CLOSED_BELOW`.
pub(super) fn tiny_after_rounding<R: Rounding>(x: f64) -> bool {
    let bits = x.to_bits();
    let (n, frac) = position(bits & !SIGN);
    if n >= 1 << 52 {
        // The exact result is at least 2^-1022.
        return false;
    }
    // The exact result is `n + frac / 2^K` units below 2^-1022 + 1 unit, and
    // the result was rounded up to 2^-1022 (n is the largest subnormal): the
    // doubles of 53 bits just below 2^-1022 are half a unit apart.
    let half = 1u128 << (K - 1);
    match R::MODE {
        // 2^-1022 is the nearest double of 53 bits from a quarter unit below.
        RoundingMode::Nearest => frac < half + (half >> 1),
        // Rounded up, 2^-1022 is the result for anything above the half unit.
        _ => frac <= half,
    }
}

/// The closed form this module used before it emulated the C: the mode's
/// rounding of the exact position of the product (a result in the subnormal
/// binades, and the least normal one, from integers; a normal one as the
/// mode's sum of the scaled double-double). Tests only, as a reference for
/// `tiny`.
#[cfg(test)]
pub(super) fn shortcut<R: Rounding>(x: f64) -> f64 {
    let bits = x.to_bits();
    let negative = bits & SIGN != 0;
    let mag = bits & !SIGN;
    let sign = bits & SIGN;
    if mag == EXCEPTION {
        return f64::from_bits(sign | (EXCEPTION_RESULT + away::<R>(negative) as u64));
    }
    if mag < CLOSED_BELOW {
        let (n, frac) = position(mag);
        return f64::from_bits(sign | rounded::<R>(n, frac, negative));
    }
    let sx = x * b(0x4690000000000000); // 0x1p106
    let (h, l) = s_mul(sx, INVLOG2H, INVLOG2L);
    round_sum::<R>(h, l) * b(0x3950000000000000) // 0x1p-106
}
