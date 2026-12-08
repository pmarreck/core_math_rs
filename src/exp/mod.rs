// Correctly rounded exponential function for binary64 values.
//
// Copyright (c) 2022-2026 Alexei Sibidanov <sibid@uvic.ca>.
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
// ExNative translated this file into Rust from src/binary64/exp/exp.c of CORE-MATH at the pinned revision 4531625f19bbc37c122cb3a6d3084c00db98a70a.

//! Correctly rounded exponential function for binary64 values: the fast path.

mod accurate;
mod tables;

use crate::b;
use crate::fma::fma;
use accurate::as_exp_accurate;
use tables::{T0, T1};

/// `fasttwosum` of CORE-MATH: the sum and its rounding error, for |x| >= |y|.
pub(super) fn fasttwosum(x: f64, y: f64) -> (f64, f64) {
    let s = x + y;
    let z = s - x;
    (s, y - z)
}

/// `fastsum` of CORE-MATH: the sum of two double-doubles.
pub(super) fn fastsum(xh: f64, xl: f64, yh: f64, yl: f64) -> (f64, f64) {
    let (sh, sl) = fasttwosum(xh, yh);
    (sh, (xl + yl) + sl)
}

/// `muldd` of CORE-MATH: the product of two double-doubles.
pub(super) fn muldd(xh: f64, xl: f64, ch: f64, cl: f64) -> (f64, f64) {
    let ahhh = ch * xh;
    (ahhh, (ch * xl + cl * xh) + fma(ch, xh, -ahhh))
}

/// `FastFMA_DW` of CORE-MATH, Algorithm 4 of "Extended-Precision FMA under
/// Parameterized Double-Word Overlap: Tight Error Bounds and Examples" by
/// Jeannerod, Joldes, Louvet and Muller (Arith 2026).
///
/// As in the C, `ah * bl + f` and `al * bh + g` are a multiplication and a
/// separate addition (the C replaced the original algorithm's two FMAs by
/// them), not fused.
pub(super) fn fastfma_dw(ah: f64, al: f64, bh: f64, bl: f64, ch: f64, cl: f64) -> (f64, f64) {
    let dh = fma(ah, bh, ch);
    let t = ch - dh;
    let e = fma(ah, bh, t);
    let f = e + cl;
    let g = ah * bl + f;
    (dh, al * bh + g)
}

/// `opolydd` of CORE-MATH: a double-double polynomial in a double-double
/// argument.
pub(super) fn opolydd(xh: f64, xl: f64, c: &[[f64; 2]]) -> (f64, f64) {
    let mut i = c.len() - 1;
    let mut ch = c[i][0];
    let mut cl = c[i][1];
    while i > 0 {
        i -= 1;
        (ch, cl) = fastfma_dw(xh, xl, ch, cl, c[i][0], c[i][1]);
    }
    (ch, cl)
}

/// `as_ldexp` of CORE-MATH: `x` times 2^`i` by adding `i` to the exponent
/// field, without the checks `ldexp` makes.
#[inline(always)]
pub(super) fn as_ldexp(x: f64, i: i64) -> f64 {
    f64::from_bits(x.to_bits().wrapping_add((i as u64) << 52))
}

/// `as_todenormal` of CORE-MATH: sets the exponent of a binary64 number to 0
/// (subnormal range) and clears its sign.
pub(super) fn as_todenormal(x: f64) -> f64 {
    f64::from_bits(x.to_bits() & (!0u64 >> 12))
}

/// The correctly rounded exponential of `x` (`cr_exp` of CORE-MATH).
pub fn exp(x: f64) -> f64 {
    let mut ix = x.to_bits();
    let aix = ix & (!0u64 >> 1);
    // exp(x) rounds to 1 to nearest for |x| <= 0x1p-54
    if aix <= 0x3c90000000000000 {
        return 1.0 + x;
    }
    if aix >= 0x40862e42fefa39f0 {
        // |x| >= 0x1.62e42fefa39fp+9
        if aix > 0x7ff0000000000000 {
            // nan
            return x + x;
        }
        if aix == 0x7ff0000000000000 {
            // |x| = inf
            if ix >> 63 != 0 {
                // x = -inf
                return 0.0;
            }
            // x = inf
            return x;
        }
        if ix >> 63 == 0 {
            // x >= 0x1.62e42fefa39fp+9: overflow (the C's 0x1p1023 * 0x1p1023)
            return f64::INFINITY;
        }
        if aix >= 0x40874910d52d3052 {
            // x <= -0x1.74910d52d3052p+9: underflow (the C's 0x1p-1022 * 0x1p-1022)
            return 0.0;
        }
    }
    const S: f64 = b(0x40b71547652b82fe);
    let y = x * S;
    let t = y.round_ties_even();
    // The C's `(i64)t`, for the integral |t| < 2^23 here, without the checks
    // of Rust's saturating cast (two compares and two conditional moves on the
    // critical path): adding 1.5*2^52 rounds y to the nearest integer, ties to
    // even, like round_ties_even, and leaves it in the low bits of the sum.
    let jt = (y + b(0x4338000000000000))
        .to_bits()
        .wrapping_sub(0x4338000000000000) as i64;
    let i0 = ((jt >> 6) & 0x3f) as usize;
    let i1 = (jt & 0x3f) as usize;
    let ie = jt >> 12;
    let t0h = T0[i0][1];
    let t0l = T0[i0][0];
    let t1h = T1[i1][1];
    let t1l = T1[i1][0];
    let (th, tl) = muldd(t0h, t0l, t1h, t1l);
    const L2H: f64 = b(0x3f262e42ff000000);
    const L2L: f64 = b(0x3d0718432a1b0e26);
    // Cody-Waite argument reduction: since |x| < 745, we have |t| < 2^23,
    // thus since l2h is exactly representable on 29 bits, l2h*t is exact.
    let dx = (x - L2H * t) + L2L * t;
    let dx2 = dx * dx;
    // |dx| < log(2)/2^13 (experimentally)
    // 1 + x*(c0 + c1*x + ... + c3*x^3) is a degree-4 approximation of exp(x)
    // on [-log(2)/2^13,log(2)/2^13] with absolute error bounded by 2^-76.173
    // according to Sollya
    const CH: [f64; 4] = [
        b(0x3ff0000000000000),
        b(0x3fe0000000000000),
        b(0x3fc55555557e54ff),
        b(0x3fa55555553a12f4),
    ];
    let p = (CH[0] + dx * CH[1]) + dx2 * (CH[2] + dx * CH[3]);
    let mut fh = th;
    let tx = th * dx;
    let mut fl = tl + tx * p;
    const EPS: f64 = b(0x3c12700000000000);
    if ix > 0xc086232bdd7abcd2 {
        // subnormal case: x < -0x1.6232bdd7abcd2p+9
        ix = ((1 - ie) as u64) << 52;
        let e;
        (fh, e) = fasttwosum(f64::from_bits(ix), fh);
        fl += e;
        let ub = fh + (fl + EPS);
        let lb = fh + (fl - EPS);
        if ub != lb {
            return as_exp_accurate(x);
        }
        fh = as_todenormal(lb);
    } else {
        let ub = fh + (fl + EPS);
        let lb = fh + (fl - EPS);
        if ub != lb {
            return as_exp_accurate(x);
        }
        fh = as_ldexp(lb, ie);
    }
    fh
}
