// Correctly-rounded natural exponential function for binary16 value.
//
// Copyright (c) 2025 Maxence Ponsardin and Paul Zimmermann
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
// ExNative translated this file into Rust from src/binary16/exp/expf16.c of CORE-MATH at the revision pinned in flake.nix.
// Source map: `expf16_in` is `cr_expf16` (without `errno` and the exception flags: they are computed in `status.rs`), with the mode of `fesetround` as the type `R`; `T1` and `T2` are the tables of the same names (tables.rs, tables_t2.rs). The C returns the float product `T1[i1].f * T2[i2].f` converted to `_Float16`, two roundings, both in the mode `fesetround` set: `mul32` and `to_f16` are those two. A NaN argument is the rule of src/nan.rs (the C uses `x + x`).

//! Correctly rounded exponential function for binary16 values.

mod status;
mod tables;
mod tables_t2;

pub use status::expf16_status;

use crate::nan::quieted16;
use crate::rounding::{
    Downward, Nearest, Rounding, RoundingMode, TowardZero, Upward, mul32, to_f16,
};
use tables::T1;
use tables_t2::T2;

/// `expf16(x)` correctly rounded to nearest (`cr_expf16` of CORE-MATH):
/// [`expf16_with`] with [`Nearest`](crate::Nearest).
pub fn expf16(x: f16) -> f16 {
    expf16_in::<Nearest>(x)
}

/// `expf16(x)` correctly rounded in the rounding mode `R`: the result of
/// CORE-MATH's `cr_expf16` run under `fesetround` of that mode, bit for bit,
/// with the mode chosen by the type `R` and never by the hardware.
///
/// [`Upward`] returns the least binary16 value at least as large as exp(`x`).
/// [`Downward`] and [`TowardZero`] return the greatest one at most as large.
/// Overflow gives positive infinity or 65504. Underflow gives a subnormal
/// or positive zero. For example, exp(−10) rounds to 762 × 2⁻²⁴ in nearest
/// and upward modes and to 761 × 2⁻²⁴ in downward and toward-zero modes.
///
/// Both signed zeros give 1 and negative infinity gives +0 in every mode.
/// A NaN retains its sign and payload with the quiet bit set.
pub fn expf16_with<R: Rounding>(x: f16) -> f16 {
    // One function for each mode, each a copy of the body with the mode folded
    // in, so that `expf16` keeps the code of the C's round-to-nearest function.
    match R::MODE {
        RoundingMode::Nearest => expf16(x),
        RoundingMode::Upward => expf16_upward(x),
        RoundingMode::Downward => expf16_downward(x),
        RoundingMode::TowardZero => expf16_toward_zero(x),
    }
}

#[inline(never)]
fn expf16_upward(x: f16) -> f16 {
    expf16_in::<Upward>(x)
}

#[inline(never)]
fn expf16_downward(x: f16) -> f16 {
    expf16_in::<Downward>(x)
}

#[inline(never)]
fn expf16_toward_zero(x: f16) -> f16 {
    expf16_in::<TowardZero>(x)
}

/// The body of `cr_expf16` with the rounding mode `R`.
///
/// x is decomposed into x1 + x2, x1 the high bits of its encoding (the sign,
/// the exponent and the top five bits of the significand) and x2 the low
/// ones, and exp(x) = exp(x1) * exp(x2), each factor a tabulated float. For an
/// infinity both tables give the right limit (+inf, or +0 times a finite
/// factor); a NaN is not a table's business here.
#[inline(always)]
fn expf16_in<R: Rounding>(x: f16) -> f16 {
    let u = x.to_bits();
    if u & 0x7fff > 0x7c00 {
        // Return the quieted argument, matching the C's x + x.
        return f16::from_bits(quieted16(u));
    }
    let i1 = usize::from(u >> 5);
    let i2 = usize::from(((u >> 10) << 5) | (u & 0x1f));
    finish::<R>(f32::from_bits(T1[i1]), f32::from_bits(T2[i2]))
}

/// The C's last two operations: the float product of the two tabulated floats,
/// and its conversion to `_Float16`, each rounded in the mode.
#[inline(always)]
fn finish<R: Rounding>(t1: f32, t2: f32) -> f16 {
    to_f16::<R>(mul32::<R>(t1, t2))
}

#[cfg(test)]
mod tests {
    use super::finish;
    use crate::rounding::{Downward, Nearest, TowardZero, Upward};

    /// The product and the conversion are each rounded in the mode, so a product
    /// of floats that is not exact is moved by the mode before the conversion
    /// moves it again: no tabulated pair of the C's tables shows it (the results
    /// of the two roundings in a row and of a plain float product agree on every
    /// argument), so two products made for it are held to the results of rounding
    /// the exact product twice.
    #[test]
    fn the_float_product_and_the_conversion_are_each_rounded_in_the_mode() {
        let results = |t1: u32, t2: u32| {
            let (t1, t2) = (f32::from_bits(t1), f32::from_bits(t2));
            [
                finish::<Nearest>(t1, t2).to_bits(),
                finish::<Upward>(t1, t2).to_bits(),
                finish::<Downward>(t1, t2).to_bits(),
                finish::<TowardZero>(t1, t2).to_bits(),
            ]
        };
        // (1 + 2^-13) (1 - 2^-13) = 1 - 2^-26: a float just below 1 to nearest is 1, and
        // downward it is 1 - 2^-24, which converts downward to 1 - 2^-11 (0x3bff).
        assert_eq!(
            results(0x3f80_0400, 0x3f7f_f800),
            [0x3c00, 0x3c00, 0x3bff, 0x3bff]
        );
        // (1 + 2^-13) (1 - 2^-13 + 2^-24) = 1 + 3 * 2^-26 + ...: upward it is 1 + 2^-23,
        // which converts upward to 1 + 2^-10 (0x3c01), where the nearest float 1 does not.
        assert_eq!(
            results(0x3f80_0400, 0x3f7f_f801),
            [0x3c00, 0x3c01, 0x3c00, 0x3c00]
        );
    }
}
