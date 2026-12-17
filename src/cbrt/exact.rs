// Correctly-rounded cubic root of binary64 value.
//
// Copyright (c) 2021-2022 Alexei Sibidanov.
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
// ExNative translated this file into Rust from src/binary64/cbrt/cbrt.c of CORE-MATH at the pinned revision 2a0cf1c8ae22c36ac3e6877ecad88447d8b18b1d.
// Source map: `exact` is `cr_cbrt` (lines 136-255) from `double r = 1/z` (line 187) to its end, with every floating-point operation rounded in the mode `R` (the helpers of `src/rounding/dd.rs`, `round_div`, `round_fma`), as the C's are under `fesetround`; the decoding of `x` before it (lines 143-186) is the caller's, and the C's table of hard cases (`hard_cases`, lines 207-239) is the one of `mod.rs`.

//! The C's approximation and its second iteration, every operation in the
//! mode, for the arguments on which the fast path of `cbrt` (round-to-nearest
//! arithmetic with the last sums in the mode) cannot decide.
//!
//! The first iteration's test (`first_test`) sends an argument here when its
//! rounding is within 2^-75 of a boundary; the approximation `y` and the
//! correction `dy` that the second iteration starts from are the C's own only
//! if they are computed as the C computes them, in the mode, so this repeats
//! the whole computation of the C operation by operation.

use super::{U0, U1, hard_cases};
use crate::b;
use crate::rounding::dd::{add, mul, sub};
use crate::rounding::{Rounding, round_div, round_fma};

/// What the C's decoding of the argument gives the rest of `cr_cbrt`.
pub(super) struct Decoded<'a> {
    /// The significand in [1, 2) (the C's `z`).
    pub z: f64,
    /// The argument scaled into [1, 8) with its sign (`zz`).
    pub zz: f64,
    /// 1, 2^(1/3) or 2^(2/3) with the sign of the argument (`cvt2`).
    pub scale: f64,
    /// `rsc[it << 1 | sign]`.
    pub rsc: f64,
    /// The polynomial `c`.
    pub c: &'a [f64; 4],
    /// `off[rm]`.
    pub off: f64,
    /// The C's `rm`: 0 for round-to-nearest, 1 downward, 2 upward, 3 toward zero.
    pub rm: usize,
    /// The sign of the argument, 0 or 1.
    pub sign: u64,
    /// The C's `et`.
    pub et: u32,
}

/// The C's `y1`, `dy` and result, in the mode `R`. With `always_second` the
/// second iteration runs whether or not the first one's test asks for it (for
/// tests of its arithmetic against the C's; the C's own test decides in use).
#[inline(never)]
pub(super) fn exact<R: Rounding>(d: &Decoded, always_second: bool) -> (f64, f64, f64) {
    let r = round_div::<R>(1.0, d.z);
    let rr = mul::<R>(r, d.rsc);
    let z2 = mul::<R>(d.z, d.z);
    let c0 = add::<R>(d.c[0], mul::<R>(d.z, d.c[1]));
    let c2 = add::<R>(d.c[2], mul::<R>(d.z, d.c[3]));
    let mut y = add::<R>(c0, mul::<R>(z2, c2));
    let mut y2 = mul::<R>(y, y);
    // y is an approximation of z^(1/3)
    let mut h = sub::<R>(mul::<R>(y2, mul::<R>(y, r)), 1.0);
    // h determines the error between y and z^(1/3)
    y = sub::<R>(y, mul::<R>(mul::<R>(h, y), sub::<R>(U0, mul::<R>(U1, h))));
    y = mul::<R>(y, d.scale);
    y2 = mul::<R>(y, y);
    let mut y2l = round_fma::<R>(y, y, -y2);
    let mut y3 = mul::<R>(y2, y);
    let mut y3l = add::<R>(round_fma::<R>(y, y2, -y3), mul::<R>(y, y2l));
    h = mul::<R>(add::<R>(sub::<R>(y3, d.zz), y3l), rr);
    let mut dy = mul::<R>(h, mul::<R>(y, U0));
    let mut y1 = sub::<R>(y, dy);
    dy = sub::<R>(sub::<R>(y, y1), dy);
    let ady = dy.abs();
    let ady0 = sub::<R>(ady, d.off).abs();
    let ady1 = sub::<R>(ady, add::<R>(b(0x3cb0000000000000), d.off)).abs(); // 0x1p-52
    if always_second || ady0 < b(0x3b40000000000000) || ady1 < b(0x3b40000000000000) {
        // 0x1p-75
        y2 = mul::<R>(y1, y1);
        y2l = round_fma::<R>(y1, y1, -y2);
        y3 = mul::<R>(y2, y1);
        y3l = add::<R>(round_fma::<R>(y1, y2, -y3), mul::<R>(y1, y2l));
        h = mul::<R>(add::<R>(sub::<R>(y3, d.zz), y3l), rr);
        dy = mul::<R>(h, mul::<R>(y1, U0));
        y = sub::<R>(y1, dy);
        dy = sub::<R>(sub::<R>(y1, y), dy);
        y1 = y;
        let ady = dy.abs();
        let ady0 = sub::<R>(ady, d.off).abs();
        let ady1 = sub::<R>(ady, add::<R>(b(0x3cb0000000000000), d.off)).abs();
        if ady0 < b(0x39d0000000000000) || ady1 < b(0x39d0000000000000) {
            // 0x1p-98
            y1 = hard_cases(d.rm, d.sign, d.zz, y1);
        }
    }
    let mut cvt3 = y1
        .to_bits()
        .wrapping_add((d.et as u64).wrapping_sub(342 + 1023) << 52);
    let m0 = (cvt3 << 30) as i64;
    let m1 = m0 >> 63;
    if ((m0 ^ m1) as u64) <= (1u64 << 30) {
        let cvt4 = b(y1.to_bits().wrapping_add(1 << 15) & 0xffff_ffff_ffff_0000);
        let residual = sub::<R>(sub::<R>(cvt4, y1), dy).abs();
        if residual < b(0x3c30000000000000) || d.zz.abs() == 1.0 {
            // 0x1p-60: an exact result (a perfect cube), or y1 within an
            // ulp of one.
            cvt3 = cvt3.wrapping_add(1 << 15) & 0xffff_ffff_ffff_0000;
        }
    }
    (y1, dy, b(cvt3))
}

#[cfg(test)]
mod tests;
