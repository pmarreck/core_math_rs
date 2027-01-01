// Correctly-rounded inverse hyperbolic cosine function for the
//   binary64 floating point format.
//
// Copyright (c) 2023 Alexei Sibidanov.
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
// ExNative translated this file into Rust from src/binary64/acosh/acosh.c of CORE-MATH at the pinned revision 4531625f19bbc37c122cb3a6d3084c00db98a70a.
// Source map: the helpers are those of acosh.c (`twosum` lines 61-69, `adddd` lines 72-76, `muldd_acc` lines 83-87, `mulddd` lines 89-95, `polydd` lines 97-109) with every operation rounded in the mode; `first_branch_root` is lines 223-225 (`sh` and `sl` of the branch for x < 0x1.1e83e425aee63p+0).

//! The arithmetic of the accurate paths of `cr_acosh` in a directed mode: each
//! addition, subtraction, product, quotient, square root and fused
//! multiply-add of the C is rounded in the mode, as the C's under `fesetround`
//! (`crate::rounding::dd` has the primitives). A double-double result whose
//! tail is a hundred bits below the result decides the rounding of an
//! argument within that of a double, and round-to-nearest arithmetic and the
//! directed arithmetic of the C need not agree on its sign. Called with
//! `Nearest` every function is the C's operation to nearest.

use crate::rounding::dd::{add, fasttwosum, mul, sub, twosum};
use crate::rounding::{Rounding, round_div, round_fma, sqrt};

/// `adddd` of CORE-MATH: twosum(xh,ch) + (xl + cl).
#[inline(always)]
pub(super) fn adddd<R: Rounding>(xh: f64, xl: f64, ch: f64, cl: f64) -> (f64, f64) {
    let (s, l) = twosum::<R>(xh, ch);
    (s, add::<R>(l, add::<R>(xl, cl)))
}

/// `muldd_acc` of CORE-MATH (Algorithm 10 of Joldes, Muller and Popescu).
#[inline(always)]
pub(super) fn muldd_acc<R: Rounding>(xh: f64, xl: f64, ch: f64, cl: f64) -> (f64, f64) {
    let ahlh = mul::<R>(ch, xl);
    let alhh = mul::<R>(cl, xh);
    let ahhh = mul::<R>(ch, xh);
    let ahhl = round_fma::<R>(ch, xh, -ahhh);
    let ahhl = add::<R>(ahhl, add::<R>(alhh, ahlh));
    fasttwosum::<R>(ahhh, ahhl)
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

/// `sh` and `sl` of the branch for 1 < x < 0x1.1e83e425aee63p+0, from
/// `z = x - 1` (exact), in the mode: `sh = sqrt(2z)` and
/// `sl = fma(sh, sh, -2z) * (sh * (-0.25 / z))`.
#[inline(always)]
pub(super) fn first_branch_root<R: Rounding>(z: f64) -> (f64, f64) {
    let iz = round_div::<R>(-0.25, z);
    let zt = 2.0 * z;
    let sh = sqrt::<R>(zt).0;
    let sl = mul::<R>(round_fma::<R>(sh, sh, -zt), mul::<R>(sh, iz));
    (sh, sl)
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

#[cfg(test)]
mod tests;
