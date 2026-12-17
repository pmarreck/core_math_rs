// Correctly-rounded arctangent of binary64 value.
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
// ExNative translated this file into Rust from src/binary64/atan/atan.c of
// CORE-MATH at the pinned revision 4531625f19bbc37c122cb3a6d3084c00db98a70a.
// Rounding modes: every operation of the accurate path is rounded in the mode `R`, as the C's under `fesetround` (the helpers `fasttwosum`, `adddd`, `muldd_acc` and `polydd` below are lines 43-72 of the C with each operation a helper of rounding.rs and rounding/dd.rs), and the sums of the table of exceptions `db` (line 218) and the last sum (line 228) are `round_sum`.

//! The accurate path of `cr_atan`.

use super::tables::A;
use crate::b;
use crate::rounding::dd::{add, mul, sub};
use crate::rounding::{Rounding, round_div, round_fma, round_sum};

/// `fasttwosum` of CORE-MATH: the sum and its rounding error, for |x| >= |y|.
#[inline(always)]
fn fasttwosum<R: Rounding>(x: f64, y: f64) -> (f64, f64) {
    let s = add::<R>(x, y);
    let z = sub::<R>(s, x);
    (s, sub::<R>(y, z))
}

/// `adddd` of CORE-MATH: the sum of two double-doubles.
#[inline(always)]
fn adddd<R: Rounding>(xh: f64, xl: f64, ch: f64, cl: f64) -> (f64, f64) {
    let s = add::<R>(xh, ch);
    let d = sub::<R>(s, xh);
    let high = add::<R>(sub::<R>(ch, d), add::<R>(xh, sub::<R>(d, s)));
    (s, add::<R>(high, add::<R>(xl, cl)))
}

/// `muldd_acc` of CORE-MATH: the product of two double-doubles.
#[inline(always)]
fn muldd_acc<R: Rounding>(xh: f64, xl: f64, ch: f64, cl: f64) -> (f64, f64) {
    let ahlh = mul::<R>(ch, xl);
    let alhh = mul::<R>(cl, xh);
    let ahhh = mul::<R>(ch, xh);
    let mut ahhl = round_fma::<R>(ch, xh, -ahhh);
    ahhl = add::<R>(ahhl, add::<R>(alhh, ahlh));
    fasttwosum::<R>(ahhh, ahhl)
}

