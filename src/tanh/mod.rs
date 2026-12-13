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
// Source map: `fasttwosum` is tanh.c lines 51-55, `fasttwosub` lines 57-61, `muldd_acc` lines 63-67, `mulddd_acc` lines 69-73, `polydd` lines 75-92 and `tanh` is cr_tanh, lines 179-387 (the portable branch of the `#if defined(__x86_64__)` at line 270). The accurate paths are in accurate.rs.

//! Correctly rounded hyperbolic tangent of a binary64 value: the fast path.

mod accurate;
mod accurate_tables;
mod tables;

use crate::b;
use crate::fma::fma;
use crate::nan::quieted;
use accurate::{as_exp_accurate, as_tanh_database, as_tanh_zero};
use tables::{T0, T1};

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

/// `muldd_acc` of CORE-MATH: the product of two double-doubles.
pub(super) fn muldd_acc(xh: f64, xl: f64, ch: f64, cl: f64) -> (f64, f64) {
    let plh = xl * ch;
    let phl = xh * cl;
    let phh = xh * ch;
    let mut phh_rest = fma(xh, ch, -phh);
    phh_rest += phl + plh;
    fasttwosum(phh, phh_rest)
}

/// `mulddd_acc` of CORE-MATH: the product of a double-double and a double.
pub(super) fn mulddd_acc(xh: f64, xl: f64, c: f64) -> (f64, f64) {
    let pl = xl * c;
    let ph = xh * c;
    let mut ph_rest = fma(xh, c, -ph);
    ph_rest += pl;
    fasttwosum(ph, ph_rest)
}

/// `polydd` of CORE-MATH. At input, `l` (the C's `*l`) is the approximation of
/// the upper part of the polynomial (evaluated with double arithmetic only);
/// the second result is its value on return.
pub(super) fn polydd(xh: f64, xl: f64, c: &[[f64; 2]], l: f64) -> (f64, f64) {
    let mut i = c.len() - 1;
    let (mut ch, t) = fasttwosum(c[i][0], l);
    let mut cl = t + c[i][1];
    // ch + cl ~= c[i][0] + c[i][1] + *l
    while i > 0 {
        i -= 1;
        (ch, cl) = muldd_acc(xh, xl, ch, cl);
        let (th, tl) = fasttwosum(c[i][0], ch);
        ch = th;
        cl = (cl + c[i][1]) + tl;
    }
    (ch, cl)
}

