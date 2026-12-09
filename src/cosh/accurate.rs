// Correctly rounded hyperbolic cosine for binary64 values.
//
// Copyright (c) 2023-2025 Alexei Sibidanov <sibid@uvic.ca>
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
// ExNative translated this file into Rust from src/binary64/cosh/cosh.c of CORE-MATH at the pinned revision 4531625f19bbc37c122cb3a6d3084c00db98a70a.
// Source map: `as_exp_accurate` is cosh.c lines 72-88, `as_cosh_zero` is lines 90-117 and `as_cosh_database` is lines 119-156.

//! The accurate paths of `cr_cosh`.

use super::accurate_tables::DB;
use super::{fasttwosum, muldd, polydd};
use crate::b;
use crate::fma::fma;

/// `as_exp_accurate` of CORE-MATH: exp(x) as a double-double, where x = t*log(2)/2^12 + dx
/// and `th + tl` is the caller's approximation of 2^(t/2^12).
pub(super) fn as_exp_accurate(x: f64, t: f64, th: f64, tl: f64) -> (f64, f64) {
    // BEGIN GENERATED CH from cosh/cosh.c ch (tools/tables)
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

/// `as_cosh_zero` of CORE-MATH: cosh(x) for |x| < 1/8.
pub(super) fn as_cosh_zero(x: f64) -> f64 {
    // BEGIN GENERATED CH#2 from cosh/cosh.c ch (tools/tables)
    const CH: [[f64; 2]; 4] = [
        [b(0x3fe0000000000000), b(0xb90c7e8db669f624)], // degree 2
        [b(0x3fa5555555555555), b(0x3c45555555556135)], // degree 4
        [b(0x3f56c16c16c16c17), b(0xbbef49f4a6e838f2)], // degree 6
        [b(0x3efa01a01a01a01a), b(0x3b3a4ffbe15316aa)],
    ];
    // END GENERATED CH#2
    // BEGIN GENERATED CL from cosh/cosh.c cl (tools/tables)
    const CL: [f64; 4] = [
        b(0x3e927e4fb7789f5c), // degree 10
        b(0x3e21eed8eff9089c), // degree 12
        b(0x3da939749ce13dad), // degree 14
        b(0x3d2ae9891efb6691),
    ];
    // END GENERATED CL
    let x2 = x * x;
    let x2l = fma(x, x, -x2);
    let mut y2 = x2 * (CL[0] + x2 * (CL[1] + x2 * (CL[2] + x2 * CL[3])));
    let mut y1;
    (y1, y2) = polydd(x2, x2l, &CH, y2);
    (y1, y2) = muldd(y1, y2, x2, x2l);
    let y0;
    (y0, y1) = fasttwosum(1.0, y1);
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
    if t & (!0u64 >> 12) == (!0u64 >> 12) {
        return as_cosh_database(x, y0 + y1);
    }
    y0 + y1
}

/// `as_cosh_database` of CORE-MATH: the exceptional cases, by binary search;
/// `f` is returned for any other argument.
pub(super) fn as_cosh_database(x: f64, mut f: f64) -> f64 {
    let mut a: i32 = 0;
    let mut hi: i32 = DB.len() as i32 - 1;
    let mut m = (a + hi) / 2;
    let ax = x.abs();
    while a <= hi {
        let entry = &DB[m as usize];
        if entry[0] < ax {
            a = m + 1;
        } else if entry[0] == ax {
            f = entry[1] + entry[2];
            break;
        } else {
            hi = m - 1;
        }
        m = (a + hi) / 2;
    }
    f
}
