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
// Source map: `as_exp_accurate` is sinh.c lines 82-98, `as_sinh_zero` is lines 100-122 and `as_sinh_database` is lines 124-191.

//! The accurate paths of `cr_sinh`.

use super::accurate_tables::DB;
use super::{fasttwosum, muldd, mulddd, polydd};
use crate::b;
use crate::fma::fma;

/// `as_exp_accurate` of CORE-MATH: exp(x) as a double-double, where x = t*log(2)/2^12 + dx
/// and `th + tl` is the caller's approximation of 2^(t/2^12).
pub(super) fn as_exp_accurate(x: f64, t: f64, th: f64, tl: f64) -> (f64, f64) {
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
    let dx = x - L2H * t;
    let mut dxl = L2L * t;
    let dxll = L2LL * t + fma(L2L, t, -dxl);
    let dxh = dx + dxl;
    dxl = ((dx - dxh) + dxl) + dxll;
    let mut fl =
        dxh * (b(0x3fa5555555555555) + dxh * (b(0x3f811111113e93e9) + dxh * b(0x3f56c16c169400a7)));
    let mut fh;
    (fh, fl) = polydd(dxh, dxl, &CH, fl);
    (fh, fl) = muldd(dxh, dxl, fh, fl);
    (fh, fl) = muldd(th, tl, fh, fl);
    let zh = th + fh;
    let zl = (th - zh) + fh;
    let uh = zh + tl;
    let ul = ((zh - uh) + tl) + zl;
    let vh = uh + fl;
    let vl = ((uh - vh) + fl) + ul;
    (vh, vl)
}

/// `as_sinh_zero` of CORE-MATH: sinh(x) for |x| < 1/4.
pub(super) fn as_sinh_zero(x: f64) -> f64 {
    // BEGIN GENERATED CH#2 from sinh/sinh.c ch (tools/tables)
    const CH: [[f64; 2]; 5] = [
        [b(0x3fc5555555555555), b(0x3c6555555555552f)],
        [b(0x3f81111111111111), b(0x3c011111115cf00d)],
        [b(0x3f2a01a01a01a01a), b(0x3b6a0011c925b85c)],
        [b(0x3ec71de3a556c734), b(0xbb6b4e2835532bcd)],
        [b(0x3e5ae64567f54482), b(0xbaedefcf17a6ab79)],
    ];
    // END GENERATED CH#2
    let x2 = x * x;
    let x2l = fma(x, x, -x2);
    let mut y2 =
        x2 * (b(0x3de6124613aef206) + x2 * (b(0x3d6ae7f36beea815) + x2 * b(0x3ce95785063cd974)));
    let mut y1;
    (y1, y2) = polydd(x2, x2l, &CH, y2);
    (y1, y2) = mulddd(y1, y2, x);
    (y1, y2) = muldd(y1, y2, x2, x2l);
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

/// `as_sinh_database` of CORE-MATH: the exceptional cases, by binary search;
/// `f` is returned for any other argument.
pub(super) fn as_sinh_database(x: f64, mut f: f64) -> f64 {
    let mut a: i32 = 0;
    let mut hi: i32 = DB.len() as i32 - 1;
    let mut m = (a + hi) / 2;
    let ax = x.abs();
    while a <= hi {
        let entry = &DB[m as usize];
        if entry[0] < ax {
            a = m + 1;
        } else if entry[0] == ax {
            f = 1.0f64.copysign(x) * entry[1] + 1.0f64.copysign(x) * entry[2];
            break;
        } else {
            hi = m - 1;
        }
        m = (a + hi) / 2;
    }
    f
}
