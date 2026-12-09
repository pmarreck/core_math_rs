// Correctly rounded hyperbolic tangent function for binary64 values.
//
// Copyright (c) 2023-2026 Alexei Sibidanov, Cyprien Peignier, Paul Zimmermann
//
// Alexei Sibidanov designed the original algorithm, while Cyprien Peignier and
// Paul Zimmermann extended the fma formula for |x0| <= 0x1.d12ed0af1a27fp-27,
// and improved the minimax polynomial for x0 <= |x| < 0.25.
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
// ExNative translated this file into Rust from src/binary64/tanh/tanh.c of CORE-MATH at the pinned revision 4531625f19bbc37c122cb3a6d3084c00db98a70a.
// Source map: `as_exp_accurate` is tanh.c lines 94-110, `as_tanh_zero` is lines 112-147 and `as_tanh_database` is lines 149-177.

//! The accurate paths of `cr_tanh`.

use super::accurate_tables::DB;
use super::{fasttwosum, muldd_acc, mulddd_acc, polydd};
use crate::b;
use crate::fma::fma;

/// `as_exp_accurate` of CORE-MATH: exp(x) as a double-double, where x = t*log(2)/2^12 + dx
/// and `th + tl` is the caller's approximation of 2^(t/2^12).
pub(super) fn as_exp_accurate(x: f64, t: f64, th: f64, tl: f64) -> (f64, f64) {
    // BEGIN GENERATED CH from tanh/tanh.c ch (tools/tables)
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
    (fh, fl) = muldd_acc(dxh, dxl, fh, fl);
    (fh, fl) = muldd_acc(th, tl, fh, fl);
    let zh = th + fh;
    let zl = (th - zh) + fh;
    let uh = zh + tl;
    let ul = ((zh - uh) + tl) + zl;
    let vh = uh + fl;
    let vl = ((uh - vh) + fl) + ul;
    (vh, vl)
}

/// `as_tanh_zero` of CORE-MATH: tanh(x) for |x| < 1/4.
pub(super) fn as_tanh_zero(x: f64) -> f64 {
    // BEGIN GENERATED CH#2 from tanh/tanh.c ch (tools/tables)
    const CH: [[f64; 2]; 9] = [
        [b(0xbfd5555555555555), b(0xbc75555555554cc4)],
        [b(0x3fc1111111111111), b(0x3c4111110f8c0178)],
        [b(0xbfaba1ba1ba1ba1c), b(0x3c47917c1d676ff5)],
        [b(0x3f9664f4882c10fa), b(0xbc09d5cb27c0af28)],
        [b(0xbf8226e355e6c23c), b(0xbc2c9674586913f3)],
        [b(0x3f6d6d3d0e157db3), b(0xbbe71376fa06ce94)],
        [b(0xbf57da36452b5e46), b(0xbbeaba8d51bd9c00)],
        [b(0x3f43558247faa32d), b(0xbbee0cfb423aedfd)],
        [b(0xbf2f57d76ea30928), b(0xbbcc30601213cae9)],
    ];
    // END GENERATED CH#2
    // BEGIN GENERATED CL from tanh/tanh.c cl (tools/tables)
    const CL: [f64; 5] = [
        b(0x3f1967e0a63ca836),
        b(0xbf0497b99d2a77d1),
        b(0x3ef0ae346258cbde),
        b(0xbedaade68fb2f076),
        b(0x3ec22e609bf8671f),
    ];
    // END GENERATED CL
    let x2 = x * x;
    let x2l = fma(x, x, -x2);
    let mut y2 = x2 * (CL[0] + x2 * (CL[1] + x2 * (CL[2] + x2 * (CL[3] + x2 * CL[4]))));
    let mut y1;
    (y1, y2) = polydd(x2, x2l, &CH, y2);
    (y1, y2) = mulddd_acc(y1, y2, x);
    (y1, y2) = muldd_acc(y1, y2, x2, x2l);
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
        if x.abs() == b(0x3fcac343b179fec4) {
            return as_tanh_database(x, y0 + y1);
        }
    }
    y0 + y1
}

/// `as_tanh_database` of CORE-MATH: the exceptional cases, by binary search;
/// `f` is returned for any other argument.
pub(super) fn as_tanh_database(x: f64, mut f: f64) -> f64 {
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
