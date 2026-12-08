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
// Source map: `erfc_asympt_accurate` is lines 1004-1122 of erfc.c. The tables `Tacc` (lines 992-1003) and its `exceptions` (lines 1010-1033) are in `tables_tacc.rs` and `tables_exceptions_asympt.rs`.

//! The accurate path of `cr_erfc` for large x: the asymptotic formula.

use super::erf::{a_mul, fast_two_sum, two_sum};
use super::exp_accurate::exp_accurate;
use super::tables_exceptions_asympt::EXCEPTIONS_ASYMPT;
use super::tables_tacc::TACC;
use crate::b;
use crate::fma::fma;

/// `erfc_asympt_accurate`: assume 0x1.b59ffb450828cp+0 < x <
/// 0x1.b39dc41e48bfdp+4, thus 1.70 < x < 27.3.
pub(super) fn erfc_asympt_accurate(x: f64) -> f64 {
    // the table of exceptional cases is sorted by ascending values of the 1st entry
    let mut i = 0;
    while i < 22 {
        if x == EXCEPTIONS_ASYMPT[i][0] {
            return EXCEPTIONS_ASYMPT[i][1] + EXCEPTIONS_ASYMPT[i][2];
        }
        i += 1;
    }

    // exception which subnormal output which cannot be put in the above table
    if x == b(0x403a8f7bfbd15495) {
        // 0x1.a8f7bfbd15495p+4
        return fma(b(0x0000000000000001), -0.25, b(0x000667bd620fd95b)); // 0x1p-1074, 0x1.99ef5883f656cp-1024
    }

    // first approximate exp(-x^2)
    let (mut uh, mut ul) = a_mul(x, x);
    let (eh, el, e) = exp_accurate(-uh, -ul);
    // eh+el approximates exp(-x^2), where 2.92 < x^2 < 742

    // compute 1/x as double-double
    let yh = 1.0 / x;
    // Newton's iteration for 1/x is y -> y + y*(1-x*y)
    let yl = yh * fma(-x, yh, 1.0);
    // yh+yl approximates 1/x
    const THRESHOLD: [f64; 10] = [
        b(0x3fb4500000000000), // 0x1.45p-4
        b(0x3fbe000000000000), // 0x1.e0p-4
        b(0x3fc3f00000000000), // 0x1.3fp-3
        b(0x3fc9500000000000), // 0x1.95p-3
        b(0x3fcf500000000000), // 0x1.f5p-3
        b(0x3fd3100000000000), // 0x1.31p-2
        b(0x3fd7100000000000), // 0x1.71p-2
        b(0x3fdbc00000000000), // 0x1.bcp-2
        b(0x3fe0b00000000000), // 0x1.0bp-1
        b(0x3fe3000000000000), // 0x1.3p-1
    ];
    let mut i = 0;
    while yh > THRESHOLD[i] {
        i += 1;
    }
    // 0 <= i <= 9
    let p = &TACC[i];
    // now evaluate p(yh + yl)
    (uh, ul) = a_mul(yh, yh);
    ul = fma(2.0 * yh, yl, ul);
    // uh+ul approximates 1/x^2
    // the polynomial p has degree 29+2i, and its coefficient of largest
    // degree is p[14+6+i]
    let mut zh = p[14 + 6 + i];
    let mut zl = 0.0;
    let (mut h, mut l);
    let mut j = 27 + 2 * i;
    while j >= 13 {
        // degree j: (zh+zl)*(uh+ul)+p[(j-1)/2+6]]
        (h, l) = a_mul(zh, uh);
        l = fma(zh, ul, l);
        l = fma(zl, uh, l);
        (zh, zl) = two_sum(p[(j - 1) / 2 + 6], h);
        zl += l;
        j -= 2;
    }
    let mut j: i64 = 11;
    while j >= 1 {
        // degree j: (zh+zl)*(uh+ul)+p[j-1]+p[j]
        (h, l) = a_mul(zh, uh);
        l = fma(zh, ul, l);
        l = fma(zl, uh, l);
        (zh, zl) = two_sum(p[(j - 1) as usize], h);
        zl += l + p[j as usize];
        j -= 2;
    }
    // multiply by yh+yl
    (uh, ul) = a_mul(zh, yh);
    ul = fma(zh, yl, ul);
    ul = fma(zl, yh, ul);
    // now uh+ul approximates p(1/x), i.e., erfc(x)*exp(x^2)
    // now multiply (uh+ul)*(eh+el), after normalizing uh+ul to reduce the
    // number of exceptional cases
    (uh, ul) = fast_two_sum(uh, ul);
    (h, l) = a_mul(uh, eh);
    l = fma(uh, el, l);
    l = fma(ul, eh, l);
    // multiply by 2^e
    let mut res = libm::ldexp(h + l, e);
    if res < b(0x0010000000000000) {
        // 0x1p-1022
        // for erfc(x) in the subnormal range, we have to perform a special
        // rounding
        let mut corr = h - libm::ldexp(res, -e);
        corr += l;
        // add corr*2^e
        res += libm::ldexp(corr, e);
    }
    res
}
