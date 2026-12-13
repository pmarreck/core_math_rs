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
// Source map: `fasttwosum` is atanh.c lines 42-46, `fasttwosub` lines 48-52, `adddd` lines 54-58, `muldd_acc` lines 78-82, `muldd` lines 85-89, `mulddd` lines 91-95, `polydd` lines 97-111 and `atanh` is cr_atanh, lines 160-316. The accurate paths are in refine.rs.

//! Correctly rounded inverse hyperbolic tangent of a binary64 value: the fast path.

mod refine;
mod refine_tables;
mod tables;

use crate::b;
use crate::fma::fma;
use crate::nan::{DEFAULT_NAN, quieted};
use refine::{as_atanh_refine, as_atanh_zero};
use tables::{B, L1, L2, R1, R2};

/// `fasttwosum` of CORE-MATH: the sum and its rounding error, for |x| >= |y|.
pub(super) fn fasttwosum(x: f64, y: f64) -> (f64, f64) {
    let s = x + y;
    let z = s - x;
    (s, y - z)
}

/// `fasttwosub` of CORE-MATH: the difference and its rounding error.
fn fasttwosub(x: f64, y: f64) -> (f64, f64) {
    let s = x - y;
    let z = x - s;
    (s, z - y)
}

/// `adddd` of CORE-MATH: the sum of two double-doubles.
pub(super) fn adddd(xh: f64, xl: f64, ch: f64, cl: f64) -> (f64, f64) {
    let s = xh + ch;
    let d = s - xh;
    (s, ((ch - d) + (xh + (d - s))) + (xl + cl))
}

// Note: in revision 085972b, we replaced the last two lines
// ch = ahhh + ahhl and *l = (ahhh - ch) + ahhl by fasttwosum (ahhh, ahhl, l).
// Indeed, these last two lines did emulate a FastTwoSum.
// However, they did emulate another variant of fasttwosum, with
// z = x - s and e = z + y.
// Note that these two variants differ when the fasttwosum condition
// |x| >= |y| is not satisfied.
// Take for example with precision 3 and rounding upwards, x=-7 and
// y=28. Then s = RU(x + y) = 24. With the first variant, z = RU(s-x) = 32
// and e = RU(y - z) = -4, thus s + e = 20. With the second variant,
// z = RU(x-s) = -28 and e = RU(z + y) = 0, thus s + e = 24. In this case,
// the first variant is closer to the sum x + y = 21.
// Still with precision 3 and rounding upwards, now take x=7 and
// y=-28. Then s = RU(x + y) = -20. With the first variant, z = RU(s-x) = -24
// and e = RU(y - z) = -4, thus s + e = -28. With the second variant,
// z = RU(x-s) = 28 and e = RU(z + y) = 0, thus s + e = -20. In this case,
// the second variant is closer to the sum x + y = -21.

/// `muldd_acc` of CORE-MATH: the product of two double-doubles, normalized.
pub(super) fn muldd_acc(xh: f64, xl: f64, ch: f64, cl: f64) -> (f64, f64) {
    let ahlh = ch * xl;
    let alhh = cl * xh;
    let ahhh = ch * xh;
    let mut ahhl = fma(ch, xh, -ahhh);
    ahhl += alhh + ahlh;
    fasttwosum(ahhh, ahhl)
}

/// `muldd` of CORE-MATH: the same as muldd_acc, but without the fasttwosum()
/// normalization.
fn muldd(xh: f64, xl: f64, ch: f64, cl: f64) -> (f64, f64) {
    let ahlh = ch * xl;
    let alhh = cl * xh;
    let ahhh = ch * xh;
    let ahhl = fma(ch, xh, -ahhh);
    (ahhh, ahhl + (alhh + ahlh))
}

/// `mulddd` of CORE-MATH: the product of a double-double and a double.
pub(super) fn mulddd(xh: f64, xl: f64, ch: f64) -> (f64, f64) {
    let hh = xh * ch;
    (hh, fma(ch, xh, -hh) + xl * ch)
}

