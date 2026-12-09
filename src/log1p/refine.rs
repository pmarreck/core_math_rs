// Correctly rounded log(1+x) for binary64 values.
//
// Copyright (c) 2024-2026 Alexei Sibidanov <sibid@uvic.ca>.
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
// ExNative translated this file into Rust from src/binary64/log1p/log1p.c of CORE-MATH at the pinned revision 2a0cf1c8ae22c36ac3e6877ecad88447d8b18b1d.
// Source map: `twosum` is lines 87-91, `sum` lines 99-103, `muldd` lines 105-109, `mulddd` lines 111-115, `polydd` lines 117-126 and `polyddd` lines 128-137; `as_log1p_refine` is lines 398-493. The C's out-pointers are returned tuples. The mode `R` decides only the last sum (line 493, `round_sum`) and the tiny argument (lines 405-406, `super::tiny`).

//! The accurate path of `log1p`: double-double arithmetic in round-to-nearest
//! and the quadripartite tables, with the last sum in the rounding mode.

use super::refine_tables::LN;
use super::tables::RT;
use super::{fastsum, fasttwosum, tiny};
use crate::b;
use crate::fma::fma;
use crate::round_ties_even;
use crate::rounding::{Rounding, round_sum};

/// `twosum` of CORE-MATH: `hi + lo` is `xh + ch` exactly.
#[inline(always)]
fn twosum(xh: f64, ch: f64) -> (f64, f64) {
    let s = xh + ch;
    let d = s - xh;
    (s, (ch - d) + (xh + (d - s)))
}

/// `sum`: the double-double sum of two double-doubles.
#[inline(always)]
fn sum(xh: f64, xl: f64, ch: f64, cl: f64) -> (f64, f64) {
    let (sh, sl) = twosum(xh, ch);
    (sh, (xl + cl) + sl)
}

/// `muldd`: the product of two double-doubles.
#[inline(always)]
fn muldd(xh: f64, xl: f64, ch: f64, cl: f64) -> (f64, f64) {
    let ahhh = ch * xh;
    (ahhh, (cl * xh + ch * xl) + fma(ch, xh, -ahhh))
}

/// `mulddd`: the product of a double and a double-double.
#[inline(always)]
fn mulddd(x: f64, ch: f64, cl: f64) -> (f64, f64) {
    let ahhh = ch * x;
    (ahhh, cl * x + fma(ch, x, -ahhh))
}

/// `polydd`: a polynomial of double-double coefficients at a double-double
/// argument, from the tail `l` of its leading coefficient.
#[inline(always)]
fn polydd(xh: f64, xl: f64, c: &[[f64; 2]], l: f64) -> (f64, f64) {
    let mut i = c.len() - 1;
    let (mut ch, l) = fasttwosum(c[i][0], l);
    let mut cl = c[i][1] + l;
    while i > 0 {
        i -= 1;
        (ch, cl) = muldd(xh, xl, ch, cl);
        (ch, cl) = fastsum(c[i][0], c[i][1], ch, cl);
    }
    (ch, cl)
}

/// `polyddd`: a polynomial of double-double coefficients at a double.
#[inline(always)]
fn polyddd(x: f64, c: &[[f64; 2]], l: f64) -> (f64, f64) {
    let mut i = c.len() - 1;
    let (mut ch, l) = fasttwosum(c[i][0], l);
    let mut cl = c[i][1] + l;
    while i > 0 {
        i -= 1;
        (ch, cl) = mulddd(x, ch, cl);
        (ch, cl) = fastsum(c[i][0], c[i][1], ch, cl);
    }
    (ch, cl)
}

