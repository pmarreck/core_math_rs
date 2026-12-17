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
// Source map: `twosum` is lines 87-91, `sum` lines 99-103, `muldd` lines 105-109, `mulddd` lines 111-115, `polydd` lines 117-126 and `polyddd` lines 128-137; `as_log1p_refine` is lines 398-493. The C's out-pointers are returned tuples. Every floating-point operation of `as_log1p_refine` is rounded in the mode `R`, as the C's are under `fesetround` (the helpers of `src/rounding/dd.rs`, `round_product`, `round_fma` and `round_sum`); the tiny argument (lines 405-406) is `super::tiny`.

//! The accurate path of `log1p`: double-double arithmetic and the
//! quadripartite tables, every operation rounded in the mode, as the C's under
//! `fesetround`. The sign of a tail a hundred bits below the result decides a
//! result that lies that close to a double, and round-to-nearest arithmetic and
//! the C's directed arithmetic need not agree on it.

use super::refine_tables::LN;
use super::tables::RT;
use super::tiny;
use crate::b;
use crate::round_ties_even;
use crate::rounding::dd::{add, fastsum, fasttwosum, mul, muldd, polydd, sub, sum, twosum};
use crate::rounding::{Rounding, round_fma, round_product, round_sum};

/// `mulddd`: the product of a double and a double-double, in the mode.
#[inline(always)]
fn mulddd<R: Rounding>(x: f64, ch: f64, cl: f64) -> (f64, f64) {
    let ahhh = mul::<R>(ch, x);
    (
        ahhh,
        add::<R>(mul::<R>(cl, x), round_fma::<R>(ch, x, -ahhh)),
    )
}

/// `polyddd`: a polynomial of double-double coefficients at a double, from the
/// tail `l` of its leading coefficient, in the mode.
#[inline(always)]
fn polyddd<R: Rounding>(x: f64, c: &[[f64; 2]], l: f64) -> (f64, f64) {
    let mut i = c.len() - 1;
    let (mut ch, l) = fasttwosum::<R>(c[i][0], l);
    let mut cl = add::<R>(c[i][1], l);
    while i > 0 {
        i -= 1;
        (ch, cl) = mulddd::<R>(x, ch, cl);
        (ch, cl) = fastsum::<R>(c[i][0], c[i][1], ch, cl);
    }
    (ch, cl)
}

/// `as_log1p_refine`: log(1+`x`) to about 100 bits, rounded in the mode `R`,
/// given `a`, an approximation of it (the fast path's lower bound).
#[inline(never)]
pub(super) fn as_log1p_refine<R: Rounding>(x: f64, a: f64) -> f64 {
    let ax = x.to_bits() << 1;
    if ax < 0x7940000000000000 {
        if ax == 0 {
            return x;
        }
        return tiny::<R>(x);
    }
    let (high, low) = refine_pair::<R>(x, a);
    round_sum::<R>(high, low)
}

