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
// Source map: `as_atanh_zero` is atanh.c lines 114-158, `as_atanh_database` is lines 318-336 and `as_atanh_refine` is lines 338-483.

//! The accurate paths of `cr_atanh`.

use super::exact::{adddd, horner, muldd_acc, mulddd, polydd};
use super::refine_tables::{DB, LL, T1, T2, T3, T4};
use crate::b;
use crate::rounding::dd::{add, fasttwosum, mul, sub};
use crate::rounding::round_fma;
use crate::rounding::{Rounding, round_sum};

/// `as_atanh_zero` of CORE-MATH: atanh(x) for |x| < 1/4. The arithmetic is
/// round-to-nearest, as in `as_atanh_refine`; the mode `R` decides only the
/// last sum.
pub(super) fn as_atanh_zero<R: Rounding>(x: f64) -> f64 {
    // BEGIN GENERATED CH from atanh/atanh.c ch (tools/tables)
    const CH: [[f64; 2]; 13] = [
        [b(0x3fd5555555555555), b(0x3c75555555555555)], // degree 3
        [b(0x3fc999999999999a), b(0xbc6999999999611c)], // degree 5
        [b(0x3fc2492492492492), b(0x3c62492490f76b25)], // degree 7
        [b(0x3fbc71c71c71c71c), b(0x3c5c71cd5c38a112)], // degree 9
        [b(0x3fb745d1745d1746), b(0xbc47556c4165f4ca)], // degree 11
        [b(0x3fb3b13b13b13b14), b(0xbc4b893c3b36052e)], // degree 13
        [b(0x3fb1111111111105), b(0x3c44e1afd723ed1f)], // degree 15
        [b(0x3fae1e1e1e1e2678), b(0xbc4f86ea96fb1435)], // degree 17
        [b(0x3faaf286bc9f90cc), b(0x3c31e51a6e54fde9)], // degree 19
        [b(0x3fa8618618c779b6), b(0xbc2ab913de95c3bf)], // degree 21
        [b(0x3fa642c84aa383eb), b(0x3c4632e747641b12)], // degree 23
        [b(0x3fa47ae2d205013c), b(0xbc30c9617e7bcff2)], // degree 25
        [b(0x3fa2f664d60473f9), b(0x3c23adb3e2b7f35e)],
    ];
    // END GENERATED CH
    // BEGIN GENERATED CL from atanh/atanh.c cl (tools/tables)
    const CL: [f64; 5] = [
        b(0x3fa1a9a91fd692af), // degree 29
        b(0x3fa06dfbb35e7f44), // degree 31
        b(0x3fa037bed4d7588f), // degree 33
        b(0x3f95aca6d6d720d6), // degree 35
        b(0x3fa99ea5700d53a5),
    ];
    // END GENERATED CL

    let x2 = mul::<R>(x, x);
    let x2l = round_fma::<R>(x, x, -x2);
    let mut y2 = mul::<R>(x2, horner::<R>(x2, &CL));
    let mut y1;
    (y1, y2) = polydd::<R>(x2, x2l, &CH, y2);
    (y1, y2) = mulddd::<R>(y1, y2, x);
    (y1, y2) = muldd_acc::<R>(x2, x2l, y1, y2);
    let y0;
    (y0, y1) = fasttwosum::<R>(x, y1);
    (y1, y2) = fasttwosum::<R>(y1, y2);
    // We have 22 failures (only for RNDN, 11 up to sign) if we disable this
    // check, all with 53 or 54 identical bits after the round bit.
    // For example x=0x1.cc7092205cfafp-10 we have y0=0x1.cc70b12857108p-10
    // and y1=-0x1p-63.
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
    round_sum::<R>(y0, y1)
}

/// `as_atanh_database` of CORE-MATH: the exceptional cases, by binary search;
/// `f` is returned for any other argument. The C's `sgn*db[m][1] +
/// sgn*db[m][2]` is rounded in the mode (the products by +-1 are exact).
fn as_atanh_database<R: Rounding>(x: f64, mut f: f64) -> f64 {
    let ax = x.abs();
    let sgn = 1.0f64.copysign(x);
    let mut a: i32 = 0;
    let mut hi: i32 = DB.len() as i32 - 1;
    let mut m = (a + hi) / 2;
    while a <= hi {
        // binary search
        let entry = &DB[m as usize];
        if entry[0] < ax {
            a = m + 1;
        } else if entry[0] == ax {
            f = round_sum::<R>(sgn * entry[1], sgn * entry[2]);
            break;
        } else {
            hi = m - 1;
        }
        m = (a + hi) / 2;
    }
    f
}

