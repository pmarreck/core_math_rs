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

use super::exp_accurate::exp_accurate;
use super::tables_exceptions_asympt::EXCEPTIONS_ASYMPT;
use super::tables_tacc::TACC;
use crate::b;
use crate::rounding::dd::{fasttwosum, twosum};
use crate::rounding::{
    Rounding, RoundingMode, a_mul_in, round_div, round_fma, round_product, round_sum, scale_pow2,
};

/// `erfc_asympt_accurate`: assume 0x1.b59ffb450828cp+0 < x <
/// 0x1.b39dc41e48bfdp+4, thus 1.70 < x < 27.3.
///
/// In the mode `R` the last operations are the mode's: the sums of the
/// table of exceptions, the fused multiply-add of the special subnormal
/// argument, and those of [`finish`].
pub(super) fn erfc_asympt_accurate<R: Rounding>(x: f64) -> f64 {
    // the table of exceptional cases is sorted by ascending values of the 1st entry
    let mut i = 0;
    while i < 22 {
        if x == EXCEPTIONS_ASYMPT[i][0] {
            return round_sum::<R>(EXCEPTIONS_ASYMPT[i][1], EXCEPTIONS_ASYMPT[i][2]);
        }
        i += 1;
    }

    // exception which subnormal output which cannot be put in the above table
    if x == b(0x403a8f7bfbd15495) {
        // 0x1.a8f7bfbd15495p+4
        return round_fma::<R>(b(0x0000000000000001), -0.25, b(0x000667bd620fd95b)); // 0x1p-1074, 0x1.99ef5883f656cp-1024
    }

    let (h, l, e) = asympt_value::<R>(x);
    finish::<R>(h, l, e)
}

/// The accurate approximation of erfc(x) for 0x1.b59ffb450828cp+0 < x <
/// 0x1.b39dc41e48bfdp+4 that is not in the tables of exceptions, as `(h, l,
/// e)` with `(h + l) * 2^e` the value: the C's computation before its last
/// operations.
#[inline(always)]
pub(super) fn asympt_value<R: Rounding>(x: f64) -> (f64, f64, i32) {
    // first approximate exp(-x^2)
    let (mut uh, mut ul) = a_mul_in::<R>(x, x);
    let (eh, el, e) = exp_accurate::<R>(-uh, -ul);
    // eh+el approximates exp(-x^2), where 2.92 < x^2 < 742

    // compute 1/x as double-double
    let yh = round_div::<R>(1.0, x);
    // Newton's iteration for 1/x is y -> y + y*(1-x*y)
    let yl = round_product::<R>(yh, round_fma::<R>(-x, yh, 1.0));
    // yh+yl approximates 1/x
    // BEGIN GENERATED THRESHOLD from erfc/erfc.c threshold (tools/tables)
    const THRESHOLD: [f64; 10] = [
        b(0x3fb4500000000000),
        b(0x3fbe000000000000),
        b(0x3fc3f00000000000),
        b(0x3fc9500000000000),
        b(0x3fcf500000000000),
        b(0x3fd3100000000000),
        b(0x3fd7100000000000),
        b(0x3fdbc00000000000),
        b(0x3fe0b00000000000),
        b(0x3fe3000000000000),
    ];
    // END GENERATED THRESHOLD
    let mut i = 0;
    while yh > THRESHOLD[i] {
        i += 1;
    }
    // 0 <= i <= 9
    let p = &TACC[i];
    // now evaluate p(yh + yl)
    (uh, ul) = a_mul_in::<R>(yh, yh);
    ul = round_fma::<R>(2.0 * yh, yl, ul);
    // uh+ul approximates 1/x^2
    // the polynomial p has degree 29+2i, and its coefficient of largest
    // degree is p[14+6+i]
    let mut zh = p[14 + 6 + i];
    let mut zl = 0.0;
    let (mut h, mut l);
    let mut j = 27 + 2 * i;
    while j >= 13 {
        // degree j: (zh+zl)*(uh+ul)+p[(j-1)/2+6]]
        (h, l) = a_mul_in::<R>(zh, uh);
        l = round_fma::<R>(zh, ul, l);
        l = round_fma::<R>(zl, uh, l);
        (zh, zl) = twosum::<R>(p[(j - 1) / 2 + 6], h);
        zl = round_sum::<R>(zl, l);
        j -= 2;
    }
    let mut j: i64 = 11;
    while j >= 1 {
        // degree j: (zh+zl)*(uh+ul)+p[j-1]+p[j]
        (h, l) = a_mul_in::<R>(zh, uh);
        l = round_fma::<R>(zh, ul, l);
        l = round_fma::<R>(zl, uh, l);
        (zh, zl) = twosum::<R>(p[(j - 1) as usize], h);
        zl = round_sum::<R>(zl, round_sum::<R>(l, p[j as usize]));
        j -= 2;
    }
    // multiply by yh+yl
    (uh, ul) = a_mul_in::<R>(zh, yh);
    ul = round_fma::<R>(zh, yl, ul);
    ul = round_fma::<R>(zl, yh, ul);
    // now uh+ul approximates p(1/x), i.e., erfc(x)*exp(x^2)
    // now multiply (uh+ul)*(eh+el), after normalizing uh+ul to reduce the
    // number of exceptional cases
    (uh, ul) = fasttwosum::<R>(uh, ul);
    (h, l) = a_mul_in::<R>(uh, eh);
    l = round_fma::<R>(uh, el, l);
    l = round_fma::<R>(ul, eh, l);
    (h, l, e)
}

/// The C's `ldexp(v, e)` in the mode `R`: `v * 2^e` rounded once (a result in
/// the subnormal range is the only inexact case).
#[inline(always)]
fn ldexp<R: Rounding>(v: f64, e: i32) -> f64 {
    if R::MODE == RoundingMode::Nearest {
        return libm::ldexp(v, e);
    }
    if v == 0.0 {
        return v;
    }
    scale_pow2::<R>(v, i64::from(e)).0
}

/// The C's last operations: `(h + l) * 2^e` in the mode `R`. In the
/// subnormal range the result has been rounded twice (the sum, then the
/// scaling) and gets a correction, each operation in the mode.
#[inline(always)]
pub(super) fn finish<R: Rounding>(h: f64, l: f64, e: i32) -> f64 {
    // multiply by 2^e
    let mut res = ldexp::<R>(round_sum::<R>(h, l), e);
    if res < b(0x0010000000000000) {
        // 0x1p-1022
        // for erfc(x) in the subnormal range, we have to perform a special
        // rounding
        let mut corr = round_sum::<R>(h, -ldexp::<R>(res, -e));
        corr = round_sum::<R>(corr, l);
        // add corr*2^e
        res = round_sum::<R>(res, ldexp::<R>(corr, e));
    }
    res
}