/// `polydd` of CORE-MATH; `l` is the C's `*l` on entry, and the second result
/// is its value on return.
pub(super) fn polydd(xh: f64, xl: f64, c: &[[f64; 2]], l: f64) -> (f64, f64) {
    let mut i = c.len() - 1;
    let (mut ch, mut cl) = fasttwosum(c[i][0], l);
    cl += c[i][1];
    while i > 0 {
        i -= 1;
        (ch, cl) = muldd_acc(xh, xl, ch, cl);
        let (th, tl) = fasttwosum(c[i][0], ch);
        ch = th;
        cl += tl + c[i][1];
    }
    (ch, cl)
}

/// The correctly rounded inverse hyperbolic tangent of `x` (`cr_atanh` of
/// CORE-MATH).
///
/// For |x| > 1 the C returns the platform's NaN (`sqrt(-1.0)`); this returns
/// `DEFAULT_NAN` (`nan.rs`), and a NaN argument quieted.
pub fn atanh(x: f64) -> f64 {
    let ax = x.abs();
    // The first test compares |x| as a double, the later ones its bits as
    // integers, as the C (see "Comparing as doubles" in lib.rs).
    // One unordered comparison, which a NaN passes as it passes the C's test.
    #[allow(clippy::neg_cmp_op_on_partial_ord)]
    if !(ax < 1.0) {
        // |x| >= 1
        if ax == 1.0 {
            // |x| = 1 (the C's copysign(1, x) / 0.0)
            return 1.0f64.copysign(x) / 0.0;
        }
        if ax.is_nan() {
            return quieted(x); // nan
        }
        return DEFAULT_NAN;
    }

    let aix = ax.to_bits();
    if aix < 0x3fd0000000000000 {
        // |x| < 0x1p-2
        // atanh(x) rounds to x to nearest for |x| < 0x1.d12ed0af1a27fp-27
        if aix < 0x3e4d12ed0af1a27f {
            // |x| < 0x1.d12ed0af1a27fp-27
            // We have underflow exactly when 0 < |x| < 2^-1022:
            // for RNDU, atanh(2^-1022-2^-1074) would round to 2^-1022-2^-1075
            // with unbounded exponent range
            return fma(x, b(0x3c80000000000000), x);
        }
        // checked exhautively this branch (with and without FMA):
        // for 0x1.d12ed0af1a27fp-27 <= x < 2^-24
        let x2 = x * x;
        // the polynomial c(x) = c[0]+c[1]*x^2+...+c[8]*x^16 is a minimax
        // approximation of (atanh(x) - x - x^3/3)/x^5, which yields for
        // p(x) = x + (0x1.5555555555555p-2 + 0x1.5555555555555p-56) x^3 + x^5 c(x)
        // an approximation of atanh(x) with relative error <= 2^-64.377
        // on [0x1.d12ed0af1a27fp-27,1/4], cf atanh.sollya
        // BEGIN GENERATED C from atanh/atanh.c c (tools/tables)
        const C: [f64; 9] = [
            b(0x3fc999999999999a),
            b(0x3fc2492492492244),
            b(0x3fbc71c71c79715f),
            b(0x3fb745d16f777723),
            b(0x3fb3b13ca4174634),
            b(0x3fb110c9724989bd),
            b(0x3fae2d17608a5b2e),
            b(0x3faa0b56308cba0b),
            b(0x3fafb6341208ad2e),
        ];
        // END GENERATED C
        let dx2 = fma(x, x, -x2);
        let x4 = x2 * x2;
        let x3 = x2 * x;
        let x8 = x4 * x4;
        let dx3 = fma(x2, x, -x3) + dx2 * x;
        // following the C standard, the following is equivalent to (a + b) + c,
        // where a = c[0] + x2*c[1], b = x4*(...) and c = x8*(...)
        let p = (C[0] + x2 * C[1])
            + x4 * (C[2] + x2 * C[3])
            + x8 * ((C[4] + x2 * C[5]) + x4 * (C[6] + x2 * C[7]) + x8 * C[8]);
        let t = fma(x2, p, b(0x3c75555555555555));
        let (mut ph, mut pl) = fasttwosum(b(0x3fd5555555555555), t);
        (ph, pl) = muldd(ph, pl, x3, dx3);
        let tl;
        (ph, tl) = fasttwosum(x, ph);
        pl += tl;
        let eps = x * (x4 * b(0x3cad000000000000) + b(0x3980000000000000));
        // revision 221543c fails with 0.737*eps and x=0x1.2f67d96be6eafp-9 (rndu)
        let lb = ph + (pl - eps);
        let ub = ph + (pl + eps);
        if lb == ub {
            return lb;
        }
        return as_atanh_zero(x);
    }

    // We have performed an exhaustive search of branch |x| >= 0.25 on 221543c
    // both with default CFLAGS (with FMA) and with CFLAGS="-O3 -march=x86-64"
    // (no FMA). We found no failure, except the ones in atanh.wc which are fixed
    // in a later commit.
    let (ph, pl) = fasttwosum(1.0, ax);
    let (qh, ql) = fasttwosub(1.0, ax);
    let iqh = 1.0 / qh;
    let mut th = ph * iqh;
    let mut tl = fma(ph, iqh, -th) + (pl + ph * (fma(-qh, iqh, 1.0) - ql * iqh)) * iqh;

    // BEGIN GENERATED C#2 from atanh/atanh.c c (tools/tables)
    const C: [f64; 5] = [
        b(0xbff0000000000000),
        b(0x3ff5555555555530),
        b(0xbfffffffffffffa0),
        b(0x40099999e33a6366),
        b(0xc01555559ef9525f),
    ];
    // END GENERATED C#2

    let mut t = th.to_bits();
    let ex = (t >> 52) as i32;
    let e = ex - 0x3ff;
    t &= !0u64 >> 12;
    let ed = f64::from(e);
    let i = (t >> (52 - 5)) as usize;
    let d = (t & (!0u64 >> 17)) as i64;
    let j = t
        .wrapping_add(u64::from(B[i].0) << 33)
        .wrapping_add((i64::from(B[i].1) * (d >> 16)) as u64)
        >> (52 - 10);
    t |= 0x3ff_u64 << 52;
    let i1 = (j >> 5) as usize;
    let i2 = (j & 0x1f) as usize;
    let tf = f64::from_bits(t);
    let r = (0.5 * R1[i1]) * R2[i2];
    let dx = fma(r, tf, -0.5);
    let dx2 = dx * dx;
    let rx = r * tf;
    let dxl = fma(r, tf, -rx);
    let f = dx2 * ((C[0] + dx * C[1]) + dx2 * (C[2] + dx * C[3] + dx2 * C[4]));
    const L2H: f64 = b(0x3fd62e42fefa3a00);
    const L2L: f64 = -b(0x3cd0ca86c3898d00);
    let mut lh = (L1[i1][1] + L2[i2][1]) + L2H * ed;
    let mut ll;
    (lh, ll) = fasttwosum(lh, rx - 0.5);
    ll += L2L * ed + (L1[i1][0] + L2[i2][0]) + dxl + 0.5 * tl / th;
    ll += f;
    lh *= 1.0f64.copysign(x);
    ll *= 1.0f64.copysign(x);
    let eps = 38e-24 + dx2 * b(0x3ce0000000000000);
    // revision bbe3f8c fails with 0.989 * eps and x=0x1.ebf0bfefa727dp-1 (rndz)
    let lb = lh + (ll - eps);
    let ub = lh + (ll + eps);
    if lb == ub {
        return lb;
    }
    (th, tl) = fasttwosum(th, tl);
    as_atanh_refine(x, th, tl, b(0x40071547652b82fe) * (lh + ll).abs())
}
