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

//! Correctly rounded base-2 logarithm of a binary64 value: the fast path.

mod refine;
mod refine_tables;
mod tables;

use crate::b;
use crate::fma::fma;
use crate::nan::{DEFAULT_NAN, quieted};
use refine::as_log2_refine;
use tables::{B, L1, L2, R1, R2};

/// `fasttwosum` of CORE-MATH: the sum and its rounding error, for |x| >= |y|.
pub(super) fn fasttwosum(x: f64, y: f64) -> (f64, f64) {
    let s = x + y;
    let z = s - x;
    (s, y - z)
}

/// `adddd` of CORE-MATH: the sum of two double-doubles.
pub(super) fn adddd(xh: f64, xl: f64, ch: f64, cl: f64) -> (f64, f64) {
    let s = xh + ch;
    let d = s - xh;
    (s, ((ch - d) + (xh + (d - s))) + (xl + cl))
}

/// `muldd_acc` of CORE-MATH: the product of two double-doubles.
pub(super) fn muldd_acc(xh: f64, xl: f64, ch: f64, cl: f64) -> (f64, f64) {
    let ahlh = ch * xl;
    let alhh = cl * xh;
    let ahhh = ch * xh;
    let mut ahhl = fma(ch, xh, -ahhh);
    ahhl += alhh + ahlh;
    fasttwosum(ahhh, ahhl)
}

/// `polydd` of CORE-MATH: a double-double polynomial in a double-double
/// argument, whose last coefficient is added to `l` (the C's `*l`).
pub(super) fn polydd(xh: f64, xl: f64, c: &[[f64; 2]], l: f64) -> (f64, f64) {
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

/// The correctly rounded base-2 logarithm of `x` (`cr_log2` of CORE-MATH).
///
/// The C returns the platform's NaN for a negative `x`; this returns
/// `DEFAULT_NAN` (`nan.rs`), and a NaN argument quieted.
pub fn log2(x: f64) -> f64 {
    // BEGIN GENERATED C4 from log2/log2.c c (tools/tables)
    const C4: [f64; 4] = [
        b(0xbfd62e41d56c6400),
        b(0x3fc47fd2632d2d32),
        b(0xbfb5504497831ba7),
        b(0x3fa7a3314c5bef3c),
    ];
    // END GENERATED C4
    let mut t = x.to_bits();
    // The C's `int ex = t.u>>52` keeps the sign bit: ex >= 0x800 is negative.
    let ex = (t >> 52) as i32;
    let mut e = ex - 0x3ff;
    if ex == 0 {
        // 0 or subnormal
        if t == 0 {
            // +0
            return f64::NEG_INFINITY;
        }
        let k = t.leading_zeros() as i32;
        e -= k - 12;
        t <<= k - 11;
    }
    if ex >= 0x7ff {
        if (t << 1) == 0 {
            // -0
            return f64::NEG_INFINITY;
        }
        if (t << 1) > (0x7ffu64 << 53) {
            // nan
            return quieted(x);
        }
        if (t >> 63) != 0 {
            // < 0
            return DEFAULT_NAN;
        }
        // inf
        return x;
    }
    t &= !0u64 >> 12;
    if t == 0 {
        // as_log2_exact
        return e as f64;
    }
    let ed = e as f64;
    let i = (t >> (52 - 5)) as usize;
    let d = (t & (!0u64 >> 17)) as i64;
    let j = t
        .wrapping_add(u64::from(B[i].0) << 33)
        .wrapping_add((i64::from(B[i].1) * (d >> 16)) as u64)
        >> (52 - 10);
    t |= 0x3ffu64 << 52;
    let i1 = (j >> 5) as usize;
    let i2 = (j & 0x1f) as usize;
    const L2H: f64 = b(0x3ff7154800000000);
    const L2L: f64 = b(0xbe9ad47a2f472159);
    let r = R1[i1] * R2[i2];
    let tf = f64::from_bits(t);
    let o = r * tf;
    let dxl = fma(r, tf, -o);
    let dxh = o - L2H;
    let dx = dxh + dxl;
    let dx2 = dx * dx;
    let f = dx2 * ((C4[0] + dx * C4[1]) + dx2 * (C4[2] + dx * C4[3]));
    let lt = (L1[i1][1] + L2[i2][1]) + ed;
    let lh = lt + dxh;
    let mut ll = (lt - lh) + dxh;
    ll += ((L1[i1][0] + L2[i2][0]) + dxl) + dxh * L2L;
    ll += f;
    const EPS: f64 = 2.64e-22;
    let lb = lh + (ll - EPS);
    let ub = lh + (ll + EPS);
    if lb == ub {
        return lb;
    }
    as_log2_refine(x, ub)
}
