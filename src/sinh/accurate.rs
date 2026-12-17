// Correctly rounded hyperbolic sine for binary64 values.
//
// Copyright (c) 2023-2026 Alexei Sibidanov and Paul Zimmermann.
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
// ExNative translated this file into Rust from src/binary64/sinh/sinh.c of CORE-MATH at the pinned revision 4531625f19bbc37c122cb3a6d3084c00db98a70a.
// Source map: `muldd` is sinh.c lines 56-60, `mulddd` lines 62-66, `polydd` lines 68-80, `as_exp_accurate` lines 82-98, `as_sinh_zero` is lines 100-122 and `as_sinh_database` is lines 124-191. Rounding modes: every operation of the accurate paths and the database sum are `round_sum` or `round_product`, so that they round as the C does under `fesetround`.

//! The accurate paths of `cr_sinh`.

use super::accurate_tables::DB;
use crate::b;
use crate::exp_family::fasttwosum;
use crate::fma::fma;
use crate::rounding::{Rounding, round_product, round_sum};

/// `muldd` of CORE-MATH: the product of two double-doubles, each operation
/// rounded in the mode `R`.
///
/// The fused multiply-add of `ch`, `xh` and `-h` is the error of the product
/// `h` rounded in the mode, so it is exact in every mode and is the same
/// fused multiply-add.
#[inline(always)]
pub(super) fn muldd<R: Rounding>(xh: f64, xl: f64, ch: f64, cl: f64) -> (f64, f64) {
    let h = round_product::<R>(xh, ch);
    let l = round_sum::<R>(
        round_sum::<R>(fma(xh, ch, -h), round_product::<R>(xh, cl)),
        round_product::<R>(xl, ch),
    );
    (h, l)
}

/// `polydd` of CORE-MATH; `l` is the C's `*l` on entry, and the second result
/// is its value on return.
#[inline(always)]
pub(super) fn polydd<R: Rounding>(xh: f64, xl: f64, c: &[[f64; 2]], l: f64) -> (f64, f64) {
    let mut i = c.len() - 1;
    let (mut ch, mut cl) = fasttwosum::<R>(c[i][0], l);
    cl = round_sum::<R>(cl, c[i][1]);
    while i > 0 {
        i -= 1;
        (ch, cl) = muldd::<R>(xh, xl, ch, cl);
        let e;
        (ch, e) = fasttwosum::<R>(c[i][0], ch);
        cl = round_sum::<R>(round_sum::<R>(cl, c[i][1]), e);
    }
    (ch, cl)
}

/// `as_exp_accurate` of CORE-MATH: exp(x) as a double-double, where x =
/// t*log(2)/2^12 + dx and `th + tl` is the caller's approximation of
/// 2^(t/2^12); every operation rounded in the mode `R`.
pub(super) fn as_exp_accurate<R: Rounding>(x: f64, t: f64, th: f64, tl: f64) -> (f64, f64) {
    // BEGIN GENERATED CH from sinh/sinh.c ch (tools/tables)
    const CH: [[f64; 2]; 3] = [
        [b(0x3ff0000000000000), b(0x3a16c16bd194535d)],
        [b(0x3fe0000000000000), b(0xba28259d904fd34f)],
        [b(0x3fc5555555555555), b(0x3c653e93e9f26e62)],
    ];
    // END GENERATED CH
    const L2H: f64 = b(0x3f262e42ff000000);
    const L2L: f64 = b(0x3d0718432a1b0e26);
    const L2LL: f64 = b(0x3999ff0342542fc3);
    // l2h has 29 bits and |t| < 2^23, so l2h*t is exact in every mode.
    let dx = round_sum::<R>(x, -(L2H * t));
    let dxl = round_product::<R>(L2L, t);
    let dxll = round_sum::<R>(round_product::<R>(L2LL, t), fma(L2L, t, -dxl));
    let dxh = round_sum::<R>(dx, dxl);
    let dxl = round_sum::<R>(round_sum::<R>(round_sum::<R>(dx, -dxh), dxl), dxll);
    let inner = round_sum::<R>(
        b(0x3f811111113e93e9),
        round_product::<R>(dxh, b(0x3f56c16c169400a7)),
    );
    let inner = round_sum::<R>(b(0x3fa5555555555555), round_product::<R>(dxh, inner));
    let fl = round_product::<R>(dxh, inner);
    let (fh, fl) = polydd::<R>(dxh, dxl, &CH, fl);
    let (fh, fl) = muldd::<R>(dxh, dxl, fh, fl);
    let (fh, fl) = muldd::<R>(th, tl, fh, fl);
    let zh = round_sum::<R>(th, fh);
    let zl = round_sum::<R>(round_sum::<R>(th, -zh), fh);
    let uh = round_sum::<R>(zh, tl);
    let ul = round_sum::<R>(round_sum::<R>(round_sum::<R>(zh, -uh), tl), zl);
    let vh = round_sum::<R>(uh, fl);
    let vl = round_sum::<R>(round_sum::<R>(round_sum::<R>(uh, -vh), fl), ul);
    (vh, vl)
}

