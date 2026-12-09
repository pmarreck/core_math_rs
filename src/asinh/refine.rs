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
// Source map: `as_asinh_zero` is asinh.c lines 85-113, `as_asinh_database` is lines 286-339 and `as_asinh_refine` is lines 341-489.

//! The accurate paths of `cr_asinh`.

use super::log_tables::LL;
use super::refine_tables::{DB, T1, T2, T3, T4};
use super::{adddd, fasttwosum, muldd_acc, mulddd, polydd};
use crate::b;
use crate::fma::fma;

/// `as_asinh_zero` of CORE-MATH: asinh(x) for |x| < 0x1.bp-4, from x and
/// x*x as a double-double.
pub(super) fn as_asinh_zero(x: f64, x2h: f64, x2l: f64) -> f64 {
    // BEGIN GENERATED CH from asinh/asinh.c ch (tools/tables)
    const CH: [[f64; 2]; 12] = [
        [b(0xbfc5555555555555), b(0xbc65555555555555)],
        [b(0x3fb3333333333333), b(0x3c499999999949df)],
        [b(0xbfa6db6db6db6db7), b(0x3c32492496091b0c)],
        [b(0x3f9f1c71c71c71c7), b(0x3c1c71a35cfa0671)],
        [b(0xbf96e8ba2e8ba2e9), b(0x3c317f937248cf81)],
        [b(0x3f91c4ec4ec4ec4f), b(0xbc374e3c1dfd4c3d)],
        [b(0xbf8c999999999977), b(0xbc238e7a467ecc55)],
        [b(0x3f87a87878786c7e), b(0x3c2a83c7bace55eb)],
        [b(0xbf83fde50d764083), b(0xbc2d024df7fa0542)],
        [b(0x3f812ef3ceae4d12), b(0xbc2ba9c13deb261f)],
        [b(0xbf7df3bd104aa267), b(0xbc1546da9bc5b32a)],
        [b(0x3f7a685fc5de7a04), b(0x3c140d284a1d67f9)],
    ];
    // END GENERATED CH
    // BEGIN GENERATED CL from asinh/asinh.c cl (tools/tables)
    const CL: [f64; 5] = [
        b(0xbf77828d553ec800),
        b(0x3f751712f7bee368),
        b(0xbf72e6d98527bcc6),
        b(0x3f70095da47b392c),
        b(0xbf63b92d6368192c),
    ];
    // END GENERATED CL
    let mut y2 = x2h * (CL[0] + x2h * (CL[1] + x2h * (CL[2] + x2h * (CL[3] + x2h * (CL[4])))));
    let mut y1;
    (y1, y2) = polydd(x2h, x2l, &CH, y2);

    (y1, y2) = muldd_acc(y1, y2, x2h, x2l);
    (y1, y2) = mulddd(y1, y2, x);
    let y0;
    (y0, y1) = fasttwosum(x, y1);
    (y1, y2) = fasttwosum(y1, y2);

    let mut t = y1.to_bits();
    if t & (!0u64 >> 12) == 0 {
        let w = y2.to_bits();
        if (w ^ t) >> 63 != 0 {
            t = t.wrapping_sub(1);
        } else {
            t = t.wrapping_add(1);
        }
        y1 = f64::from_bits(t);
    }
    y0 + y1
}

/// `as_asinh_database` of CORE-MATH: the exceptional cases, by binary search;
/// `f` is returned for any other argument.
fn as_asinh_database(x: f64, mut f: f64) -> f64 {
    let ax = x.abs();
    let mut a: i32 = 0;
    let mut hi: i32 = DB.len() as i32 - 1;
    let mut m = (a + hi) / 2;
    while a <= hi {
        // binary search
        let entry = &DB[m as usize];
        if entry[0] < ax {
            a = m + 1;
        } else if entry[0] == ax {
            let sgn = 1.0f64.copysign(x);
            f = sgn * entry[1] + sgn * entry[2];
            break;
        } else {
            hi = m - 1;
        }
        m = (a + hi) / 2;
    }
    f
}