/// `as_atanh_refine` of CORE-MATH: the accurate path, from the quotient
/// `zh + zl` of (1+|x|)/(1-|x|) and an approximation `a` of its logarithm. Its
/// arithmetic is round-to-nearest, as the error analysis of the C is; the mode
/// `R` decides the last sum, the exceptional cases' sums included.
pub(super) fn as_atanh_refine<R: Rounding>(x: f64, zh: f64, zl: f64, a: f64) -> f64 {
    // BEGIN GENERATED CH#2 from atanh/atanh.c ch (tools/tables)
    const CH: [[f64; 2]; 3] = [
        [b(0x3fe0000000000000), b(0x39024b67ee516e3b)],
        [b(0xbfd0000000000000), b(0xb91932ce43199a8d)],
        [b(0x3fc5555555555555), b(0x3c655540c15cf91f)],
    ];
    // END GENERATED CH#2
    // BEGIN GENERATED CL#2 from atanh/atanh.c cl (tools/tables)
    const CL: [f64; 3] = [
        b(0xbfc0000000000000),
        b(0x3fb9999999a0754f),
        b(0xbfb55555555c3157),
    ];
    // END GENERATED CL#2
    let zbits = zh.to_bits();
    let ex = (zbits >> 52) as i32;
    let e = ex - 0x3ff;
    let mut t = zbits & (!0u64 >> 12);
    t |= 0x3ff_u64 << 52;
    let ed = f64::from(e);
    let v = add::<R>(sub::<R>(a, ed), b(0x3ff0000800000000)).to_bits();
    let i = (v - (0x3ff_u64 << 52)) >> (52 - 16);
    let i1 = (i >> 12) as usize;
    let i2 = ((i >> 8) & 0xf) as usize;
    let i3 = ((i >> 4) & 0xf) as usize;
    let i4 = (i & 0xf) as usize;
    const L20: f64 = b(0x3fd62e42fefa3a00);
    const L21: f64 = -b(0x3cd0ca86c3898d00);
    const L22: f64 = b(0x397f97b57a079a00);
    let el2 = mul::<R>(L22, ed);
    let el1 = mul::<R>(L21, ed);
    let el0 = mul::<R>(L20, ed);
    // the C's sums, (a + b) + (c + d), each rounded in the mode
    let sum4 = |k: usize| {
        add::<R>(
            add::<R>(LL[0][i1][k], LL[1][i2][k]),
            add::<R>(LL[2][i3][k], LL[3][i4][k]),
        )
    };
    let l = [add::<R>(sum4(0), el0), sum4(1), sum4(2)];
    let t12 = mul::<R>(T1[i1], T2[i2]);
    let t34 = mul::<R>(T3[i3], T4[i4]);
    let th = mul::<R>(t12, t34);
    let tl = round_fma::<R>(t12, t34, -th);
    let tf = f64::from_bits(t);
    let dh = mul::<R>(th, tf);
    let dl = round_fma::<R>(th, tf, -dh);
    let mut sh = mul::<R>(tl, tf);
    let mut sl = round_fma::<R>(tl, tf, -sh);
    let (xh, mut xl) = fasttwosum::<R>(sub::<R>(dh, 1.0), dl);
    // t.f = zl; t.u -= (int64_t)e<<52;
    let tf = f64::from_bits(zl.to_bits().wrapping_sub((i64::from(e) << 52) as u64));
    xl = add::<R>(xl, mul::<R>(th, tf));
    let (xh, xl) = adddd::<R>(xh, xl, sh, sl);
    sl = mul::<R>(xh, horner::<R>(xh, &CL));
    (sh, sl) = polydd::<R>(xh, xl, &CH, sl);
    (sh, sl) = muldd_acc::<R>(xh, xl, sh, sl);
    (sh, sl) = adddd::<R>(sh, sl, el1, el2);
    (sh, sl) = adddd::<R>(sh, sl, l[1], l[2]);
    let (mut v0, v2) = fasttwosum::<R>(l[0], sh);
    // (the C's second fasttwosum also writes v2, which is not read again)
    let (mut v1, _) = fasttwosum::<R>(v2, sl);
    let mut t = v1.to_bits();
    if t & (!0u64 >> 12) == 0 {
        // is v1 a power of 2?
        // we enter here only for 5 values up to sign:
        // 0x1.110e96a6c2d96p-2: 49 identical bits after round bit
        // 0x1.2dbb7b1c91363p-2: 50 identical bits after round bit
        // 0x1.c493dc899e4a5p-2: 50 identical bits after round bit (only with FMA)
        // 0x1.dc3fe1b524821p-2: 49 identical bits after round bit (only without FMA)
        // 0x1.64279e7c7064bp-1: 50 identical bits after round bit (only without FMA)
        // In all cases v1 and v2 are of same sign, thus we add sign(v1)*ulp(v1) to v1.
        t = t.wrapping_add(1);
        v1 = f64::from_bits(t);
    }
    let t0 = v0.to_bits();
    let er = t.wrapping_add(1) & (!0u64 >> 12);
    let de = ((t0 >> 52) & 0x7ff).wrapping_sub((t >> 52) & 0x7ff);
    v0 *= 1.0f64.copysign(x);
    v1 *= 1.0f64.copysign(x);
    let res = round_sum::<R>(v0, v1);
    if de > 104 || er < 3 {
        return as_atanh_database::<R>(x, res);
    }
    res
}
