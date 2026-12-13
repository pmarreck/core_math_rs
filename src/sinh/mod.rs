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
// Source map: `fasttwosum` is sinh.c lines 50-54, `muldd` lines 56-60, `mulddd` lines 62-66, `polydd` lines 68-80 and `sinh` is cr_sinh, lines 193-428 (the portable branch of the `#if defined(__x86_64__)` at line 281). The accurate paths are in accurate.rs.

//! Correctly rounded hyperbolic sine of a binary64 value: the fast path.

mod accurate;
mod accurate_tables;
mod tables;

use crate::b;
use crate::fma::fma;
use crate::nan::quieted;
use accurate::{as_exp_accurate, as_sinh_database, as_sinh_zero};
use tables::{T0, T1};

/// `fasttwosum` of CORE-MATH: the sum and its rounding error, for |x| >= |y|.
pub(super) fn fasttwosum(x: f64, y: f64) -> (f64, f64) {
    let s = x + y;
    let z = s - x;
    (s, y - z)
}

/// `muldd` of CORE-MATH: the product of two double-doubles.
pub(super) fn muldd(xh: f64, xl: f64, ch: f64, cl: f64) -> (f64, f64) {
    let h = xh * ch;
    (h, fma(xh, ch, -h) + xh * cl + xl * ch)
}

/// `mulddd` of CORE-MATH: the product of a double-double and a double.
pub(super) fn mulddd(xh: f64, xl: f64, ch: f64) -> (f64, f64) {
    let h = xh * ch;
    (h, fma(xh, ch, -h) + xl * ch)
}

/// `polydd` of CORE-MATH; `l` is the C's `*l` on entry, and the second result
/// is its value on return.
pub(super) fn polydd(xh: f64, xl: f64, c: &[[f64; 2]], l: f64) -> (f64, f64) {
    let mut i = c.len() - 1;
    let (mut ch, mut cl) = fasttwosum(c[i][0], l);
    cl += c[i][1];
    while i > 0 {
        i -= 1;
        (ch, cl) = muldd(xh, xl, ch, cl);
        let e;
        (ch, e) = fasttwosum(c[i][0], ch);
        cl = (cl + c[i][1]) + e;
    }
    (ch, cl)
}

