// Correctly rounded base-2 logarithm of binary64 values.
//
// Copyright (c) 2023-2026 Alexei Sibidanov <sibid@uvic.ca>.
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
// ExNative translated this file into Rust from src/binary64/log2/log2.c of CORE-MATH at the pinned revision 4531625f19bbc37c122cb3a6d3084c00db98a70a.

//! The accurate path of `cr_log2` (`as_log2_refine` of CORE-MATH) in round-to-nearest,
//! as it was before the modes: the code of the plain function `log2`, kept apart from
//! the generic `refine.rs` (see there) so that `log2` stays the code it was.

use super::refine_tables::{CL, CY, LL, T1, T2, T3, T4};
use crate::b;
use crate::fma::fma;

/// `fasttwosum` of CORE-MATH: the sum and its rounding error, for |x| >= |y|.
fn fasttwosum(x: f64, y: f64) -> (f64, f64) {
    let s = x + y;
    let z = s - x;
    (s, y - z)
}

/// `adddd` of CORE-MATH: the sum of two double-doubles.
fn adddd(xh: f64, xl: f64, ch: f64, cl: f64) -> (f64, f64) {
    let s = xh + ch;
    let d = s - xh;
    (s, ((ch - d) + (xh + (d - s))) + (xl + cl))
}

/// `muldd_acc` of CORE-MATH: the product of two double-doubles.
fn muldd_acc(xh: f64, xl: f64, ch: f64, cl: f64) -> (f64, f64) {
    let ahlh = ch * xl;
    let alhh = cl * xh;
    let ahhh = ch * xh;
    let mut ahhl = fma(ch, xh, -ahhh);
    ahhl += alhh + ahlh;
    fasttwosum(ahhh, ahhl)
}

/// `polydd` of CORE-MATH: a double-double polynomial in a double-double
/// argument, whose last coefficient is added to `l` (the C's `*l`).
fn polydd(xh: f64, xl: f64, c: &[[f64; 2]], l: f64) -> (f64, f64) {
    let mut i = c.len() - 1;
    let mut ch = c[i][0] + l;
    let mut cl = ((c[i][0] - ch) + l) + c[i][1];
    while i > 0 {
        i -= 1;
        (ch, cl) = muldd_acc(xh, xl, ch, cl);
        let th = ch + c[i][0];
        let tl = (c[i][0] - th) + ch;
        ch = th;
        cl += tl + c[i][1];
    }
    (ch, cl)
}

/// The correctly rounded base-2 logarithm of the positive `x`, given `a`,
/// the fast path's approximation of it.
pub(super) fn as_log2_refine(x: f64, a: f64) -> f64 {
    let mut t = x.to_bits();
    let ex = (t >> 52) as i32;
    let mut e = ex - 0x3ff;
    if ex == 0 {
        // 0 or subnormal
        let k = t.leading_zeros() as i32;
        e -= k - 12;
        t <<= k - 11;
    }
    t &= !0u64 >> 12;
    t |= 0x3ffu64 << 52;
    let ed = e as f64;
    let v = (a - ed + b(0x3ff0000800000000)).to_bits();
    let i = v.wrapping_sub(0x3ffu64 << 52) >> (52 - 16);
    let i1 = (i >> 12) as usize;
    let i2 = ((i >> 8) & 0xf) as usize;
    let i3 = ((i >> 4) & 0xf) as usize;
    let i4 = (i & 0xf) as usize;
    let l0 = LL[0][i1][0] + LL[1][i2][0] + (LL[2][i3][0] + LL[3][i4][0]) + ed;
    let l1 = LL[0][i1][1] + LL[1][i2][1] + (LL[2][i3][1] + LL[3][i4][1]);
    let l2 = LL[0][i1][2] + LL[1][i2][2] + (LL[2][i3][2] + LL[3][i4][2]);
    let t12 = T1[i1] * T2[i2];
    let t34 = T3[i3] * T4[i4];
    let th = t12 * t34;
    let tl = fma(t12, t34, -th);
    let tf = f64::from_bits(t);
    let dh = th * tf;
    let dl = fma(th, tf, -dh);
    let sh = tl * tf;
    let sl = fma(tl, tf, -sh);
    let (xh, xl) = fasttwosum(dh - 1.0, dl);
    let (xh, xl) = adddd(xh, xl, sh, sl);
    let sl = xh * (CL[0] + xh * (CL[1] + xh * CL[2]));
    let (sh, sl) = polydd(xh, xl, &CY, sl);
    let (sh, sl) = muldd_acc(xh, xl, sh, sl);
    let (sh, sl) = adddd(sh, sl, l1, l2);
    let (v0, v2) = fasttwosum(l0, sh);
    let (mut v1, v2) = fasttwosum(v2, sl);
    let mut tb = v1.to_bits();
    if tb & (!0u64 >> 12) == 0 {
        // even if t and v2 are always of the same sign here, leave it aligned with other functions
        let w = v2.to_bits();
        // d=1 if t and v2 are of the same sign, d=-1 otherwise
        let d = 2 * (((tb ^ w) as i64) >> 63) + 1;
        tb = tb.wrapping_add(d as u64);
        v1 = f64::from_bits(tb);
    }
    v1 + v0
}