/// The pair `ln22 + ln21` that `as_log1p_refine` ends with, before its last
/// sum, for `x` with |x| >= 2^-53: log(1+`x`) to about 100 bits, each operation
/// rounded in the mode `R`.
#[inline(always)]
pub(super) fn refine_pair<R: Rounding>(x: f64, a: f64) -> (f64, f64) {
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
        let mut x2h = mul::<R>(x, x);
        let mut x2l = round_fma::<R>(x, x, -x2h);
        let (x3h, x3l) = mulddd::<R>(x, x2h, x2l);
        let sl = mul::<R>(
            x,
            add::<R>(
                add::<R>(CZL[0], mul::<R>(x, CZL[1])),
                mul::<R>(x2h, add::<R>(CZL[2], mul::<R>(x, CZL[3]))),
            ),
        );
        let (sh, sl) = polyddd::<R>(x, &CZ, sl);
        let (sh, sl) = muldd::<R>(sh, sl, x3h, x3l);
        x2h *= -0.5; // exact
        x2l *= -0.5;
        ln22 = x;
        (ln21, ln20) = fastsum::<R>(x2h, x2l, sh, sl);
    } else {
        let j = round_ties_even(round_product::<R>(a, b(0x40f71547652b82fe))) as i64; // 0x1.71547652b82fep+16
        let i = j + 34952;
        let j1 = ((i >> 12) & 0xf) as usize;
        let j2 = ((i >> 8) & 0xf) as usize;
        let j3 = ((i >> 4) & 0xf) as usize;
        let j4 = (i & 0xf) as usize;
        let je = i >> 16;
        let l = |k: usize| {
            add::<R>(
                add::<R>(LN[0][j1][k], LN[1][j2][k]),
                add::<R>(LN[2][j3][k], LN[3][j4][k]),
            )
        };
        let l = [l(0), l(1), l(2)];

        let mut t: f64;
        let mut dt: u64;
        if (ix as i64) < 0x4690000000000000 && ix < 0xbfe0000000000000 {
            let (tf, dtf) = twosum::<R>(1.0, x);
            t = tf;
            dt = dtf.to_bits();
            if dt << 1 == 0 {
                dt = 0;
            }
        } else {
            t = if (ix as i64) >= 0x4690000000000000 {
                x
            } else {
                add::<R>(1.0, x)
            };
            dt = 0;
        }
        t = f64::from_bits(t.to_bits().wrapping_sub((je as u64) << 52));

        let t12 = mul::<R>(RT[0][j1], RT[1][j2]);
        let t34 = mul::<R>(RT[2][j3], RT[3][j4]);
        let th = mul::<R>(t12, t34);
        let tl = round_fma::<R>(t12, t34, -th);
        let dh = mul::<R>(th, t);
        let dl = round_fma::<R>(th, t, -dh);
        let sh = mul::<R>(tl, t);
        let sl = round_fma::<R>(tl, t, -sh);
        let (xh, xl) = fasttwosum::<R>(sub::<R>(dh, 1.0), dl);
        let (mut xh, mut xl) = fastsum::<R>(xh, xl, sh, sl);
        if dt != 0 {
            dt = dt.wrapping_sub((je as u64) << 52);
            let dtf = f64::from_bits(dt);
            let ddh = mul::<R>(th, dtf);
            let ddl = add::<R>(round_fma::<R>(th, dtf, -ddh), mul::<R>(tl, dtf));
            (xh, xl) = fastsum::<R>(xh, xl, ddh, ddl);
        }
        let sl = mul::<R>(
            xh,
            add::<R>(
                add::<R>(CL[0], mul::<R>(xh, CL[1])),
                mul::<R>(mul::<R>(xh, xh), add::<R>(CL[2], mul::<R>(xh, CL[3]))),
            ),
        );
        let (sh, sl) = polydd::<R>(xh, xl, &CY, sl);
        let (sh, sl) = muldd::<R>(xh, xl, sh, sl);
        if je != 0 {
            let jf = je as f64;
            ln22 = mul::<R>(b(0x3fe62e42fefa4000), jf); // 0x1.62e42fefa4p-1*je
            ln21 = mul::<R>(b(0xbd48432a1b0e2800), jf); // -0x1.8432a1b0e28p-43*je
            ln20 = mul::<R>(b(0x3a8cc01f97b57a08), jf); // 0x1.cc01f97b57a08p-87*je
            ln22 = add::<R>(ln22, l[2]);
            (ln21, ln20) = fastsum::<R>(ln21, ln20, l[1], l[0]);
        } else {
            ln22 = l[2];
            ln21 = l[1];
            ln20 = l[0];
        }
        (ln21, ln20) = sum::<R>(ln21, ln20, sh, sl);
    }
    (ln22, ln21) = fasttwosum::<R>(ln22, ln21);
    (ln21, ln20) = fasttwosum::<R>(ln21, ln20);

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
    (ln22, ln21)
}

#[cfg(test)]
mod tests;