/// The correctly rounded hyperbolic sine of `x` (`cr_sinh` of CORE-MATH).
pub fn sinh(x: f64) -> f64 {
    // The function sinh(x) is approximated by a minimax polynomial for
    // |x|<0.25. For other arguments the identity
    // sinh(x)=(exp(|x|)-exp(-|x|))/2*copysign(1,x) is used. For |x|<5
    // both exp(|x|) and exp(-|x|) are calculated with slightly higher precision
    // than double. For 5<|x|<36.736801 the exp(-|x|) term is small and is
    // calculated with double precision but exp(|x|) is calculated with
    // higher than double precision. For 36.736801<|x|<710.47586
    // exp(-|x|) becomes too small and only exp(|x|) is calculated,
    // yielding an accuracy of 106 bits.
    const S: f64 = b(0x40b71547652b82fe);
    // 0x1.8000002p+26 = 0x1.8p26 + 0.5: round integer part of ax*s to nearest
    let ax = x.abs();
    let v0 = fma(ax, S, b(0x4198000002000000));
    let jt = v0.to_bits();
    // (the portable branch of the C; the x86 one does the same with SSE)
    // Where t is used, |x| <= 710.5 puts v0 in [2^26, 2^27): its low 26 bits
    // are its fraction (crate::neg_clear_fraction).
    let t = b(0xc198000000000000) - crate::neg_clear_fraction(v0, 26);
    // The first test compares |x| as a double, the later ones its bits as
    // integers, as the C (see "Comparing as doubles" in lib.rs).
    if ax < b(0x3fd0000000000000) {
        // |x| < 0x1p-2
        if ax < b(0x3e57137449123ef7) {
            // |x| < x0 = 0x1.7137449123ef7p-26
            // We have underflow exactly when 0 < |x| < 2^-1022:
            // for RNDU, sinh(2^-1022-2^-1074) would round to 2^-1022-2^-1075
            // with unbounded exponent range
            return fma(x, b(0x3c80000000000000), x);
        }
        // With p = c[0]*x^3 + c[1]*x^5 + c[2]*x^7 + c[3]*x^9 + c[4]*x^11,
        // q = x + p is a minimax approximation of sinh(x) on [x0,1/4] such that
        // |q - sinh(x)|/x^3 < 2^-56.584
        // BEGIN GENERATED C from sinh/sinh.c c (tools/tables)
        const C: [f64; 5] = [
            b(0x3fc5555555555555),
            b(0x3f8111111111151e),
            b(0x3f2a01a019d0c767),
            b(0x3ec71de444a96e11),
            b(0x3e5ae84653752420),
        ];
        // END GENERATED C
        let x2 = x * x;
        let x3 = x2 * x;
        let x4 = x2 * x2;
        let p = x3 * ((C[0] + x2 * C[1]) + x4 * ((C[2] + x2 * C[3]) + x4 * C[4]));
        // fails with e = x3*0x1.5p-53 and x=0x1.71c5b3515d069p-8 (rndz, no fma)
        let e = x3 * b(0x3cac000000000000);
        let lb = x + (p - e);
        let ub = x + (p + e);
        if lb == ub {
            return lb;
        }
        return as_sinh_zero(x);
    }
    let aix = ax.to_bits();
    if aix > 0x408633ce8fb9f87d {
        // |x| >~ 710.47586
        if aix >= 0x7ff0000000000000 {
            return quieted(x); // nan Inf
        }
        // overflow (the C's copysign(0x1p1023, x)*2.0)
        return if x < 0.0 {
            f64::NEG_INFINITY
        } else {
            f64::INFINITY
        };
    }
    // now 0.25 <= |x| < 710.47586
    // this branch was checked exhaustively with/without FMA
    let il = ((jt << 14) >> 40) as i64;
    let jl = -il;
    let i1 = (il & 0x3f) as usize;
    let i0 = ((il >> 6) & 0x3f) as usize;
    let ie = il >> 12;
    let j1 = (jl & 0x3f) as usize;
    let j0 = ((jl >> 6) & 0x3f) as usize;
    let je = jl >> 12;
    let mut sp = f64::from_bits(((1022 + ie) as u64) << 52);
    let sm = f64::from_bits(((1022 + je) as u64) << 52);
    let t0h = T0[i0][1];
    let t0l = T0[i0][0];
    let t1h = T1[i1][1];
    let t1l = T1[i1][0];
    let mut th = t0h * t1h;
    let mut tl = t0h * t1l + t1h * t0l + fma(t0h, t1h, -th);
    const L2H: f64 = b(0x3f262e42ff000000);
    const L2L: f64 = b(0x3d0718432a1b0e26);
    let dx = (ax - L2H * t) + L2L * t;
    let dx2 = dx * dx;
    let mx = -dx;
    // BEGIN GENERATED CH from sinh/sinh.c ch (tools/tables)
    const CH: [f64; 4] = [
        b(0x3ff0000000000000),
        b(0x3fe0000000000000),
        b(0x3fc5555555aaaaae),
        b(0x3fa55555551c98c0),
    ];
    // END GENERATED CH
    let pp = dx * ((CH[0] + dx * CH[1]) + dx2 * (CH[2] + dx * CH[3]));
    let mut rh;
    let mut rl;
    if aix > 0x4014000000000000 {
        // |x| > 5
        if aix > 0x40425e4f7b2737fa {
            // |x| >~ 36.736801
            sp = f64::from_bits(((1021 + ie) << 52) as u64);
            rh = th;
            rl = tl + th * pp;
            rh *= 1.0f64.copysign(x);
            rl *= 1.0f64.copysign(x);
            let e = b(0x3c01b60000000000) * th;
            let lb = rh + (rl - e);
            let ub = rh + (rl + e);
            if lb == ub {
                return (lb * sp) * 2.0;
            }

            (th, tl) = as_exp_accurate(ax, t, th, tl);
            (th, tl) = fasttwosum(th, tl);
            th *= 1.0f64.copysign(x);
            tl *= 1.0f64.copysign(x);
            let ul = tl.to_bits();
            let ml = ul.wrapping_add(8) & (!0u64 >> 12);
            th += tl;
            th *= 2.0;
            th *= sp;
            // when ml<=16 is false, we never have eh-el>103
            if ml <= 16 {
                return as_sinh_database(x, th);
            }
            return th;
        }
        // now 5 < |x| < 36.736801
        let q0h = T0[j0][1];
        let q1h = T1[j1][1];
        let mut qh = q0h * q1h;
        th *= sp;
        tl *= sp;
        qh *= sm;
        let pm = mx * ((CH[0] + mx * CH[1]) + dx2 * (CH[2] + mx * CH[3]));
        let em = qh + qh * pm;
        rh = th;
        rl = (tl - em) + th * pp;

        rh *= 1.0f64.copysign(x);
        rl *= 1.0f64.copysign(x);
        // fails with e = 0x1.1dbp-63*rh and x=0x1.4971fd7b64137p+2 (rndz, no fma)
        let e = b(0x3c02020000000000) * rh;
        let lb = rh + (rl - e);
        let ub = rh + (rl + e);
        if lb == ub {
            return lb;
        }

        (th, tl) = as_exp_accurate(ax, t, th, tl);
        if aix > 0x403f666666666666 {
            // |x| > 31.4
            rh = th - qh;
            rl = ((th - rh) - qh) + tl;
        } else {
            // 5 < |x| <= 31.4
            qh = q0h * q1h;
            let q0l = T0[j0][0];
            let q1l = T1[j1][0];
            let mut ql = q0h * q1l + q1h * q0l + fma(q0h, q1h, -qh);
            qh *= sm;
            ql *= sm;
            (qh, ql) = as_exp_accurate(-ax, -t, qh, ql);
            rh = th - qh;
            rl = (((th - rh) - qh) - ql) + tl;
        }
    } else {
        // 0.25 <= |x| <= 5
        let q0h = T0[j0][1];
        let q0l = T0[j0][0];
        let q1h = T1[j1][1];
        let q1l = T1[j1][0];
        let mut qh = q0h * q1h;
        let mut ql = q0h * q1l + q1h * q0l + fma(q0h, q1h, -qh);
        th *= sp;
        tl *= sp;
        qh *= sm;
        ql *= sm;
        let pm = mx * ((CH[0] + mx * CH[1]) + dx2 * (CH[2] + mx * CH[3]));
        let fph = th;
        let fpl = tl + th * pp;
        let fmh = qh;
        let fml = ql + qh * pm;

        rh = fph - fmh;
        rl = ((fph - rh) - fmh) - fml + fpl;
        rh *= 1.0f64.copysign(x);
        rl *= 1.0f64.copysign(x);
        let e = b(0x3c1c0a0000000000) * rh;
        let lb = rh + (rl - e);
        let ub = rh + (rl + e);
        if lb == ub {
            return lb;
        }
        (th, tl) = as_exp_accurate(ax, t, th, tl);
        (qh, ql) = as_exp_accurate(-ax, -t, qh, ql);
        rh = th - qh;
        rl = ((th - rh) - qh) - ql + tl;
    }
    (rh, rl) = fasttwosum(rh, rl);
    let ul = rl.to_bits();
    let ml = ul.wrapping_add(8) & (!0u64 >> 12);
    rh *= 1.0f64.copysign(x);
    rl *= 1.0f64.copysign(x);
    rh += rl;
    // fails with ml<=14 and ul.u + 7 above with x=0x1.c13876341b62ep-1 and rndz
    // when ml<=16 is false, we never have eh-el>103
    if ml <= 16 {
        return as_sinh_database(x, rh);
    }
    rh
}
