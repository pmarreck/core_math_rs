// Correctly-rounded cosine function for binary64 value.
//
// Copyright (c) 2026 Paul Zimmermann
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
// ExNative translated this file into Rust from src/binary64/cos/cos.c of CORE-MATH at the pinned revision 4531625f19bbc37c122cb3a6d3084c00db98a70a.
// Source map: `moderate` is the arithmetic of cr_cos_moderate (cos.c lines 827-870) up to its rounding test and `large` that of cr_cos_large (lines 911-940) up to its; they are copies of `cos_moderate` and `cos_large` of mod.rs, for the directed rounding modes.

//! The fast paths' approximations of `cos(x)`, up to their rounding tests, for
//! the directed modes.
//!
//! These are copies of the arithmetic of `cos_moderate` and `cos_large` of
//! `super` (the round-to-nearest fast paths of CORE-MATH, with the same
//! operations in the same order and so the same results), which stop before
//! the rounding test. They are separate so that `cos` keeps its machine code:
//! sharing the code with it, even through an inlined function, can change the
//! instructions the compiler chooses for `cos` (it did for `sin`). The
//! comparison with the C in all four modes (every result of a directed mode is
//! made from these) is what keeps the copies equal to the originals.

use super::tables_u1::U1;
use super::tables_u2::U2;
use super::{PIH, PIL, SGN, fastsum, muldd, reduce_large};
use crate::fma::fma;
use crate::{b, nearest_i64, round_ties_even};

/// The error bound of the rounding test of `cr_cos_moderate`.
pub(super) const EPS_MODERATE: f64 = b(0x3bfde00000000000); // 0x1.dep-64

/// The error bound of the rounding test of `cr_cos_large`.
pub(super) const EPS_LARGE: f64 = b(0x3c00100000000000); // 0x1.01p-63

/// The fast path of `cr_cos_moderate` up to its rounding test, for
/// 2^-27 <= `x` < 2^31 (`x` is |argument|): `fh + fl` approximates cos(x)
/// within `EPS_MODERATE`.
#[inline(always)]
pub(super) fn moderate(x: f64) -> (f64, f64) {
    let invpi = b(0x40b45f306dc9c883); // |invpi/2^14 - 1/pi| < 2^-55.496
    let k = round_ties_even(invpi * x);
    // |2^14*(pih + pil) + pi| < 2^-108.041
    let rh = fma(k, PIH, x); // rh is exact
    let rl = k * PIL;
    let r = rh + rl; // |r| < 2^-13.339
    let r2 = r * r;
    // k is an integer below 2^45 here, so this is `(int64_t)k` of the C.
    let j = nearest_i64(k);
    let sbit = ((j >> 14) & 1) as usize; // reduction by an odd multiple of pi?
    let i1 = ((j >> 7) & 0x7f) as usize;
    let i2 = (j & 0x7f) as usize;
    // c1h approximates cos(t1) cos(t2) where t1 = i1 pi/2^7 and t2 = i2 pi/2^14.
    let (c1h, c1l) = muldd(U1[i1][2], U1[i1][3], U2[i2][2], U2[i2][3]);
    // c2h approximates sin(t1) sin(t2).
    let (c2h, c2l) = muldd(U2[i2][0], U2[i2][1], U1[i1][0], U1[i1][1]);
    // Ch + Cl approximates cos(t1+t2) = cos(t1) cos(t2) - sin(t1) sin(t2).
    let (big_ch, big_cl) = fastsum(c1h, c1l, -c2h, -c2l);
    // Sh approximates sin(t1+t2) = sin(t1) cos(t2) + cos(t1) sin(t2).
    let big_sh = U1[i1][0] * U2[i2][2] + U1[i1][2] * U2[i2][0];

    // For |r| <= 2^-13.339, r - 0x1.55555553068fp-3 r^3 approximates sin(r)
    // with absolute error < 2^-76.494, and -0.5 r^2 + 0x1.55555553bfd3p-5 r^4
    // approximates cos(r)-1 with absolute error < 2^-92.723.
    let sh = r * (1.0 - b(0x3fc55555553068f0) * r2);
    let ch = r2 * (-0.5 + b(0x3fa55555553bfd30) * r2);
    let fh = big_ch;
    let fl = big_cl + big_ch * ch - big_sh * sh;
    (SGN[sbit] * fh, SGN[sbit] * fl)
}

/// The fast path of `cr_cos_large` up to its rounding test, for `x` >= 2^31
/// (`x` is |argument|): `fh + fl` approximates cos(x) within `EPS_LARGE`.
#[inline(always)]
pub(super) fn large(x: f64) -> (f64, f64) {
    let (j, r) = reduce_large(x);
    // Now x/(2pi) ~ k + j/2^15 + r with 0 <= r < 2^-15.
    let r2 = r * r;
    let sbit = (j >> 14) as usize; // reduction by an odd multiple of pi?
    let i1 = ((j >> 7) & 0x7f) as usize;
    let i2 = (j & 0x7f) as usize;
    let (c1h, c1l) = muldd(U1[i1][2], U1[i1][3], U2[i2][2], U2[i2][3]);
    let (c2h, c2l) = muldd(U2[i2][0], U2[i2][1], U1[i1][0], U1[i1][1]);
    let (big_ch, big_cl) = fastsum(c1h, c1l, -c2h, -c2l);
    let big_sh = U1[i1][0] * U2[i2][2] + U1[i1][2] * U2[i2][0];

    let sh = r * (b(0x401921fb54442d18) - b(0x4044abbcdb6b26d1) * r2);
    let ch = r2 * (b(0xc033bd3cc9be45de) + b(0x40503c1eee483083) * r2);
    let fh = big_ch;
    let fl = big_cl + big_ch * ch - big_sh * sh;
    (SGN[sbit] * fh, SGN[sbit] * fl)
}
