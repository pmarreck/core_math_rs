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
// Source map: `fasttwosum` is tanh.c lines 51-55 (src/exp_family.rs), `fasttwosub` is lines 57-61, `muldd_acc` lines 63-67, `mulddd_acc` lines 69-75, `polydd` lines 77-92, `as_exp_accurate` is lines 94-110, `as_tanh_zero` is lines 112-147 and `as_tanh_database` is lines 149-177. Rounding modes: every operation of the accurate paths, the database sum and the divisions are `round_sum`, `round_product`, `round_fma` or `round_quotient`, so that they round as the C does under `fesetround`.

//! The accurate paths of `cr_tanh`.

use super::accurate_tables::DB;
use crate::b;
use crate::exp_family::fasttwosum;
use crate::fma::fma;
use crate::rounding::{Rounding, RoundingMode, round_product, round_sum};

/// `fasttwosub` of CORE-MATH: the difference and its rounding error, for
/// |x| >= |y|, every operation rounded in the mode `R`.
#[inline(always)]
pub(super) fn fasttwosub<R: Rounding>(x: f64, y: f64) -> (f64, f64) {
    let s = round_sum::<R>(x, -y);
    let z = round_sum::<R>(x, -s);
    (s, round_sum::<R>(z, -y))
}

/// `muldd_acc` of CORE-MATH: the product of two double-doubles, renormalized,
/// every operation rounded in the mode `R`. The fused multiply-add of `xh`,
/// `ch` and `-phh` is the error of the product `phh`, exact in every mode.
#[inline(always)]
pub(super) fn muldd_acc<R: Rounding>(xh: f64, xl: f64, ch: f64, cl: f64) -> (f64, f64) {
    let plh = round_product::<R>(xl, ch);
    let phl = round_product::<R>(xh, cl);
    let phh = round_product::<R>(xh, ch);
    let phh_rest = round_sum::<R>(fma(xh, ch, -phh), round_sum::<R>(phl, plh));
    fasttwosum::<R>(phh, phh_rest)
}

/// `mulddd_acc` of CORE-MATH: the product of a double-double and a double,
/// renormalized, every operation rounded in the mode `R`.
#[inline(always)]
pub(super) fn mulddd_acc<R: Rounding>(xh: f64, xl: f64, c: f64) -> (f64, f64) {
    let pl = round_product::<R>(xl, c);
    let ph = round_product::<R>(xh, c);
    let ph_rest = round_sum::<R>(fma(xh, c, -ph), pl);
    fasttwosum::<R>(ph, ph_rest)
}

/// `polydd` of CORE-MATH; `l` is the C's `*l` on entry, and the second result
/// is its value on return.
#[inline(always)]
pub(super) fn polydd<R: Rounding>(xh: f64, xl: f64, c: &[[f64; 2]], l: f64) -> (f64, f64) {
    let mut i = c.len() - 1;
    let (mut ch, t) = fasttwosum::<R>(c[i][0], l);
    let mut cl = round_sum::<R>(t, c[i][1]);
    while i > 0 {
        i -= 1;
        (ch, cl) = muldd_acc::<R>(xh, xl, ch, cl);
        let (th, tl) = fasttwosum::<R>(c[i][0], ch);
        ch = th;
        cl = round_sum::<R>(round_sum::<R>(cl, c[i][1]), tl);
    }
    (ch, cl)
}

/// `a / b` rounded in the mode `R`: the C's `/` under `fesetround`, for
/// finite operands whose quotient is a normal double and whose remainder is
/// an exact double (here `a` is 1 and `b` is between 1 and 2).
///
/// The quotient `q` rounds to nearest and the remainder `r = a - q b` is
/// exact (a fused multiply-add of exact operands whose result is a double).
/// The exact quotient is `q + r / b`, and `r / b` has the sign of the
/// exact error, whatever the rounding of that second division, since `r` is
/// not below the least subnormal's scale here (|r| is a multiple of
/// 2^-106 or zero). `round_sum` then moves `q` as the mode asks, from the
/// sign of that error: a sum whose small operand is below one unit in the
/// last place of `q`.
#[inline(always)]
pub(super) fn round_quotient<R: Rounding>(a: f64, b: f64) -> f64 {
    let q = a / b;
    if R::MODE == RoundingMode::Nearest {
        return q;
    }
    let r = fma(-q, b, a);
    round_sum::<R>(q, r / b)
}

/// `as_exp_accurate` of CORE-MATH: exp(x) as a double-double, where x =
/// t*log(2)/2^12 + dx and `th + tl` is the caller's approximation of
/// 2^(t/2^12); every operation rounded in the mode `R`.
pub(super) fn as_exp_accurate<R: Rounding>(x: f64, t: f64, th: f64, tl: f64) -> (f64, f64) {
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
    let (fh, fl) = muldd_acc::<R>(dxh, dxl, fh, fl);
    let (fh, fl) = muldd_acc::<R>(th, tl, fh, fl);
    let zh = round_sum::<R>(th, fh);
    let zl = round_sum::<R>(round_sum::<R>(th, -zh), fh);
    let uh = round_sum::<R>(zh, tl);
    let ul = round_sum::<R>(round_sum::<R>(round_sum::<R>(zh, -uh), tl), zl);
    let vh = round_sum::<R>(uh, fl);
    let vl = round_sum::<R>(round_sum::<R>(round_sum::<R>(uh, -vh), fl), ul);
    (vh, vl)
}

/// `as_tanh_zero` of CORE-MATH: tanh(x) for |x| < 1/4, every operation
/// rounded in the mode `R`.
pub(super) fn as_tanh_zero<R: Rounding>(x: f64) -> f64 {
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
    let x2 = round_product::<R>(x, x);
    // The error of the product x2, exact in every mode.
    let x2l = fma(x, x, -x2);
    let tail = round_sum::<R>(CL[3], round_product::<R>(x2, CL[4]));
    let tail = round_sum::<R>(CL[2], round_product::<R>(x2, tail));
    let tail = round_sum::<R>(CL[1], round_product::<R>(x2, tail));
    let tail = round_sum::<R>(CL[0], round_product::<R>(x2, tail));
    let mut y2 = round_product::<R>(x2, tail);
    let mut y1;
    (y1, y2) = polydd::<R>(x2, x2l, &CH, y2);
    (y1, y2) = mulddd_acc::<R>(y1, y2, x);
    (y1, y2) = muldd_acc::<R>(y1, y2, x2, x2l);
    let y0;
    (y0, y1) = fasttwosum::<R>(x, y1);
    (y1, y2) = fasttwosum::<R>(y1, y2);
    let mut t = y1.to_bits();
    let adjusted = t & (!0u64 >> 12) == 0;
    if adjusted {
        let w = y2.to_bits();
        if (w ^ t) >> 63 != 0 {
            t = t.wrapping_sub(1);
        } else {
            t = t.wrapping_add(1);
        }
        y1 = f64::from_bits(t);
    }
    let sum = round_sum::<R>(y0, y1);
    if adjusted && x.abs() == b(0x3fcac343b179fec4) {
        return as_tanh_database::<R>(x, sum);
    }
    sum
}

/// `as_tanh_database` of CORE-MATH: the exceptional cases, by binary search;
/// `f` is returned for any other argument. The sum of the two parts of an
/// entry, with the sign of `x`, is rounded in the mode `R`.
pub(super) fn as_tanh_database<R: Rounding>(x: f64, mut f: f64) -> f64 {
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