/// `as_log1p_refine`: log(1+`x`) to about 100 bits, rounded in the mode `R`,
/// given `a`, an approximation of it (the fast path's lower bound).
#[inline(never)]
pub(super) fn as_log1p_refine<R: Rounding>(x: f64, a: f64) -> f64 {
    // BEGIN GENERATED CZ from log1p/log1p.c cz (tools/tables)
    const CZ: [[f64; 2]; 5] = [
        [b(0x3fd5555555555555), b(0x3c75555555555556)],
        [b(0xbfd0000000000000), b(0x3a925558eff3c1ef)],
        [b(0x3fc999999999999a), b(0xbc6999999a91d6ca)],
        [b(0xbfc5555555555555), b(0xbc6588aab185593a)],
        [b(0x3fc2492492492492), b(0x3c628c490abc528f)],
    ];
    // END GENERATED CZ
    // BEGIN GENERATED CZL from log1p/log1p.c czl (tools/tables)
    const CZL: [f64; 4] = [
        b(0xbfbfffffffffc555),
        b(0x3fbc71c71c7185aa),
        b(0xbfb9999d44449a31),
        b(0x3fb745d51f1817c7),
    ];
    // END GENERATED CZL
    // BEGIN GENERATED CY from log1p/log1p.c cy (tools/tables)
    const CY: [[f64; 2]; 5] = [
        [b(0x3ff0000000000000), b(0x0000000000000000)],
        [b(0xbfe0000000000000), b(0x0000000000000000)],
        [b(0x3fd5555555555555), b(0x3c75555555555555)],
        [b(0xbfd0000000000000), b(0xb9480007ed9858b7)],
        [b(0x3fc999999999999a), b(0xbc69999999999991)],
    ];
    // END GENERATED CY
    // BEGIN GENERATED CL from log1p/log1p.c cl (tools/tables)
    const CL: [f64; 4] = [
        b(0xbfc5555555555555),
        b(0x3fc2492492492492),
        b(0xbfc0000000073334),
        b(0x3fbc71c71c802f68),
    ];
    // END GENERATED CL
    let ix = x.to_bits();
    let mut ln22: f64;
    let mut ln21: f64;
    let mut ln20: f64;
    let ax = ix << 1;
    if ax < 0x7ea0000000000000 {
        if ax < 0x7940000000000000 {
            if ax == 0 {
                return x;
            }
            return tiny::<R>(x);
        }
        let mut x2h = x * x;
        let mut x2l = fma(x, x, -x2h);
        let (x3h, x3l) = mulddd(x, x2h, x2l);
        let sl = x * ((CZL[0] + x * CZL[1]) + x2h * (CZL[2] + x * CZL[3]));
        let (mut sh, mut sl) = polyddd(x, &CZ, sl);
        (sh, sl) = muldd(sh, sl, x3h, x3l);
        x2h *= -0.5;
        x2l *= -0.5;
        ln22 = x;
        (ln21, ln20) = fastsum(x2h, x2l, sh, sl);
    } else {
        let j = round_ties_even(a * b(0x40f71547652b82fe)) as i64; // 0x1.71547652b82fep+16
        let i = j + 34952;
        let j1 = ((i >> 12) & 0xf) as usize;
        let j2 = ((i >> 8) & 0xf) as usize;
        let j3 = ((i >> 4) & 0xf) as usize;
        let j4 = (i & 0xf) as usize;
        let je = i >> 16;
        let l = [
            (LN[0][j1][0] + LN[1][j2][0]) + (LN[2][j3][0] + LN[3][j4][0]),
            (LN[0][j1][1] + LN[1][j2][1]) + (LN[2][j3][1] + LN[3][j4][1]),
            (LN[0][j1][2] + LN[1][j2][2]) + (LN[2][j3][2] + LN[3][j4][2]),
        ];

        let mut t: f64;
        let mut dt: u64;
        if (ix as i64) < 0x4690000000000000 && ix < 0xbfe0000000000000 {
            let (tf, dtf) = twosum(1.0, x);
            t = tf;
            dt = dtf.to_bits();
            if dt << 1 == 0 {
                dt = 0;
            }
        } else {
            t = if (ix as i64) >= 0x4690000000000000 {
                x
            } else {
                1.0 + x
            };
            dt = 0;
        }
        t = f64::from_bits(t.to_bits().wrapping_sub((je as u64) << 52));

        let t12 = RT[0][j1] * RT[1][j2];
        let t34 = RT[2][j3] * RT[3][j4];
        let th = t12 * t34;
        let tl = fma(t12, t34, -th);
        let dh = th * t;
        let dl = fma(th, t, -dh);
        let sh = tl * t;
        let sl = fma(tl, t, -sh);
        let (mut xh, mut xl) = fasttwosum(dh - 1.0, dl);
        (xh, xl) = fastsum(xh, xl, sh, sl);
        if dt != 0 {
            dt = dt.wrapping_sub((je as u64) << 52);
            let dtf = f64::from_bits(dt);
            let ddh = th * dtf;
            let ddl = fma(th, dtf, -ddh) + tl * dtf;
            (xh, xl) = fastsum(xh, xl, ddh, ddl);
        }
        let sl = xh * ((CL[0] + xh * CL[1]) + (xh * xh) * (CL[2] + xh * CL[3]));
        let (sh, sl) = polydd(xh, xl, &CY, sl);
        let (sh, sl) = muldd(xh, xl, sh, sl);
        if je != 0 {
            let jf = je as f64;
            ln22 = b(0x3fe62e42fefa4000) * jf; // 0x1.62e42fefa4p-1*je
            ln21 = b(0xbd48432a1b0e2800) * jf; // -0x1.8432a1b0e28p-43*je
            ln20 = b(0x3a8cc01f97b57a08) * jf; // 0x1.cc01f97b57a08p-87*je
            ln22 += l[2];
            (ln21, ln20) = fastsum(ln21, ln20, l[1], l[0]);
        } else {
            ln22 = l[2];
            ln21 = l[1];
            ln20 = l[0];
        }
        (ln21, ln20) = sum(ln21, ln20, sh, sl);
    }
    (ln22, ln21) = fasttwosum(ln22, ln21);
    (ln21, ln20) = fasttwosum(ln21, ln20);

    let mut t = ln21.to_bits();
    if t & (!0u64 >> 12) == 0 {
        let w = ln20.to_bits();
        if (w ^ t) >> 63 != 0 {
            t = t.wrapping_sub(1);
        } else {
            t = t.wrapping_add(1);
        }
        ln21 = f64::from_bits(t);
    }
    round_sum::<R>(ln22, ln21)
}