/// The correctly rounded hyperbolic tangent of `x` (`cr_tanh` of CORE-MATH).
pub fn tanh(x: f64) -> f64 {
    // The function tanh(x) is approximated by minimax polynomial for
    // |x|<0.25.  For other values we use this identity tanh(|x|) = 1 -
    // 2*exp(-2*|x|)/(1 + exp(-2*|x|)).  For large |x|>3.683 the term
    // 2*exp(-2*|x|)/(1 + exp(-2*|x|)) becomes small and we can use less
    // precise formula for exponential.
    let ax = x.abs();
    // The first test compares |x| as a double, the later ones its bits as
    // integers, as the C (see "Comparing as doubles" in lib.rs).
    // for |x| >= 0x1.30fc1931f09cap+4, tanh(x) rounds to +1 or -1 to nearest,
    // this avoid a spurious overflow in the computation of v0 below
    // One unordered comparison, which a NaN passes as it passes the C's test.
    #[allow(clippy::neg_cmp_op_on_partial_ord)]
    if !(ax < b(0x40330fc1931f09ca)) {
        if ax.is_nan() {
            return quieted(x); // nan
        }
        let f = 1.0f64.copysign(x);
        if ax == f64::INFINITY {
            return f;
        }
        let df = f64::copysign(b(0x3c80000000000000), x);
        return f - df;
    }
    let aix = ax.to_bits();
    const S: f64 = -b(0x40c71547652b82fe);
    let v0 = fma(ax, S, b(0x4188000004000000));
    let jt = v0.to_bits();
    // (the portable branch of the C; the x86 one does the same with SSE)
    // |x| < 0x1.30fc1931f09cap+4 puts v0 in [2^25, 2^26): its low 27 bits are
    // its fraction (crate::neg_clear_fraction).
    let t = b(0xc188000000000000) - crate::neg_clear_fraction(v0, 27);
    let i1 = ((jt >> 27) & 0x3f) as usize;
    let i0 = ((jt >> 33) & 0x3f) as usize;
    let ie = ((jt << 13) as i64) >> 52;
    let sp = f64::from_bits(((1023 + ie) as u64) << 52);
    // BEGIN GENERATED CH from tanh/tanh.c ch (tools/tables)
    const CH: [f64; 4] = [
        b(0x4000000000000000),
        b(0x4000000000000000),
        b(0x3ff55555557e54ff),
        b(0x3fe55555553a12f4),
    ];
    // END GENERATED CH
    let t0h = T0[i0][1];
    let t1h = T1[i1][1];
    let mut th = t0h * t1h;
    let mut tl;
    if aix < 0x400d76c8b4395810 {
        // |x| ~< 3.683
        if aix < 0x3fd0000000000000 {
            // |x| < 0x1p-2
            if aix <= 0x3e4d12ed0af1a27f {
                // |x| <= 0x1.d12ed0af1a27fp-27
                if aix == 0 {
                    return x;
                }
                // We have underflow when 0 < |x| < 2^-1022 or when |x| = 2^-1022
                // and rounding towards zero.
                return fma(x, -b(0x3c80000000000000), x);
            } // endif |x| <= 0x1.d12ed0af1a27fp-27
            // BEGIN GENERATED C from tanh/tanh.c c (tools/tables)
            const C: [f64; 8] = [
                b(0xbfd5555555555555),
                b(0x3fc1111111110f33),
                b(0xbfaba1ba1b9b8ea6),
                b(0x3f9664f4838e0a43),
                b(0xbf8226e17d1bc09b),
                b(0x3f6d6c64dfba2565),
                b(0xbf57bdd094d327af),
                b(0x3f41535ad0c31d0e),
            ];
            // END GENERATED C
            let x2 = x * x;
            let x3 = x2 * x;
            let x4 = x2 * x2;
            let x8 = x4 * x4;
            let p1 = (C[4] + x2 * C[5]) + x4 * (C[6] + x2 * C[7]);
            let mut p0 = (C[0] + x2 * C[1]) + x4 * (C[2] + x2 * C[3]);
            p0 += x8 * p1;
            p0 *= x3;
            let (rh, rl) = fasttwosum(x, p0);
            // The branch 0x1.d12ed0af1a27fp-27 <= x < 0x1p-26 was checked
            // exhaustively (with and without fma contraction) with revision 1820535,
            // with the error bound e = x3*0x1.4dp-52.
            // It fails with 0x1.4cp-52 and x=0x1.27a0e7f47f0fap-4 (rndz, no fma
            // contraction).
            // The interval [0x1p-3, 0x1.00cp-3] was
            // checked exhaustively with rndz and without fma contraction,
            // with error bound e = x3*0x1.80p-52: no failure.
            // The interval [0x1.015891c9eaef8p-3, 0x1.019891c9eaef8p-3] was
            // checked exhaustively with rndz and without fma contraction,
            // with error bound e = x3*0x1.80p-52: no failure.
            let e = x3 * b(0x3cbc000000000000);
            let lb = rh + (rl - e);
            let ub = rh + (rl + e);
            if lb == ub {
                return lb;
            }
            return as_tanh_zero(x);
        } // endif |x| < 0x1p-2

        let t0l = T0[i0][0];
        let t1l = T1[i1][0];
        tl = t0h * t1l + t1h * t0l + fma(t0h, t1h, -th);
        th *= sp;
        tl *= sp;
        const L2H: f64 = -b(0x3f162e42ff000000);
        const L2L: f64 = -b(0x3cf718432a1b0e26);
        let dx = (L2H * t - ax) - L2L * t;
        let dx2 = dx * dx;
        let p = dx * ((CH[0] + dx * CH[1]) + dx2 * (CH[2] + dx * CH[3]));
        let mut rh = th;
        let mut rl = tl + rh * p;
        (rh, rl) = fasttwosum(rh, rl);

        let mut ph = rh;
        let mut pl = rl;
        let mut qh = rh;
        let mut ql = rl;
        let qd;
        (qh, qd) = fasttwosum(1.0, qh);
        ql += qd;

        let rqh = 1.0 / qh;
        let rql = (ql * rqh + fma(rqh, qh, -1.0)) * -rqh;
        (ph, pl) = muldd_acc(ph, pl, rqh, rql);

        // This branch was tested exhaustively with/without fma contraction.
        // During this search, a failure was found with the original error
        // bound (e = rh*0x1p-62) and x=+/-0x1.a0112a16e9318p+1 (rndu, no fma
        // contraction). Another failure was found with x=+/-0x1.a0bd10af4ac2bp+1
        // and e = rh*0x1.0cp-62 (rndu, no fma contraction).
        let e = rh * b(0x3c10d00000000000);
        (rh, rl) = fasttwosub(0.5, ph);
        rl -= pl;
        rh *= 2.0f64.copysign(x);
        rl *= 2.0f64.copysign(x);
        let lb = rh + (rl - e);
        let ub = rh + (rl + e);
        if lb == ub {
            return lb;
        }
    } else {
        // endif |x| ~< 3.683
        // 3.683 ~< x < 0x1.30fc1931f09cap+4
        const L2: f64 = -b(0x3f162e42fefa39ef);
        let dx = fma(L2, t, -ax);
        let dx2 = dx * dx;
        let p = dx * ((CH[0] + dx * CH[1]) + dx2 * (CH[2] + dx * CH[3]));
        let mut rh = th * sp;
        rh += (p + ((2.0 * b(0x3c83000000000000)) * ax)) * rh;
        // This branch was tested exhaustively with/without fma contraction.
        // During this search, the largest 9-bit value of e for which it fails was
        // found to be e = rh*0x1.fap-50 with x=0x1.09cc2de69e78cp+2
        // (rndu, with/without fma contraction). Thus the bound below can be
        // reduced to rh*0x1.fbp-50.
        let e = rh * b(0x3ce1000000000000);
        rh = (2.0 * rh) / (1.0 + rh);
        let one = 1.0f64.copysign(x);
        rh = rh.copysign(x);
        let lb = one - (rh + e);
        let ub = one - (rh - e);
        if lb == ub {
            return lb;
        }

        let t0l = T0[i0][0];
        let t1l = T1[i1][0];
        tl = t0h * t1l + t1h * t0l + fma(t0h, t1h, -th);
        th *= sp;
        tl *= sp;
    }
    let (mut rh, mut rl) = as_exp_accurate(-2.0 * ax, t, th, tl);
    let (mut qh, qd) = fasttwosum(1.0, rh);
    let mut ql = rl + qd;
    (qh, ql) = fasttwosum(qh, ql);
    let rqh = 1.0 / qh;
    let rql = (ql * rqh + fma(rqh, qh, -1.0)) * -rqh;
    let (ph, pl) = muldd_acc(rh, rl, rqh, rql);
    (rh, rl) = fasttwosub(0.5, ph);
    rl -= pl;
    (rh, rl) = fasttwosum(rh, rl);
    let res = 2.0f64.copysign(x) * rh + 2.0f64.copysign(x) * rl;
    let lu = rl.to_bits();
    if (lu.wrapping_add(32) & (!0u64 >> 12)) < 65 {
        return as_tanh_database(x, res);
    }
    res
}
