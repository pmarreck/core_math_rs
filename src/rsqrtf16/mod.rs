// Correctly-rounded reciprocal square root function for binary16 value.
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
// ExNative translated this file into Rust from src/binary16/rsqrt/rsqrtf16.c of CORE-MATH at the revision pinned in flake.nix.
// Source map: rsqrtf16_with translates cr_rsqrtf16 without errno.
// tables.rs contains the generated T1, T2 and T3. finish rounds the
// binary32 product and the cast to binary16 in the selected mode.
// NaN bits follow crate::nan. status.rs handles the IEEE flags.

//! Correctly rounded reciprocal square root of a binary16 value.

mod status;
mod tables;
use crate::nan::{DEFAULT_NAN16, quieted16};
use crate::rounding::{Nearest, Rounding, mul32, to_f16};
pub use status::rsqrtf16_status;
use tables::{T1, T2, T3};

/// Return the reciprocal square root of `x`, rounded to nearest with ties to even.
pub fn rsqrtf16(x: f16) -> f16 {
    rsqrtf16_with::<Nearest>(x)
}

/// Return the reciprocal square root of `x` in mode `R`. A signed zero
/// gives infinity of the same sign. Positive infinity gives positive zero.
/// Negative nonzero arguments give the default NaN. A NaN input keeps
/// its sign and payload and is quieted.
#[inline]
pub fn rsqrtf16_with<R: Rounding>(x: f16) -> f16 {
    let u = x.to_bits();
    let i1 = usize::from(u >> 10);
    let i2 = usize::from(u & 0x3ff);
    if i1 >= 31 {
        return special(u);
    }
    if i1 == 0 {
        // T3[0] is positive infinity, the C's 1/+0.
        return to_f16::<R>(f32::from_bits(T3[i2]));
    }
    finish::<R>(f32::from_bits(T1[i1]), f32::from_bits(T2[i2]))
}

#[inline(always)]
fn special(u: u16) -> f16 {
    if u & 0x7fff > 0x7c00 {
        return f16::from_bits(quieted16(u));
    }
    match u {
        0x7c00 => f16::from_bits(0),
        0x8000 => f16::NEG_INFINITY,
        _ => f16::from_bits(DEFAULT_NAN16),
    }
}

#[inline(always)]
fn finish<R: Rounding>(a: f32, b: f32) -> f16 {
    to_f16::<R>(mul32::<R>(a, b))
}

#[cfg(test)]
mod tests {
    use super::finish;
    use crate::{Downward, Nearest, TowardZero, Upward};

    /// Products immediately below and above 1, each rounding to 1 in
    /// binary32 to nearest. Directed rounding must survive both stages.
    #[test]
    fn product_and_cast_each_follow_the_mode() {
        let a = f32::from_bits(0x3f800001); // 1 + 2^-23
        let below = f32::from_bits(0x3f7ffffe); // 1 - 2^-23
        let above = f32::from_bits(0x3f7fffff); // 1 - 2^-24
        assert_eq!(finish::<Nearest>(a, below).to_bits(), 0x3c00);
        assert_eq!(finish::<Nearest>(a, above).to_bits(), 0x3c00);
        assert_eq!(finish::<Downward>(a, below).to_bits(), 0x3bff);
        assert_eq!(finish::<TowardZero>(a, below).to_bits(), 0x3bff);
        assert_eq!(finish::<Upward>(a, above).to_bits(), 0x3c01);
    }
}
