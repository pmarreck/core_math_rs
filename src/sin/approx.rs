// Correctly-rounded sine function for binary64 value.
//
// Copyright (c) 2026 Paul Zimmermann and Alexei Sibidanov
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
// ExNative translated this file into Rust from src/binary64/sin/sin.c of CORE-MATH at the pinned revision 4531625f19bbc37c122cb3a6d3084c00db98a70a.
// Source map: `moderate` is the arithmetic of cr_sin_moderate (sin.c lines 879-919) up to its rounding test and `large` that of cr_sin_large (lines 921-952) up to its; they are copies of `sin_moderate` and `sin_large` of mod.rs, for the directed rounding modes.

//! The fast paths' approximations of `sin(x)`, up to their rounding tests, for
//! the directed modes.
//!
//! These are copies of the arithmetic of `sin_moderate` and `sin_large` of
//! `super` (the round-to-nearest fast paths of CORE-MATH, with the same
//! operations in the same order and so the same results), which stop before
//! the rounding test. They are separate so that `sin` keeps its machine code:
//! sharing the code with it, even through an inlined function, changed the
//! instructions the compiler chose for `sin`. The comparison with the C in all
//! four modes (every result of a directed mode is made from these) is what
//! keeps the copies equal to the originals.

use super::arith::{fastsum, muldd};
use super::tables_u1::U1;
use super::tables_u2::U2;
use super::{PIH, PIL, SGN, reduce_large};
use crate::fma::fma;
use crate::rounding::Nearest;
use crate::{b, nearest_i64};

/// The error bound of the rounding test of `cr_sin_moderate`.
pub(super) const EPS_MODERATE: f64 = b(0x3bfde00000000000); // 0x1.dep-64

/// The error bound of the rounding test of `cr_sin_large`.
pub(super) const EPS_LARGE: f64 = b(0x3c00100000000000); // 0x1.01p-63

/// The fast path of `cr_sin_moderate` up to its rounding test, for
/// 2^-26 < |x| < 2^31: `fh + fl` approximates sin(x) within `EPS_MODERATE`.
/// `sbit` is the sign bit of x.
#[inline(always)]
pub(super) fn moderate(x: f64, mut sbit: usize) -> (f64, f64) {
    let ax = x.abs();
    let invpi = b(0x40b45f306dc9c883); // |invpi/2^14 - 1/pi| < 2^-55.496
    let k = crate::round_ties_even(invpi * ax);
    // |2^14*(pih + pil) + pi| < 2^-108.041
    let rh = fma(k, PIH, ax); // rh is exact
    let rl = k * PIL;
    let r = rh + rl; // |r| < 2^-13.339
    let r2 = r * r;
    // k is an integer below 2^45 here, so this is `(int64_t)k` of the C.
    let j = nearest_i64(k);
    sbit ^= ((j >> 14) & 1) as usize; // reduction by an odd multiple of pi?
    let i1 = ((j >> 7) & 0x7f) as usize;
    let i2 = (j & 0x7f) as usize;
    let (s1h, s1l) = muldd::<Nearest>(U1[i1][0], U1[i1][1], U2[i2][2], U2[i2][3]);
    let (s2h, s2l) = muldd::<Nearest>(U2[i2][0], U2[i2][1], U1[i1][2], U1[i1][3]);
    let (big_sh, big_sl) = fastsum::<Nearest>(s1h, s1l, s2h, s2l);
    let big_ch = U1[i1][2] * U2[i2][2] - U1[i1][0] * U2[i2][0];

    // For |r| <= 2^-13.339, r - 0x1.55555553068fp-3 r^3 approximates sin(r)
    // with absolute error < 2^-76.494, and -0.5 r^2 + 0x1.55555553bfd3p-5 r^4
    // approximates cos(r)-1 with absolute error < 2^-92.723.
    let sh = r * (1.0 - b(0x3fc55555553068f0) * r2);
    let ch = r2 * (-0.5 + b(0x3fa55555553bfd30) * r2);
    let fh = big_sh;
    let fl = big_sl + big_sh * ch + big_ch * sh;
    (SGN[sbit] * fh, SGN[sbit] * fl)
}

/// The fast path of `cr_sin_large` up to its rounding test, for |x| >= 2^31:
/// `fh + fl` approximates sin(x) within `EPS_LARGE`.
#[inline(always)]
pub(super) fn large(x: f64) -> (f64, f64) {
    let ax = x.abs();
    let (j, r) = reduce_large(ax);
    // Now x/(2pi) ~ k + j/2^15 + r with 0 <= r < 2^-15.
    let sbit: usize = if x > 0.0 { 0 } else { 1 };
    let r2 = r * r;
    let sbit = sbit ^ (j >> 14) as usize; // reduction by an odd multiple of pi?
    let i1 = ((j >> 7) & 0x7f) as usize;
    let i2 = (j & 0x7f) as usize;
    let (s1h, s1l) = muldd::<Nearest>(U1[i1][0], U1[i1][1], U2[i2][2], U2[i2][3]);
    let (s2h, s2l) = muldd::<Nearest>(U2[i2][0], U2[i2][1], U1[i1][2], U1[i1][3]);
    let (big_sh, big_sl) = fastsum::<Nearest>(s1h, s1l, s2h, s2l);
    let big_ch = U1[i1][2] * U2[i2][2] - U1[i1][0] * U2[i2][0];

    let sh = r * (b(0x401921fb54442d18) - b(0x4044abbcdb6b26d1) * r2);
    let ch = r2 * (b(0xc033bd3cc9be45de) + b(0x40503c1eee483083) * r2);
    let fh = big_sh;
    let fl = big_sl + big_sh * ch + big_ch * sh;
    (SGN[sbit] * fh, SGN[sbit] * fl)
}
