//  Correctly-rounded complementary error function for the binary64 format
//
// Copyright (c) 2022-2026 Alexei Sibidanov, Paul Zimmermann, Tom Hubrecht and
// Claude-Pierre Jeannerod.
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
// ExNative translated this file into Rust from src/binary64/erfc/erfc.c of CORE-MATH at the pinned revision 4531625f19bbc37c122cb3a6d3084c00db98a70a.
// Source map: `E2` is lines 702-723 and `exp_accurate` is lines 727-785 of erfc.c.

//! `exp_accurate` of `cr_erfc`: exp(x) with a target accuracy of 104 bits.

use crate::rounding::dd::{fasttwosum, twosum};
use crate::rounding::{Rounding, a_mul_in, round_fma, round_product, round_sum};
use crate::{b, nearest_i64};

/// A degree-19 polynomial approximating exp(x) for 1/sqrt(2) <= x <= sqrt(2)
/// with relative error bounded by 2^-104.311 (see file exp_accurate.sollya).
/// Coefficients of degree 0-7 are double-double and stored first,
/// coefficients of degree 8-19 are double and follow.
// BEGIN GENERATED E2 from erfc/erfc.c E2 (tools/tables)
const E2: [f64; 28] = [
    b(0x3ff0000000000000),
    b(0xb960000000000000), // degree 0
    b(0x3ff0000000000000),
    b(0xb9be200000000000), // degree 1
    b(0x3fe0000000000000),
    b(0x3a03c00000000000), // degree 2
    b(0x3fc5555555555555),
    b(0x3c655555555c78d9), // degree 3
    b(0x3fa5555555555555),
    b(0x3c455555545616e2), // degree 4
    b(0x3f81111111111111),
    b(0x3c011110121fc314), // degree 5
    b(0x3f56c16c16c16c17),
    b(0xbbef49e06ee3a56e), // degree 6
    b(0x3f2a01a01a01a01a),
    b(0x3b6b053e1eeab9c0), // degree 7
    b(0x3efa01a01a01a01a), // degree 8
    b(0x3ec71de3a556c733), // degree 9
    b(0x3e927e4fb7789f66), // degree 10
    b(0x3e5ae64567f54abe), // degree 11
    b(0x3e21eed8eff8958b), // degree 12
    b(0x3de6124613837216), // degree 13
    b(0x3da93974aaf26a57), // degree 14
    b(0x3d6ae7f4fd6d0bd9), // degree 15
    b(0x3d2ae7e982620b25), // degree 16
    b(0x3ce94e4ca59460d8), // degree 17
    b(0x3ca69a2a4b7ef36d), // degree 18
    b(0x3c6abfe1602308c9), // degree 19
];
// END GENERATED E2

/// `exp_accurate`: `(h, l, e)` with 2^e*(h+l) an approximation of exp(xh+xl)
/// for -742 <= xh+xl <= -2.92, with target accuracy 104 bits.
///
/// Every operation is the C's in the mode `R`.
pub(super) fn exp_accurate<R: Rounding>(xh: f64, xl: f64) -> (f64, f64, i32) {
    // first reduce argument: xh + xl ~ k*log(2) + yh + yl
    // approximates 1/log(2)
    const INVLOG2ACC: f64 = b(0x3ff71547652b82fe); // 0x1.71547652b82fep+0
    // The C's `int k = roundeven_finite(xh * INVLOG2acc)` (erfc.c line 733):
    // |xh * INVLOG2acc| < 2^11, so nearest_i64 is exact. The product is the
    // C's, rounded in the mode.
    let k = nearest_i64(round_product::<R>(xh, INVLOG2ACC)) as i32;
    // since |xh| <= 742, |k| <= round(742/log(2)) = 1070
    // subtract k*log(2), where LOG2H+LOG2L approximates log(2)
    const LOG2HACC: f64 = b(0x3fe62e42fefa39ef); // 0x1.62e42fefa39efp-1
    // we approximate LOG2Lacc ~ log(2) - LOG2H with 38 bits, so that
    // k*LOG2Lacc is exact (k has at most 11 bits)
    const LOG2LACC: f64 = b(0x3c7abc9e3b398000); // 0x1.abc9e3b398p-56
    const LOG2TINY: f64 = b(0x398f97b57a079a19); // 0x1.f97b57a079a19p-103
    let mut yh = round_fma::<R>(-k as f64, LOG2HACC, xh);
    // since |xh+xl| >= 2.92 we have |k| >= 4;
    // (|k|-1/2)*log(2) <= |x| <= (|k|+1/2)*log(2) thus
    // 1-1/(2|k|) <= |x/(k*log(2))| <= 1+1/(2|k|) thus by Sterbenz theorem
    // yh is exact too
    let (th, tl) = twosum::<R>(-(k as f64) * LOG2LACC, xl);
    let mut yl;
    (yh, yl) = fasttwosum::<R>(yh, th);
    yl = round_fma::<R>(-k as f64, LOG2TINY, round_sum::<R>(yl, tl));
    // now yh+yl approximates xh + xl - k*log(2), and we approximate p(yh+yl)
    // in h + l
    // Since |xh| <= 742, we assume |xl| <= ulp(742) = 2^-43. Then since
    // |k| <= round(742/log(2)) = 1070, |yl| <= 1070*LOG2L + 2^-42 < 2^-42.7.
    // Since |yh| <= log(2)/2, the contribution of yl is negligible as long
    // as |i*p[i]*yh^(i-1)*yl| < 2^-104, which holds for i >= 16.
    // Thus for coefficients of degree 16 or more, we don't take yl into account.
    let mut h = E2[19 + 8]; // degree 19
    let mut i = 18;
    while i >= 16 {
        h = round_fma::<R>(h, yh, E2[i + 8]); // degree i
        i -= 1;
    }
    // degree 15: h*(yh+yl)+E2[15 + 8]
    let (th, mut tl) = a_mul_in::<R>(h, yh);
    tl = round_fma::<R>(h, yl, tl);
    let mut l;
    (h, l) = fasttwosum::<R>(E2[15 + 8], th);
    l = round_sum::<R>(l, tl);
    let mut i = 14;
    while i >= 8 {
        // degree i: (h+l)*(yh+yl)+E2[i+8]
        let (th, mut tl) = a_mul_in::<R>(h, yh);
        tl = round_fma::<R>(h, yl, tl);
        tl = round_fma::<R>(l, yh, tl);
        (h, l) = fasttwosum::<R>(E2[i + 8], th);
        l = round_sum::<R>(l, tl);
        i -= 1;
    }
    let mut i: i32 = 7;
    while i >= 0 {
        // degree i: (h+l)*(yh+yl)+E2[2i]+E2[2i+1]
        let (th, mut tl) = a_mul_in::<R>(h, yh);
        tl = round_fma::<R>(h, yl, tl);
        tl = round_fma::<R>(l, yh, tl);
        (h, l) = fasttwosum::<R>(E2[2 * i as usize], th);
        l = round_sum::<R>(l, round_sum::<R>(tl, E2[2 * i as usize + 1]));
        i -= 1;
    }
    // we have to multiply h,l by 2^k
    (h, l, k)
}
