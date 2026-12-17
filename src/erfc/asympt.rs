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
// Source map: `erfc_asympt_fast` is lines 790-918 of erfc.c. The table `T` (lines 688-695) is in `tables_t.rs`. The exception flags it tests and clears (`fetestexcept`, `feclearexcept`, lines 797 and 911-913) do not change a value and are dropped.

//! The fast path of `cr_erfc` for large x: the asymptotic formula.

use super::erf::{a_mul, fast_two_sum};
use super::pow::{d_mul, exp_1, s_mul};
use super::tables_t::T;
use crate::b;
use crate::fma::fma;

/// `erfc_asympt_fast`: for 0x1.713786d9c7c09p+1 < x < 0x1.b39dc41e48bfdp+4,
/// using the asymptotic formula erfc(x) = exp(-x^2) * p(1/x), where p(x) is
/// computed with Sollya (files asympt[0-5].sollya). Returns `(h, l, err)`,
/// `err` a bound on the absolute error.
#[inline(always)]
pub(super) fn erfc_asympt_fast(x: f64) -> (f64, f64, f64) {
    // for x >= 0x1.9db1bb14e15cap+4, erfc(x) < 2^-970, and we might encounter
    // underflow issues in the computation of l, thus we delegate this case
    // to the accurate path
    if x >= b(0x4039db1bb14e15ca) {
        return (0.0, 0.0, 1.0);
    }

    // first approximate exp(-x^2):
    let (mut uh, mut ul) = a_mul(x, x);
    let (eh, el) = exp_1(-uh, -ul);
    // eh+el approximates exp(-x^2) with maximal relative error 2^-74.139

    // compute 1/x as double-double
    let yh = 1.0 / x;
    // Newton's iteration for 1/x is y -> y + y*(1-x*y)
    let yl = yh * fma(-x, yh, 1.0);

    // look for the right interval for yh
    // BEGIN GENERATED THRESHOLD from erfc/erfc.c threshold (tools/tables)
    const THRESHOLD: [f64; 6] = [
        b(0x3fbd500000000000),
        b(0x3fc59da6ca291ba6),
        b(0x3fcbc00000000000),
        b(0x3fd0c00000000000),
        b(0x3fd3800000000000),
        b(0x3fd6300000000000),
    ];
    // END GENERATED THRESHOLD
    let mut i = 0;
    while yh > THRESHOLD[i] {
        i += 1;
    }

    let p = &T[i];
    (uh, ul) = a_mul(yh, yh); // exact
    // Since |yh| <= 1, we have |uh| <= 1 and |ul| <= 2^-53.
    ul = fma(2.0 * yh, yl, ul);

    // evaluate p(uh+ul)
    let mut zh = p[12]; // degree 23
    zh = fma(zh, uh, p[11]); // degree 21
    zh = fma(zh, uh, p[10]); // degree 19
    // degree 17: zh*(uh+ul)+p[i]
    let (mut h, mut l) = s_mul(zh, uh, ul);
    let mut zl;
    (zh, zl) = fast_two_sum(p[9], h);
    zl += l;

    let mut j: usize = 15;
    while j >= 3 {
        (h, l) = d_mul(zh, zl, uh, ul);
        (zh, zl) = fast_two_sum(p[j.div_ceil(2)], h);
        zl += l;
        j -= 2;
    }
    // degree 1: (zh+zl)*(uh+ul)+p[0]+p[1]
    (h, l) = d_mul(zh, zl, uh, ul);
    (zh, zl) = fast_two_sum(p[0], h);
    zl += l + p[1];
    // multiply by yh+yl
    (uh, ul) = d_mul(zh, zl, yh, yl);
    // now uh+ul approximates p(1/x)
    // now multiply (uh+ul)*(eh+el)
    (h, l) = d_mul(uh, ul, eh, el);

    // avoid a spurious underflow in 0x1.d9p-68 * h
    if h >= b(0x044151b9a3fdd5c9) {
        // 0x1.151b9a3fdd5c9p-955
        (h, l, b(0x3bbd900000000000) * h) // 2^-67.115 < 0x1.d9p-68
    } else {
        (h, l, b(0x0010000000000000)) // 0x1p-1022: this overestimates 0x1.d9p-68 * h
    }
}
