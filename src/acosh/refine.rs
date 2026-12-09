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
// Source map: `as_acosh_one` is acosh.c lines 112-131, `as_acosh_database` is lines 302-326 and `as_acosh_refine` is lines 329-523.

//! The accurate paths of `cr_acosh`.

use super::refine_tables::{DB, LL, T1, T2, T3, T4};
use super::{adddd, fasttwosum, muldd_acc, mulddd, polydd};
use crate::b;
use crate::fma::fma;

/// `as_acosh_one` of CORE-MATH: acosh(1 + x) for the x below 0x1.1e83e425aee63p+0 - 1,
/// given sqrt(2x) as the double-double `sh + sl`.
pub(super) fn as_acosh_one(x: f64, sh: f64, sl: f64) -> f64 {
    // BEGIN GENERATED CH from acosh/acosh.c ch (tools/tables)
    const CH: [[f64; 2]; 10] = [
        [b(0xbfb5555555555555), b(0xbc55555555554af1)],
        [b(0x3f93333333333333), b(0x3c29999998933f0e)],
        [b(0xbf76db6db6db6db7), b(0x3c024929b16ec6b7)],
        [b(0x3f5f1c71c71c71c7), b(0x3bdc56d45e265e2c)],
        [b(0xbf46e8ba2e8ba2e9), b(0x3be6d50ce7188d3d)],
        [b(0x3f31c4ec4ec4ec43), b(0x3bdc6791d1cf399a)],
        [b(0xbf1c99999999914f), b(0x3bbee0d9408a2e2a)],
        [b(0x3f07a878787648e2), b(0xbba1cea281e08012)],
        [b(0xbef3fde50d0cb4b9), b(0x3b70335101403d9d)],
        [b(0x3ee12ef3bf8a0a74), b(0x3aff9c6b51787043)],
    ];
    // END GENERATED CH

    // BEGIN GENERATED CL from acosh/acosh.c cl (tools/tables)
    const CL: [f64; 6] = [
        b(0xbecdf3b9d1296ea9),
        b(0x3eba681d7d2298eb),
        b(0xbea77ead7b1ca449),
        b(0x3e94edd2ddb3721f),
        b(0xbe81bf173531ee23),
        b(0x3e6613229230e255),
    ];
    // END GENERATED CL

    let mut y2 = x * (CL[0] + x * (CL[1] + x * (CL[2] + x * (CL[3] + x * (CL[4] + x * (CL[5]))))));
    let mut y1;
    (y1, y2) = polydd(x, 0.0, &CH, y2);
    (y1, y2) = mulddd(y1, y2, x);
    let mut y0;
    (y0, y1) = fasttwosum(1.0, y1);
    y1 += y2;
    (y0, y1) = muldd_acc(y0, y1, sh, sl);
    y0 + y1
}

/// `as_acosh_database` of CORE-MATH: the exceptional cases (sorted by
/// increasing value), by binary search; `f` is returned for any other
/// argument.
fn as_acosh_database(x: f64, mut f: f64) -> f64 {
    let mut a: i32 = 0;
    let mut hi: i32 = DB.len() as i32 - 1;
    let mut m = (a + hi) / 2;
    while a <= hi {
        // binary search
        let entry = &DB[m as usize];
        if entry[0] < x {
            a = m + 1;
        } else if entry[0] == x {
            f = entry[1] + entry[2];
            break;
        } else {
            hi = m - 1;
        }
        m = (a + hi) / 2;
    }
    f
}

/// `as_acosh_refine` of CORE-MATH: the accurate path; `a` is an
/// approximation of acosh(x)/log(2).
pub(super) fn as_acosh_refine(x: f64, a: f64) -> f64 {
    // BEGIN GENERATED CH#2 from acosh/acosh.c ch (tools/tables)
    const CH: [[f64; 2]; 3] = [
        [b(0x3fe0000000000000), b(0x39024b67ee516e3b)],
        [b(0xbfd0000000000000), b(0xb91932ce43199a8d)],
        [b(0x3fc5555555555555), b(0x3c655540c15cf91f)],
    ];
    // END GENERATED CH#2
    // BEGIN GENERATED CL#2 from acosh/acosh.c cl (tools/tables)
    const CL: [f64; 3] = [
        b(0xbfc0000000000000),
        b(0x3fb9999999a0754f),
        b(0xbfb55555555c3157),
    ];
    // END GENERATED CL#2
    let xbits = x.to_bits();
    let mut zh;
    let mut zl;
    let mut huge = 0; // exponent adjustment
    if xbits < 0x4190000000000000 {
        // x < 2^26
        let x2h = x * x;
        let x2l = fma(x, x, -x2h);
        let (wh, wl) = fasttwosum(x2h - 1.0, x2l);
        let sh = wh.sqrt();
        let sl = (wl - fma(sh, sh, -wh)) / (2.0 * sh);
        (zh, zl) = fasttwosum(x, sh);
        zl += sl;
        (zh, zl) = fasttwosum(zh, zl);
    } else if xbits < 0x4330000000000000 {
        // x < 2^52
        zh = 2.0 * x;
        zl = -0.5 / x;
    } else {
        // x >= 2^52
        // we don't set zh = 2*x since this will overflow for x > 2^1023,
        // instead we add 1 to e below with zl == 0
        zh = x;
        zl = 0.0;
        huge = 1; // to avoid overflow in zh=2*x
    }
    // zh+zl is a double-double approximation of x+sqrt(x^2-1),
    // or of (x+sqrt(x^2-1))/2 for x >= 2^52
    let zbits = zh.to_bits();
    let ex = (zbits >> 52) as i32;
    let e = ex - 0x3ff + huge; // 0 <= e <= 1024
    let mut t = zbits & (!0u64 >> 12);
    t |= 0x3ff_u64 << 52;
    // now 1 <= t < 2 and x=sqrt(x^2-1) ~ t*2^e
    let ed = f64::from(e);
    let v = (a - ed + b(0x3ff0000800000000)).to_bits();
    // since a ~ log2(x+sqrt(x^2-1)) and x+sqrt(x^2-1) ~ 2^e*t
    // we have a ~ e+log2(t) thus a-e ~ log2(t)
    let i = (v - (0x3ff_u64 << 52)) >> (52 - 16); // i = floor(2^16*(v-1))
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
    // since all LL[.][.][0] are multiples of 2^-40, |LL[0][i1][0]| < 0.347,
    // |LL[1][i2][0]| < 0.021, |LL[2][i3][0]| < 0.002, |LL[3][i4][0]| < 0.001,
    // the sum L[0] is exact and less than 0.371
    l[0] = LL[0][i1][0] + LL[1][i2][0] + (LL[2][i3][0] + LL[3][i4][0]);
    // since all LL[.][.][1] are multiples of 2^-91 and less than 2^-41 in
    // absolute value, the sum L[1] is exact and less than 2^-39
    l[1] = LL[0][i1][1] + LL[1][i2][1] + (LL[2][i3][1] + LL[3][i4][1]);
    // since all  LL[.][.][2] are less than 2^-92, the sum L[2] is less
    // than 2^-90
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
        // t.f = zl; t.u -= (int64_t)e<<52; (divide by 2^e like t was zh/2^e)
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
    v0 *= 2.0;
    v1 *= 2.0;
    v2 *= 2.0;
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
    let er = t.wrapping_add(7) & (!0u64 >> 12);
    let de = ((t0 >> 52) & 0x7ff).wrapping_sub((t >> 52) & 0x7ff);
    let res = v0 + v1;
    if de > 102 || er < 15 {
        return as_acosh_database(x, res);
    }
    res
}