/// `polydd` of CORE-MATH: a double-double polynomial in a double-double
/// argument, whose last coefficient is added to `l` (the C's `*l`).
#[inline(always)]
fn polydd<R: Rounding>(xh: f64, xl: f64, c: &[[f64; 2]], l: f64) -> (f64, f64) {
    let mut i = c.len() - 1;
    let mut ch = add::<R>(c[i][0], l);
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

/// Pairs of an input and the results that the accurate path gets wrong.
// BEGIN GENERATED DB from atan/atan.c db (tools/tables)
const DB: [[f64; 3]; 12] = [
    [
        b(0x3f80dc89a3b55010),
        b(0x3f80dc70ac228717),
        b(0x3c20000000000000),
    ],
    [
        b(0x3f7e3fb41d2d2260),
        b(0x3f7e3f9013a852f8),
        b(0x3c10000000000000),
    ],
    [
        b(0x3fe7ba49f739829f),
        b(0x3fe46ac372243536),
        b(0x3920000000000000),
    ],
    [
        b(0x3fca933fe176b375),
        b(0x3fca33f32ac5ceb5),
        b(0xb8f0000000000000),
    ],
    [
        b(0x3f7bb04a79820063),
        b(0x3f7bb02ed5c5e956),
        b(0xb8c0000000000000),
    ],
    [
        b(0x3f7cd30a9499618b),
        b(0x3f7cd2eb65f92a46),
        b(0xb8f0000000000000),
    ],
    [
        b(0x3f8f44aa37b8e66b),
        b(0x3f8f440b04187c87),
        b(0xb8f0000000000000),
    ],
    [
        b(0x3f7fd2ac95e57ef9),
        b(0x3f7fd2829febc03a),
        b(0xb8f0000000000000),
    ],
    [
        b(0x3f96419079bbf601),
        b(0x3f9640aade8f5427),
        b(0x38d0000000000000),
    ],
    [
        b(0x3fe7ba49f739829f),
        b(0x3fe46ac372243536),
        b(0x3910000000000000),
    ],
    [
        b(0x3fcd768804487b07),
        b(0x3fccf5676f373ec1),
        b(0xb910000000000000),
    ],
    [
        b(0x3f7bb04a79820063),
        b(0x3f7bb02ed5c5e956),
        b(0xb8c0000000000000),
    ],
];
// END GENERATED DB

/// This routine might be called for 0x1p-27 <= |x|;
/// `a` is the approximation of atan(x) from the fast path
/// thus 0x1p-27 <= |a| <= pi/2
/// (`as_atan_refine2` of CORE-MATH).
pub(super) fn as_atan_refine2<R: Rounding>(x: f64, a: f64) -> f64 {
    // BEGIN GENERATED CH from atan/atan.c ch (tools/tables)
    const CH: [[f64; 2]; 3] = [
        [b(0xbfd5555555555555), b(0xbc75555555555555)],
        [b(0x3fc999999999999a), b(0xbc6999999999bcb8)],
        [b(0xbfc2492492492492), b(0xbc6249242093c016)],
    ];
    // END GENERATED CH
    // BEGIN GENERATED CL from atan/atan.c cl (tools/tables)
    const CL: [f64; 4] = [
        b(0x3fbc71c71c71c71c),
        b(0xbfb745d1745d1265),
        b(0x3fb3b13b115bcbc4),
        b(0xbfb1107c41ad3253),
    ];
    // END GENERATED CL
    let phi = add::<R>(mul::<R>(a.abs(), b(0x40545f306dc9c883)), 256.5).to_bits();
    // 256.5 < phi < 384.5; 0 <= i <= 128
    let i = ((phi >> (52 - 8)) & 0xff) as usize;
    let (h, hl) = if i == 128 {
        let h = round_div::<R>(-1.0, x);
        (h, mul::<R>(round_fma::<R>(h, x, 1.0), h))
    } else {
        let ta = A[i][0].copysign(x);
        let zta = mul::<R>(x, ta);
        let ztal = round_fma::<R>(x, ta, -zta);
        let zmta = sub::<R>(x, ta);
        let v = add::<R>(1.0, zta);
        let d = sub::<R>(1.0, v);
        let ev = add::<R>(
            sub::<R>(add::<R>(d, zta), sub::<R>(add::<R>(d, v), 1.0)),
            ztal,
        );
        let r = round_div::<R>(1.0, v);
        let rl = mul::<R>(sub::<R>(round_fma::<R>(r, -v, 1.0), mul::<R>(ev, r)), r);
        let h = mul::<R>(r, zmta);
        (h, add::<R>(round_fma::<R>(r, zmta, -h), mul::<R>(rl, zmta)))
    };
    let (h2, h2l) = muldd_acc::<R>(h, hl, h, hl);
    let h4 = mul::<R>(h2, h2);
    let (h3, h3l) = muldd_acc::<R>(h, hl, h2, h2l);
    let low = add::<R>(CL[0], mul::<R>(h2, CL[1]));
    let high = mul::<R>(h4, add::<R>(CL[2], mul::<R>(h2, CL[3])));
    let fl = mul::<R>(h2, add::<R>(low, high));
    let (f, fl) = polydd::<R>(h2, h2l, &CH, fl);
    let (f, fl) = muldd_acc::<R>(h3, h3l, f, fl);
    let ah;
    let mut al;
    let mut at;
    if i == 0 {
        ah = h;
        al = f;
        at = fl;
    } else {
        let mut df = 0.0;
        if i < 128 {
            df = 1.0f64.copysign(x) * A[i][1];
        }
        let id = (i as f64).copysign(x);
        ah = mul::<R>(b(0x3f8921fb54442d00), id);
        al = mul::<R>(b(0x3c88469898cc5180), id);
        at = mul::<R>(b(0xb97fc8f8cbb5bf80), id);
        (al, at) = adddd::<R>(al, at, df, 0.0);
        (al, at) = adddd::<R>(al, at, h, hl);
        (al, at) = adddd::<R>(al, at, f, fl);
    }
    let (v0, v2) = fasttwosum::<R>(ah, al);
    let (mut v1, v2) = fasttwosum::<R>(v2, at);
    let ax = x.abs();
    let t0 = v0.to_bits();
    let mut t1 = v1.to_bits();
    if (t1.wrapping_add(1) & (!0u64 >> 12)) <= 2
        || ((t0 >> 52) & 0x7ff).wrapping_sub((t1 >> 52) & 0x7ff) > 103
    {
        for entry in &DB {
            if ax == entry[0] {
                // The product by plus or minus one is exact.
                return round_sum::<R>(entry[1].copysign(x), 1.0f64.copysign(x) * entry[2]);
            }
        }
        if t1 & (!0u64 >> 12) == 0 {
            let w = v2.to_bits();
            if (w ^ t1) >> 63 != 0 {
                t1 = t1.wrapping_sub(1);
            } else {
                t1 = t1.wrapping_add(1);
            }
            v1 = f64::from_bits(t1);
        }
    }
    round_sum::<R>(v1, v0)
}