/// `mulddd` of CORE-MATH: the product of a double-double and a double, each
/// operation rounded in the mode `R` (the fused multiply-add is the error of
/// the product `h`, exact in every mode).
fn mulddd<R: Rounding>(xh: f64, xl: f64, ch: f64) -> (f64, f64) {
    let h = round_product::<R>(xh, ch);
    (
        h,
        round_sum::<R>(fma(xh, ch, -h), round_product::<R>(xl, ch)),
    )
}

/// `as_sinh_zero` of CORE-MATH: sinh(x) for |x| < 1/4, every operation
/// rounded in the mode `R`.
pub(super) fn as_sinh_zero<R: Rounding>(x: f64) -> f64 {
    // BEGIN GENERATED CH#2 from sinh/sinh.c ch (tools/tables)
    const CH: [[f64; 2]; 5] = [
        [b(0x3fc5555555555555), b(0x3c6555555555552f)],
        [b(0x3f81111111111111), b(0x3c011111115cf00d)],
        [b(0x3f2a01a01a01a01a), b(0x3b6a0011c925b85c)],
        [b(0x3ec71de3a556c734), b(0xbb6b4e2835532bcd)],
        [b(0x3e5ae64567f54482), b(0xbaedefcf17a6ab79)],
    ];
    // END GENERATED CH#2
    let x2 = round_product::<R>(x, x);
    // The error of the product x2, exact in every mode.
    let x2l = fma(x, x, -x2);
    let tail = round_sum::<R>(
        b(0x3d6ae7f36beea815),
        round_product::<R>(x2, b(0x3ce95785063cd974)),
    );
    let tail = round_sum::<R>(b(0x3de6124613aef206), round_product::<R>(x2, tail));
    let mut y2 = round_product::<R>(x2, tail);
    let mut y1;
    (y1, y2) = polydd::<R>(x2, x2l, &CH, y2);
    (y1, y2) = mulddd::<R>(y1, y2, x);
    (y1, y2) = muldd::<R>(y1, y2, x2, x2l);
    let y0;
    (y0, y1) = fasttwosum::<R>(x, y1);
    (y1, y2) = fasttwosum::<R>(y1, y2);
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

/// `as_sinh_database` of CORE-MATH: the exceptional cases, by binary search;
/// `f` is returned for any other argument. The sum of the two parts of an
/// entry, with the sign of `x`, is rounded in the mode `R`.
pub(super) fn as_sinh_database<R: Rounding>(x: f64, mut f: f64) -> f64 {
    let mut a: i32 = 0;
    let mut hi: i32 = DB.len() as i32 - 1;
    let mut m = (a + hi) / 2;
    let ax = x.abs();
    while a <= hi {
        let entry = &DB[m as usize];
        if entry[0] < ax {
            a = m + 1;
        } else if entry[0] == ax {
            f = round_sum::<R>(1.0f64.copysign(x) * entry[1], 1.0f64.copysign(x) * entry[2]);
            break;
        } else {
            hi = m - 1;
        }
        m = (a + hi) / 2;
    }
    f
}
