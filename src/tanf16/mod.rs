// Correctly-rounded tangent for binary16 value.
//
// Copyright (c) 2025-2026 Paul Zimmermann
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
// ExNative translated this file into Rust from src/binary16/tan/tanf16.c of CORE-MATH at the revision pinned in flake.nix.
// Source map: tanf16_in translates cr_tanf16. The four generated tables
// have their C names. components evaluates both addition formulas and
// quotient rounds the float division before conversion to binary16.

//! Correctly rounded tangent for binary16 values.

mod status;
mod tables;
mod tables_c1;
mod tables_c2;
mod tables_s2;

pub use status::tanf16_status;

use crate::nan::{DEFAULT_NAN16, quieted16};
use crate::rounding::{
    Downward, Nearest, Rounding, RoundingMode, TowardZero, Upward, fma32, mul32, round_div, to_f16,
    to_f32,
};
use tables::S1;
use tables_c1::C1;
use tables_c2::C2;
use tables_s2::S2;

/// Return the tangent of `x` radians, rounded to nearest with ties to even.
/// Equivalent to [`tanf16_with`] with [`Nearest`](crate::Nearest).
pub fn tanf16(x: f16) -> f16 {
    tanf16_in::<Nearest>(x)
}

/// Return the tangent of `x` radians, correctly rounded to binary16 in mode `R`.
///
/// Both zeros retain their sign. Either infinity gives the default NaN.
/// A NaN keeps its sign and payload with the quiet bit set.
/// At 177.5 radians the tangent is below the most negative finite value.
/// [`Upward`] and [`TowardZero`] give −65504 there, and [`Downward`] and
/// [`Nearest`] give negative infinity.
pub fn tanf16_with<R: Rounding>(x: f16) -> f16 {
    // One function for each mode, each a copy of the body with the mode folded
    // in, so that `tanf16` keeps the code of the C's round-to-nearest function.
    match R::MODE {
        RoundingMode::Nearest => tanf16(x),
        RoundingMode::Upward => tanf16_upward(x),
        RoundingMode::Downward => tanf16_downward(x),
        RoundingMode::TowardZero => tanf16_toward_zero(x),
    }
}

#[inline(never)]
fn tanf16_upward(x: f16) -> f16 {
    tanf16_in::<Upward>(x)
}

#[inline(never)]
fn tanf16_downward(x: f16) -> f16 {
    tanf16_in::<Downward>(x)
}

#[inline(never)]
fn tanf16_toward_zero(x: f16) -> f16 {
    tanf16_in::<TowardZero>(x)
}

#[inline(always)]
fn tanf16_in<R: Rounding>(x: f16) -> f16 {
    let u = x.to_bits();
    let m = u & 0x7fff;
    if m >= 0x7c00 {
        return f16::from_bits(if m > 0x7c00 {
            quieted16(u)
        } else {
            DEFAULT_NAN16
        });
    }
    if m <= 0x2744 {
        // Up to this endpoint the nearest tangent is x. The C adds
        // x * 2^-12, less than half a binary16 spacing, to select the
        // neighbor only when rounding away from zero.
        let t = x as f32;
        return to_f16::<R>(fma32::<R>(t, f32::from_bits(0x3980_0000), t));
    }
    // The C corrects three magnitudes and four individual signed inputs.
    // The last four reflect the order and signs of the directed operations.
    let sign = u32::from(u & 0x8000) << 16;
    let bits = match u {
        0x55ed | 0xd5ed => sign | 0x3f22_2fff,
        0x658c | 0xe58c => sign | 0x38fc_de82,
        0x6429 | 0xe429 => sign | 0x38bd_a6e1,
        0x681e => 0xbc0e_0fdf,
        0xe74e => 0xbf6f_a001,
        0xe807 => 0xc002_9fff,
        0x6f4d => 0xbfc3_3fff,
        _ => {
            let i1 = usize::from(u >> 5);
            let i2 = usize::from(((u >> 10) << 5) | (u & 0x1f));
            let (s, c) = components::<R>(
                f32::from_bits(S1[i1]),
                f32::from_bits(C1[i1]),
                f32::from_bits(S2[i2]),
                f32::from_bits(C2[i2]),
            );
            return to_f16::<R>(quotient::<R>(s, c));
        }
    };
    to_f16::<R>(f32::from_bits(bits))
}

// Split x into a high part and a remainder. The product added by
// each FMA rounds separately. Negate before rounding the product.
#[inline(always)]
fn components<R: Rounding>(s1: f32, c1: f32, s2: f32, c2: f32) -> (f32, f32) {
    let s = fma32::<R>(s1, c2, mul32::<R>(c1, s2));
    let c = fma32::<R>(c1, c2, mul32::<R>(-s1, s2));
    (s, c)
}

// For directed rounding, the least binary32 value at least as large
// as a quotient is also the least one at least as large as its upward
// binary64 rounding, since every binary32 is a binary64. The argument
// reverses for downward and applies by sign for rounding toward zero.
// To nearest we divide in binary32 directly to avoid double rounding.
#[inline(always)]
fn quotient<R: Rounding>(s: f32, c: f32) -> f32 {
    if R::MODE == RoundingMode::Nearest {
        s / c
    } else {
        to_f32::<R>(round_div::<R>(f64::from(s), f64::from(c)))
    }
}

#[cfg(test)]
mod tests {
    use super::{components, quotient};
    use crate::rounding::{Downward, Nearest, TowardZero, Upward};

    #[test]
    fn both_products_round_before_the_fused_sums() {
        let a = f32::from_bits(0x3f80_0400);
        let b = f32::from_bits(0x3f7f_f800);
        let below = f32::from_bits(0x3f7f_ffff);
        // a*b = 1 - 2^-26. Zero c2 isolates both products, including
        // the negative one, whose direction must reverse with the sign.
        assert_eq!(components::<Nearest>(a, a, b, 0.0), (1.0, -1.0));
        assert_eq!(components::<Upward>(a, a, b, 0.0), (1.0, -below));
        assert_eq!(components::<Downward>(a, a, b, 0.0), (below, -1.0));
        assert_eq!(components::<TowardZero>(a, a, b, 0.0), (below, -below));
        // Zero s2 isolates the multiplication inside each FMA.
        assert_eq!(components::<Downward>(a, a, 0.0, b), (below, below));
    }

    #[test]
    fn neither_fused_product_rounds_before_cancellation() {
        let a = f32::from_bits(0x3f80_0800);
        let b = f32::from_bits(0x3f80_1000);
        // (1 + 2^-12)^2 - (1 + 2^-11) = 2^-24. Rounding the square first
        // loses this term and gives zero.
        let tiny = f32::from_bits(0x3380_0000);
        assert_eq!(components::<Nearest>(a, 1.0, -b, a).0, tiny);
        assert_eq!(components::<Nearest>(1.0, a, b, a).1, tiny);
    }

    #[test]
    fn the_quotient_rounds_to_binary32_before_conversion() {
        // The adjacent floats around 1/3 end in ...1010 and ...1011.
        // Its repeating binary expansion is closer to the upper one.
        let lo = f32::from_bits(0x3eaa_aaaa);
        let hi = f32::from_bits(0x3eaa_aaab);
        assert_eq!(quotient::<Nearest>(1.0, 3.0), hi);
        assert_eq!(quotient::<Downward>(1.0, 3.0), lo);
        assert_eq!(quotient::<Upward>(1.0, -3.0), -lo);
        assert_eq!(quotient::<TowardZero>(-1.0, 3.0), -lo);
    }
}
