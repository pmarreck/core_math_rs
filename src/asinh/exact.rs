// Correctly-rounded inverse hyperbolic sine function for binary64.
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
// ExNative translated this file into Rust from src/binary64/asinh/asinh.c of CORE-MATH at the pinned revision 4531625f19bbc37c122cb3a6d3084c00db98a70a.
// Source map: the helpers are those of asinh.c (`adddd` lines 49-53, `muldd_acc` lines 55-61, `mulddd` lines 63-69, `polydd` lines 71-82) with every operation rounded in the mode; `zero_inputs` and `refine_inputs` are the lines of `cr_asinh` (lines 178-283) that make the arguments of `as_asinh_zero` and `as_asinh_refine`.

//! The arithmetic of the accurate paths of `cr_asinh` in a directed mode: each
//! addition, subtraction, product, quotient, square root and fused
//! multiply-add of the C is rounded in the mode, as the C's under `fesetround`
//! (`crate::rounding::dd` has the primitives). A double-double result whose
//! tail is a hundred bits below the result decides the rounding of an
//! argument within that of a double, and round-to-nearest arithmetic and the
//! directed arithmetic of the C need not agree on its sign. Called with
//! `Nearest` every function is the C's operation to nearest.

use crate::rounding::dd::{add, fasttwosum, mul, sub};
use crate::rounding::{Rounding, round_div, round_fma, sqrt};

/// `adddd` of CORE-MATH: the sum of two double-doubles.
#[inline(always)]
pub(super) fn adddd<R: Rounding>(xh: f64, xl: f64, ch: f64, cl: f64) -> (f64, f64) {
    let s = add::<R>(xh, ch);
    let d = sub::<R>(s, xh);
    let low = add::<R>(sub::<R>(ch, d), add::<R>(xh, sub::<R>(d, s)));
    (s, add::<R>(low, add::<R>(xl, cl)))
}

/// `muldd_acc` of CORE-MATH: the product of two double-doubles, normalized.
#[inline(always)]
pub(super) fn muldd_acc<R: Rounding>(xh: f64, xl: f64, ch: f64, cl: f64) -> (f64, f64) {
    let ahlh = mul::<R>(ch, xl);
    let alhh = mul::<R>(cl, xh);
    let ahhh = mul::<R>(ch, xh);
    let ahhl = add::<R>(round_fma::<R>(ch, xh, -ahhh), add::<R>(alhh, ahlh));
    let ch = add::<R>(ahhh, ahhl);
    (ch, add::<R>(sub::<R>(ahhh, ch), ahhl))
}

/// `mulddd` of CORE-MATH: the product of a double-double and a double.
#[inline(always)]
pub(super) fn mulddd<R: Rounding>(xh: f64, xl: f64, ch: f64) -> (f64, f64) {
    let ahlh = mul::<R>(ch, xl);
    let ahhh = mul::<R>(ch, xh);
    let ahhl = add::<R>(round_fma::<R>(ch, xh, -ahhh), ahlh);
    let ch = add::<R>(ahhh, ahhl);
    (ch, add::<R>(sub::<R>(ahhh, ch), ahhl))
}

/// `polydd` of CORE-MATH; `l` is the C's `*l` on entry, and the second result
/// is its value on return.
#[inline(always)]
pub(super) fn polydd<R: Rounding>(xh: f64, xl: f64, c: &[[f64; 2]], l: f64) -> (f64, f64) {
    let mut i = c.len() - 1;
    let mut ch = add::<R>(c[i][0], l);
    // the C: cl = ((c[i][0] - ch) + l) + c[i][1]
    let mut cl = add::<R>(add::<R>(sub::<R>(c[i][0], ch), l), c[i][1]);
    while i > 0 {
        i -= 1;
        (ch, cl) = muldd_acc::<R>(xh, xl, ch, cl);
        let th = add::<R>(ch, c[i][0]);
        let tl = add::<R>(sub::<R>(c[i][0], th), ch);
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

/// `x*x` as a double-double, in the mode: the arguments of `as_asinh_zero`.
#[inline(always)]
pub(super) fn zero_inputs<R: Rounding>(x: f64) -> (f64, f64) {
    let x2h = mul::<R>(x, x);
    (x2h, round_fma::<R>(x, x, -x2h))
}

/// `ah + al`, the double-double approximation of `|x| + sqrt(1 + x^2)` (or of
/// its half beyond 2^52), in the mode: the arguments of `as_asinh_refine`,
/// which the fast path of the C computes in the mode. `ax` is `|x|`, below
/// 2^1024.
#[inline(always)]
pub(super) fn refine_inputs<R: Rounding>(ax: f64) -> (f64, f64) {
    let u = ax.to_bits();
    if u < 0x4190000000000000 {
        // |x| < 2^26
        let x2h = mul::<R>(ax, ax);
        let x2l = round_fma::<R>(ax, ax, -x2h);
        let (th, mut tl) = if u < 0x3ff0000000000000 {
            fasttwosum::<R>(1.0, x2h)
        } else {
            fasttwosum::<R>(x2h, 1.0)
        };
        tl = add::<R>(tl, x2l);
        let ah = sqrt::<R>(th).0;
        let rs = round_div::<R>(0.5, th);
        let mut al = mul::<R>(sub::<R>(tl, round_fma::<R>(ah, ah, -th)), mul::<R>(rs, ah));
        let (ah, tl) = fasttwosum::<R>(ah, ax);
        al = add::<R>(al, tl);
        (ah, al)
    } else if u < 0x4330000000000000 {
        // |x| < 2^52
        (2.0 * ax, round_div::<R>(0.5, ax))
    } else {
        (ax, 0.0)
    }
}
