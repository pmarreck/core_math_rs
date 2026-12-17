// Correctly-rounded inverse hyperbolic tangent function for binary64.
//
// Copyright (c) 2023-2025 Alexei Sibidanov <sibid@uvic.ca>.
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
// ExNative translated this file into Rust from src/binary64/atanh/atanh.c of CORE-MATH at the pinned revision 4531625f19bbc37c122cb3a6d3084c00db98a70a.
// Source map: the helpers are those of atanh.c (`fasttwosub` lines 48-52, `adddd` lines 54-58, `muldd_acc` lines 78-82, `mulddd` lines 91-95, `polydd` lines 97-111) with every operation rounded in the mode; `refine_inputs` is lines 213-217 and 313-314 (the quotient (1+|x|)/(1-|x|) as a double-double, and its `fasttwosum`).

//! The arithmetic of the accurate paths of `cr_atanh` in a directed mode: each
//! addition, subtraction, product, quotient and fused multiply-add of the C
//! is rounded in the mode, as the C's under `fesetround`
//! (`crate::rounding::dd` has the primitives). A double-double result whose
//! tail is a hundred bits below the result decides the rounding of an
//! argument within that of a double, and round-to-nearest arithmetic and the
//! directed arithmetic of the C need not agree on its sign. Called with
//! `Nearest` every function is the C's operation to nearest.

use crate::rounding::dd::{add, fasttwosum, mul, sub};
use crate::rounding::{Rounding, round_div, round_fma};

/// `fasttwosub` of CORE-MATH: the difference and its rounding error.
#[inline(always)]
pub(super) fn fasttwosub<R: Rounding>(x: f64, y: f64) -> (f64, f64) {
    let s = sub::<R>(x, y);
    let z = sub::<R>(x, s);
    (s, sub::<R>(z, y))
}

/// `adddd` of CORE-MATH: the sum of two double-doubles.
#[inline(always)]
pub(super) fn adddd<R: Rounding>(xh: f64, xl: f64, ch: f64, cl: f64) -> (f64, f64) {
    let s = add::<R>(xh, ch);
    let d = sub::<R>(s, xh);
    let low = add::<R>(sub::<R>(ch, d), add::<R>(xh, sub::<R>(d, s)));
    (s, add::<R>(low, add::<R>(xl, cl)))
}

/// `muldd_acc` of CORE-MATH: the product of two double-doubles, normalized by
/// a `fasttwosum`.
#[inline(always)]
pub(super) fn muldd_acc<R: Rounding>(xh: f64, xl: f64, ch: f64, cl: f64) -> (f64, f64) {
    let ahlh = mul::<R>(ch, xl);
    let alhh = mul::<R>(cl, xh);
    let ahhh = mul::<R>(ch, xh);
    let ahhl = add::<R>(round_fma::<R>(ch, xh, -ahhh), add::<R>(alhh, ahlh));
    fasttwosum::<R>(ahhh, ahhl)
}

/// `mulddd` of CORE-MATH: the product of a double-double and a double.
#[inline(always)]
pub(super) fn mulddd<R: Rounding>(xh: f64, xl: f64, ch: f64) -> (f64, f64) {
    let hh = mul::<R>(xh, ch);
    (hh, add::<R>(round_fma::<R>(ch, xh, -hh), mul::<R>(xl, ch)))
}

/// `polydd` of CORE-MATH; `l` is the C's `*l` on entry, and the second result
/// is its value on return.
#[inline(always)]
pub(super) fn polydd<R: Rounding>(xh: f64, xl: f64, c: &[[f64; 2]], l: f64) -> (f64, f64) {
    let mut i = c.len() - 1;
    let (mut ch, mut cl) = fasttwosum::<R>(c[i][0], l);
    cl = add::<R>(cl, c[i][1]);
    while i > 0 {
        i -= 1;
        (ch, cl) = muldd_acc::<R>(xh, xl, ch, cl);
        let (th, tl) = fasttwosum::<R>(c[i][0], ch);
        ch = th;
        cl = add::<R>(cl, add::<R>(tl, c[i][1]));
    }
    (ch, cl)
}

/// `c[0] + x*(c[1] + x*(c[2] + ...))`, as the C writes its polynomials of
/// the tails, each operation rounded in the mode.
#[inline(always)]
pub(super) fn horner<R: Rounding>(x: f64, c: &[f64]) -> f64 {
    let mut p = c[c.len() - 1];
    for &ci in c[..c.len() - 1].iter().rev() {
        p = add::<R>(ci, mul::<R>(x, p));
    }
    p
}

/// `th + tl`, the double-double quotient (1+|x|)/(1-|x|), in the mode, as
/// `fasttwosum` of the C's fast path leaves it: the arguments of
/// `as_atanh_refine`, which the fast path of the C computes in the mode.
#[inline(always)]
pub(super) fn refine_inputs<R: Rounding>(ax: f64) -> (f64, f64) {
    let (ph, pl) = fasttwosum::<R>(1.0, ax);
    let (qh, ql) = fasttwosub::<R>(1.0, ax);
    let iqh = round_div::<R>(1.0, qh);
    let th = mul::<R>(ph, iqh);
    let residual = sub::<R>(round_fma::<R>(-qh, iqh, 1.0), mul::<R>(ql, iqh));
    let correction = mul::<R>(add::<R>(pl, mul::<R>(ph, residual)), iqh);
    let tl = add::<R>(round_fma::<R>(ph, iqh, -th), correction);
    fasttwosum::<R>(th, tl)
}