/// `as_asinh_refine` of CORE-MATH: the accurate path, from `zh + zl`
/// (|x| + sqrt(x^2 + 1), or an approximation of it for large |x|) and an
/// approximation `a` of its logarithm.
pub(super) fn as_asinh_refine(x: f64, zh: f64, zl: f64, a: f64) -> f64 {
    // BEGIN GENERATED CH#2 from asinh/asinh.c ch (tools/tables)
    const CH: [[f64; 2]; 3] = [
        [b(0x3fe0000000000000), b(0x39024b67ee516e3b)],
        [b(0xbfd0000000000000), b(0xb91932ce43199a8d)],
        [b(0x3fc5555555555555), b(0x3c655540c15cf91f)],
    ];
    // END GENERATED CH#2
    // BEGIN GENERATED CL#2 from asinh/asinh.c cl (tools/tables)
    const CL: [f64; 3] = [
        b(0xbfc0000000000000),
        b(0x3fb9999999a0754f),
        b(0xbfb55555555c3157),
    ];
    // END GENERATED CL#2
    let zbits = zh.to_bits();
    let ex = (zbits >> 52) as i32;
    let e = ex - 0x3ff + i32::from(zl == 0.0);
    let mut t = zbits & (!0u64 >> 12);
    t |= 0x3ff_u64 << 52;
    let ed = f64::from(e);
    let v = (a - ed + b(0x3ff0000800000000)).to_bits();
    let i = (v - (0x3ff_u64 << 52)) >> (52 - 16);
    let i1 = ((i >> 12) & 0x1f) as usize;
    let i2 = ((i >> 8) & 0xf) as usize;
    let i3 = ((i >> 4) & 0xf) as usize;
    let i4 = (i & 0xf) as usize;
    const L20: f64 = b(0x3fd62e42fefa3800);
    const L21: f64 = b(0x3d1ef35793c76800);
    const L22: f64 = -b(0x3a49ff0342542fc3);
    let el2 = L22 * ed;
    let el1 = L21 * ed;
    let el0 = L20 * ed;
    let mut l = [0.0f64; 3];
    l[0] = LL[0][i1][0] + LL[1][i2][0] + (LL[2][i3][0] + LL[3][i4][0]);
    l[1] = LL[0][i1][1] + LL[1][i2][1] + (LL[2][i3][1] + LL[3][i4][1]);
    l[2] = LL[0][i1][2] + LL[1][i2][2] + (LL[2][i3][2] + LL[3][i4][2]);
    l[0] += el0;
    let t12 = T1[i1] * T2[i2];
    let t34 = T3[i3] * T4[i4];
    let th = t12 * t34;
    let tl = fma(t12, t34, -th);
    let tf = f64::from_bits(t);
    let dh = th * tf;
    let dl = fma(th, tf, -dh);
    let mut sh = tl * tf;
    let mut sl = fma(tl, tf, -sh);
    let (mut xh, mut xl) = fasttwosum(dh - 1.0, dl);
    if zl != 0.0 {
        // t.f = zl; t.u -= (int64_t)e<<52;
        let tf = f64::from_bits(zl.to_bits().wrapping_sub((i64::from(e) << 52) as u64));
        xl += th * tf;
    }
    (xh, xl) = adddd(xh, xl, sh, sl);
    sl = xh * (CL[0] + xh * (CL[1] + xh * CL[2]));
    (sh, sl) = polydd(xh, xl, &CH, sl);
    (sh, sl) = muldd_acc(xh, xl, sh, sl);
    (sh, sl) = adddd(sh, sl, el1, el2);
    (sh, sl) = adddd(sh, sl, l[1], l[2]);
    let (mut v0, v2) = fasttwosum(l[0], sh);
    let (mut v1, mut v2) = fasttwosum(v2, sl);
    (v0, v1) = fasttwosum(v0, v1);
    (v1, v2) = fasttwosum(v1, v2);
    v0 *= 2.0f64.copysign(x);
    v1 *= 2.0f64.copysign(x);
    v2 *= 2.0f64.copysign(x);
    let mut t = v1.to_bits();
    if t & (!0u64 >> 12) == 0 {
        let w = v2.to_bits();
        if (w ^ t) >> 63 != 0 {
            t = t.wrapping_sub(1);
        } else {
            t = t.wrapping_add(1);
        }
        v1 = f64::from_bits(t);
    }
    let t0 = v0.to_bits();
    let er = t.wrapping_add(41) & (!0u64 >> 12);
    let de = ((t0 >> 52) & 0x7ff).wrapping_sub((t >> 52) & 0x7ff);
    let res = v0 + v1;
    if de > 99 || er < 80 {
        return as_asinh_database(x, res);
    }
    res
}
