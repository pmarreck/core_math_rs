// Correctly-rounded cosine for binary16 value.
//
// Copyright (c) 2025-2026 Maxence Ponsardin and Paul Zimmermann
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
// ExNative translated this file into Rust from src/binary16/cos/cosf16.c of CORE-MATH at the revision pinned in flake.nix.
// Source map: cosf16_in translates cr_cosf16. The four tables come from
// the C file. S2 already contains the minus sign in the cosine addition
// formula. The product, fused multiply-add and conversion each round in
// the selected mode. See status.rs for the flags and crate::nan for NaNs.

//! Correctly rounded cosine function for binary16 values.

mod status;
mod tables;
mod tables_c1;
mod tables_c2;
mod tables_s2;

pub use status::cosf16_status;

use crate::nan::{DEFAULT_NAN16, quieted16};
use crate::rounding::{
    Downward, Nearest, Rounding, RoundingMode, TowardZero, Upward, fma32, mul32, to_f16,
};
use tables::S1;
use tables_c1::C1;
use tables_c2::C2;
use tables_s2::S2;

/// Return the cosine of `x` radians, rounded to nearest with ties to even.
/// Equivalent to [`cosf16_with`] with [`Nearest`](crate::Nearest).
pub fn cosf16(x: f16) -> f16 {
    cosf16_in::<Nearest>(x)
}

/// Return the cosine of `x` radians, correctly rounded to binary16 in mode `R`.
/// [`Upward`] rounds toward positive infinity, [`Downward`] toward negative
/// infinity and [`TowardZero`] toward zero. The sign of the cosine determines
/// which direction leads toward zero. For example, cos(10) is negative,
/// so rounding it toward zero gives the same result as rounding upward.
///
/// Both signed zeros give 1. Either infinity gives the default
/// NaN. A NaN input keeps its sign and payload with the quiet bit set.
pub fn cosf16_with<R: Rounding>(x: f16) -> f16 {
    // One function for each mode, each a copy of the body with the mode folded
    // in, so that `cosf16` keeps the code of the C's round-to-nearest function.
    match R::MODE {
        RoundingMode::Nearest => cosf16(x),
        RoundingMode::Upward => cosf16_upward(x),
        RoundingMode::Downward => cosf16_downward(x),
        RoundingMode::TowardZero => cosf16_toward_zero(x),
    }
}

#[inline(never)]
fn cosf16_upward(x: f16) -> f16 {
    cosf16_in::<Upward>(x)
}

#[inline(never)]
fn cosf16_downward(x: f16) -> f16 {
    cosf16_in::<Downward>(x)
}

#[inline(never)]
fn cosf16_toward_zero(x: f16) -> f16 {
    cosf16_in::<TowardZero>(x)
}

/// The body of `cr_cosf16` with the rounding mode `R`.
///
/// x = x1 + x2, x1 the high bits of its encoding (the sign, the exponent and
/// the top five bits of the fraction) and x2 the remainder. The C computes
/// cos(x1) cos(x2) - sin(x1) sin(x2) using a negated sine in S2.
#[inline(always)]
fn cosf16_in<R: Rounding>(x: f16) -> f16 {
    let u = x.to_bits();
    let m = u & 0x7fff;
    if m >= 0x7c00 {
        // A NaN argument: itself, quieted. An infinity is invalid (the C's
        // table gives a NaN for both).
        return f16::from_bits(if m > 0x7c00 {
            quieted16(u)
        } else {
            DEFAULT_NAN16
        });
    }
    if m == 0 {
        return f16::from_bits(0x3c00);
    }
    let i1 = usize::from(u >> 5);
    let i2 = usize::from(((u >> 10) << 5) | (u & 0x1f));
    finish::<R>(
        f32::from_bits(C1[i1]),
        f32::from_bits(C2[i2]),
        f32::from_bits(S1[i1]),
        f32::from_bits(S2[i2]),
    )
}

/// The C's last three operations: the float product `s1 * s2`, the fused
/// multiply-add `c1 * c2 + that`, and the conversion to `_Float16`, each rounded
/// in the mode.
#[inline(always)]
fn finish<R: Rounding>(c1: f32, c2: f32, s1: f32, s2: f32) -> f16 {
    to_f16::<R>(fma32::<R>(c1, c2, mul32::<R>(s1, s2)))
}

#[cfg(test)]
mod tests {
    use super::finish;
    use crate::rounding::{Downward, Nearest, TowardZero, Upward};

    fn results(c1: u32, c2: u32, s1: u32, s2: u32) -> [u16; 4] {
        let (c1, c2, s1, s2) = (
            f32::from_bits(c1),
            f32::from_bits(c2),
            f32::from_bits(s1),
            f32::from_bits(s2),
        );
        [
            finish::<Nearest>(c1, c2, s1, s2).to_bits(),
            finish::<Upward>(c1, c2, s1, s2).to_bits(),
            finish::<Downward>(c1, c2, s1, s2).to_bits(),
            finish::<TowardZero>(c1, c2, s1, s2).to_bits(),
        ]
    }

    /// The product, the sum and the conversion are each rounded in the mode, and
    /// the multiply-add is fused (one rounding), so operands the tables of the C
    /// do not hold show what the arithmetic does: the results of rounding the
    /// exact value as the C's operations round it.
    #[test]
    fn the_product_the_fused_sum_and_the_conversion_are_each_rounded_in_the_mode() {
        // c1 = 0: the product s1 * s2 alone, rounded in the mode and converted
        // (the two products of the expf16 test: 1 - 2^-26 and 1 + 3 * 2^-26).
        assert_eq!(
            results(0, 0x3f80_0000, 0x3f80_0400, 0x3f7f_f800),
            [0x3c00, 0x3c00, 0x3bff, 0x3bff]
        );
        assert_eq!(
            results(0, 0x3f80_0000, 0x3f80_0400, 0x3f7f_f801),
            [0x3c00, 0x3c01, 0x3c00, 0x3c00]
        );
        // The fused addition of 2^-25 to 1 rounds up only in Upward.
        assert_eq!(
            results(0x3f80_0000, 0x3f80_0000, 0x3f80_0000, 0x3300_0000),
            [0x3c00, 0x3c01, 0x3c00, 0x3c00]
        );
        // (1 + 2^-12) (1 + 2^-12) - (1 + 2^-11) = 2^-24 exactly with the fused multiply-add
        // (the least subnormal, 0x0001), and 0 with a rounded product.
        assert_eq!(
            results(0x3f80_0800, 0x3f80_0800, 0x3f80_0000, 0xbf80_1000),
            [0x0001; 4]
        );
    }
}
