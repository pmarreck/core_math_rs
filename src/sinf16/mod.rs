// Correctly-rounded sine for binary16 value.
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
// ExNative translated this file into Rust from src/binary16/sin/sinf16.c of CORE-MATH at the revision pinned in flake.nix.
// Source map: `sinf16_in` is `cr_sinf16` (without `errno` and the exception flags: they are computed in `status.rs`), with the mode of `fesetround` as the type `R`; `S1`, `C1`, `S2` and `C2` are the tables of the same names (tables.rs, tables_c1.rs, tables_s2.rs, tables_c2.rs). The C computes `__builtin_fmaf(S1[i1].f, C2[i2].f, C1[i1].f * S2[i2].f)`, a float product and a fused multiply-add, and converts the result to `_Float16`: three roundings, all in the mode `fesetround` set, which `mul32`, `fma32` and `to_f16` are. The two exceptional arguments of the C (`m == 0x658c` and `m == 0x6429`) return a float constant converted to `_Float16`: `exceptional`. A NaN or infinite argument is the rule of src/nan.rs (the C gets a NaN from its tables, whose bits are the target's).

//! Correctly rounded sine function for binary16 values.

mod status;
mod tables;
mod tables_c1;
mod tables_c2;
mod tables_s2;

pub use status::sinf16_status;

use crate::nan::{DEFAULT_NAN16, quieted16};
use crate::rounding::{
    Downward, Nearest, Rounding, RoundingMode, TowardZero, Upward, fma32, mul32, to_f16,
};
use tables::S1;
use tables_c1::C1;
use tables_c2::C2;
use tables_s2::S2;

/// Return the sine of `x` radians, rounded to nearest with ties to even.
/// Equivalent to [`sinf16_with`] with [`Nearest`](crate::Nearest).
pub fn sinf16(x: f16) -> f16 {
    sinf16_in::<Nearest>(x)
}

/// Return the sine of `x` radians, correctly rounded to binary16 in mode `R`.
/// [`Upward`] rounds toward positive infinity, [`Downward`] toward negative
/// infinity and [`TowardZero`] toward zero. The sign of the sine determines
/// which direction leads toward zero. For example, sin(10) is negative,
/// so rounding it toward zero gives the same result as rounding upward.
///
/// Both signed zeros keep their sign. Either infinity gives the default
/// NaN. A NaN input keeps its sign and payload with the quiet bit set.
pub fn sinf16_with<R: Rounding>(x: f16) -> f16 {
    // One function for each mode, each a copy of the body with the mode folded
    // in, so that `sinf16` keeps the code of the C's round-to-nearest function.
    match R::MODE {
        RoundingMode::Nearest => sinf16(x),
        RoundingMode::Upward => sinf16_upward(x),
        RoundingMode::Downward => sinf16_downward(x),
        RoundingMode::TowardZero => sinf16_toward_zero(x),
    }
}

#[inline(never)]
fn sinf16_upward(x: f16) -> f16 {
    sinf16_in::<Upward>(x)
}

#[inline(never)]
fn sinf16_downward(x: f16) -> f16 {
    sinf16_in::<Downward>(x)
}

#[inline(never)]
fn sinf16_toward_zero(x: f16) -> f16 {
    sinf16_in::<TowardZero>(x)
}

/// The two arguments (up to sign) whose sine the tables do not give right
/// ("two exceptional cases"): the C returns a float constant for each, converted
/// to `_Float16` in the mode. `m` is the encoding without the sign, `negative`
/// the sign of the argument.
///
/// The C uses the approximations `0x1.f9bd02p-14` for sin(1420) and
/// `-0x1.7b4dc2p-14` for sin(1065). Both magnitudes are normal in binary16.
/// For a negative argument, reverse the sign before rounding.
#[cold]
#[inline(never)]
fn exceptional<R: Rounding>(m: u16, negative: bool) -> f16 {
    // 0x1.f9bd02p-14 and 0x1.7b4dc2p-14 as floats.
    const FIRST: u32 = 0x38fc_de81;
    const SECOND: u32 = 0x38bd_a6e1;
    let (magnitude, flip) = if m == 0x658c {
        (FIRST, negative)
    } else {
        (SECOND, !negative)
    };
    to_f16::<R>(f32::from_bits(magnitude | (u32::from(flip) << 31)))
}

/// The body of `cr_sinf16` with the rounding mode `R`.
///
/// x = x1 + x2, x1 the high bits of its encoding (the sign, the exponent and
/// the top five bits of the significand) and x2 the low ones, and sin(x) =
/// sin(x1) cos(x2) + cos(x1) sin(x2), each factor a tabulated float. The
/// fused multiply-add fixes the order of evaluation, as in the C.
#[inline(always)]
fn sinf16_in<R: Rounding>(x: f16) -> f16 {
    let u = x.to_bits();
    let m = u & 0x7fff;
    if m >= 0x7c00 {
        // A NaN argument: itself, quieted; an infinity: invalid (the C's
        // table gives a NaN for both).
        return f16::from_bits(if m > 0x7c00 {
            quieted16(u)
        } else {
            DEFAULT_NAN16
        });
    }
    if m == 0x658c || m == 0x6429 {
        return exceptional::<R>(m, u >> 15 != 0);
    }
    let i1 = usize::from(u >> 5);
    let i2 = usize::from(((u >> 10) << 5) | (u & 0x1f));
    finish::<R>(
        f32::from_bits(S1[i1]),
        f32::from_bits(C2[i2]),
        f32::from_bits(C1[i1]),
        f32::from_bits(S2[i2]),
    )
}

/// The C's last three operations: the float product `c1 * s2`, the fused
/// multiply-add `s1 * c2 + that`, and the conversion to `_Float16`, each rounded
/// in the mode.
#[inline(always)]
fn finish<R: Rounding>(s1: f32, c2: f32, c1: f32, s2: f32) -> f16 {
    to_f16::<R>(fma32::<R>(s1, c2, mul32::<R>(c1, s2)))
}

#[cfg(test)]
mod tests {
    use super::finish;
    use crate::rounding::{Downward, Nearest, TowardZero, Upward};

    fn results(s1: u32, c2: u32, c1: u32, s2: u32) -> [u16; 4] {
        let (s1, c2, c1, s2) = (
            f32::from_bits(s1),
            f32::from_bits(c2),
            f32::from_bits(c1),
            f32::from_bits(s2),
        );
        [
            finish::<Nearest>(s1, c2, c1, s2).to_bits(),
            finish::<Upward>(s1, c2, c1, s2).to_bits(),
            finish::<Downward>(s1, c2, c1, s2).to_bits(),
            finish::<TowardZero>(s1, c2, c1, s2).to_bits(),
        ]
    }

    /// The product, the sum and the conversion are each rounded in the mode, and
    /// the multiply-add is fused (one rounding), so operands the tables of the C
    /// do not hold show what the arithmetic does: the results of rounding the
    /// exact value as the C's operations round it.
    #[test]
    fn the_product_the_fused_sum_and_the_conversion_are_each_rounded_in_the_mode() {
        // s1 = 0: the product c1 * s2 alone, rounded in the mode and converted
        // (the two products of the expf16 test: 1 - 2^-26 and 1 + 3 * 2^-26).
        assert_eq!(
            results(0, 0x3f80_0000, 0x3f80_0400, 0x3f7f_f800),
            [0x3c00, 0x3c00, 0x3bff, 0x3bff]
        );
        assert_eq!(
            results(0, 0x3f80_0000, 0x3f80_0400, 0x3f7f_f801),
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
