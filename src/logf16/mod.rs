// Correctly-rounded logarithm function for binary16 value.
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
// ExNative translated this file into Rust from src/binary16/log/logf16.c of CORE-MATH at the revision pinned in flake.nix.
// Source map: `logf16_in` is `cr_logf16` (without `errno` and the exception flags: they are computed in `status.rs`), with the mode of `fesetround` as the type `R`; `T1`, `T2` and `T3` are the tables of the same names (tables.rs). The C returns the float sum `T1[i1].f + T2[i2].f` converted to `_Float16`, two roundings, both in the mode `fesetround` set: `add32` and `to_f16` are those two; `T3[i2].f` converted is the subnormal case. The special results follow the rule of src/nan.rs: the C's `x + nan.f` for a negative argument (a signaling NaN constant, 0x7c01) and its `inf.f + x` for a NaN are the target's NaN bits, where the port returns the default NaN (0x7e00) and the NaN argument quieted.

//! Correctly rounded natural logarithm for binary16 values.

mod status;
mod tables;

pub use status::logf16_status;

use crate::nan::{DEFAULT_NAN16, quieted16};
use crate::rounding::{
    Downward, Nearest, Rounding, RoundingMode, TowardZero, Upward, add32, to_f16,
};
use tables::{T1, T2, T3};

/// `logf16(x)` correctly rounded to nearest (`cr_logf16` of CORE-MATH):
/// [`logf16_with`] with [`Nearest`](crate::Nearest).
pub fn logf16(x: f16) -> f16 {
    logf16_in::<Nearest>(x)
}

/// `logf16(x)` correctly rounded in the rounding mode `R`: the result of
/// CORE-MATH's `cr_logf16` run under `fesetround` of that mode, bit for bit
/// (a NaN result excepted: its bits are the rule of `crate::nan`), with the
/// mode chosen by the type `R` and never by the hardware.
///
/// For positive finite inputs, [`Upward`] rounds the logarithm toward
/// positive infinity and [`Downward`] toward negative infinity. [`TowardZero`]
/// agrees with upward rounding below 1 and downward rounding above 1.
///
/// In every mode, both signed zeros give negative infinity, 1 gives +0,
/// and positive infinity gives itself. A negative input, including negative
/// infinity, gives the default NaN. A NaN retains its sign and payload
/// with the quiet bit set.
pub fn logf16_with<R: Rounding>(x: f16) -> f16 {
    // One function for each mode, each a copy of the body with the mode folded
    // in, so that `logf16` keeps the code of the C's round-to-nearest function.
    match R::MODE {
        RoundingMode::Nearest => logf16(x),
        RoundingMode::Upward => logf16_upward(x),
        RoundingMode::Downward => logf16_downward(x),
        RoundingMode::TowardZero => logf16_toward_zero(x),
    }
}

#[inline(never)]
fn logf16_upward(x: f16) -> f16 {
    logf16_in::<Upward>(x)
}

#[inline(never)]
fn logf16_downward(x: f16) -> f16 {
    logf16_in::<Downward>(x)
}

#[inline(never)]
fn logf16_toward_zero(x: f16) -> f16 {
    logf16_in::<TowardZero>(x)
}

/// The bits of -infinity as a binary16.
const MINUS_INFINITY: u16 = 0xfc00;

/// The result bits of negative values, NaNs and infinities follow the
/// crate NaN rule. The status form records the flags separately.
#[cold]
#[inline(never)]
fn special(u: u16) -> f16 {
    if u == 0x8000 {
        // The C computes 1 / (-0). Its result is negative infinity in every mode.
        return f16::from_bits(MINUS_INFINITY);
    }
    if u & 0x7fff > 0x7c00 || u == 0x7c00 {
        // A NaN (of either sign), or +inf, which is its own logarithm.
        return f16::from_bits(quieted16(u));
    }
    // A negative argument, -inf included: the C's `x + nan.f`.
    f16::from_bits(DEFAULT_NAN16)
}

/// The body of `cr_logf16` with the rounding mode `R`.
///
/// x = 2^e * (1 + m): the exponent field `i1` and the 10-bit fraction `i2` give
/// the tabulated floats log(2^e) and log(1 + m), whose float sum is the
/// logarithm; the subnormal arguments have a table of their own.
#[inline(always)]
fn logf16_in<R: Rounding>(x: f16) -> f16 {
    let u = x.to_bits();
    // -0, a negative argument, a NaN or +inf: the exponent field of an
    // infinity or a NaN is all ones.
    if u >> 15 != 0 || u >> 10 == 0x1f {
        return special(u);
    }
    let i1 = usize::from(u >> 10);
    let i2 = usize::from(u & 0x3ff);
    if i1 == 0 {
        // T3[0] holds negative infinity, the result of -1 / (+0).
        return to_f16::<R>(f32::from_bits(T3[i2]));
    }
    finish::<R>(f32::from_bits(T1[i1]), f32::from_bits(T2[i2]))
}

/// The C's last two operations: the float sum of the two tabulated floats, and
/// its conversion to `_Float16`, each rounded in the mode.
#[inline(always)]
fn finish<R: Rounding>(t1: f32, t2: f32) -> f16 {
    to_f16::<R>(add32::<R>(t1, t2))
}

#[cfg(test)]
mod tests {
    use super::finish;
    use crate::rounding::{Downward, Nearest, TowardZero, Upward};

    /// The sum and the conversion are each rounded in the mode, so a sum of
    /// floats that is not exact is moved by the mode before the conversion moves
    /// it again: no tabulated pair of the C's tables shows it, so two sums made
    /// for it are held to the results of rounding the exact sum twice.
    #[test]
    fn the_float_sum_and_the_conversion_are_each_rounded_in_the_mode() {
        let results = |t1: u32, t2: u32| {
            let (t1, t2) = (f32::from_bits(t1), f32::from_bits(t2));
            [
                finish::<Nearest>(t1, t2).to_bits(),
                finish::<Upward>(t1, t2).to_bits(),
                finish::<Downward>(t1, t2).to_bits(),
                finish::<TowardZero>(t1, t2).to_bits(),
            ]
        };
        // 1 + 2^-25: upward the float sum is 1 + 2^-23, which converts upward to 0x3c01.
        assert_eq!(
            results(0x3f80_0000, 0x3300_0000),
            [0x3c00, 0x3c01, 0x3c00, 0x3c00]
        );
        // 1 - 2^-26: downward the float sum is 1 - 2^-24, which converts downward to 0x3bff.
        assert_eq!(
            results(0x3f80_0000, 0xb280_0000),
            [0x3c00, 0x3c00, 0x3bff, 0x3bff]
        );
    }
}
