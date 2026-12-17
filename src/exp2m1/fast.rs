// Correctly-rounded exp2m1 function for binary64 value.
//
// Copyright (c) 2022-2025 Paul Zimmermann, Tom Hubrecht and Claude-Pierre Jeannerod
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
// ExNative translated this file into Rust from src/binary64/exp2m1/exp2m1.c of CORE-MATH at the pinned revision 2a0cf1c8ae22c36ac3e6877ecad88447d8b18b1d.
// Source map: `q_1` is exp2m1.c lines 126-150 (with its table `Q_1` in `tables.rs`), `exp_1` lines 312-357, `exp2m1_fast_tiny` lines 479-514 and `exp2m1_fast` lines 516-559; all in round-to-nearest, as the C's fast path in the default mode: the rounding test of `cr_exp2m1` that follows them (`mod.rs`) is the one that depends on the mode.

//! The fast path of `cr_exp2m1`: a double-double approximation of 2^x - 1
//! and its error bound, in round-to-nearest.

use super::helpers::{a_mul, d_mul, fast_sum, fast_two_sum, s_mul};
use super::tables::{P, Q_1, T1, T2};
use crate::fma::fma;
use crate::rounding::Nearest;
use crate::{b, nearest_i64, round_ties_even};

/// log(2) as a double-double.
pub(super) const LN2H: f64 = b(0x3fe62e42fefa39ef);
pub(super) const LN2L: f64 = b(0x3c7abc9e3b39803f);

/// Approximation for the fast path of exp(z) for z=zh+zl,
/// with |z| < 0.000130273 < 2^-12.88 and |zl| < 2^-42.6
/// (assuming x^y does not overflow or underflow).
#[inline(always)]
fn q_1(zh: f64, zl: f64) -> (f64, f64) {
    let z = zh + zl;
    let mut q = fma(Q_1[4], zh, Q_1[3]);
    q = fma(q, z, Q_1[2]);
    let (hi, lo) = fast_two_sum::<Nearest>(Q_1[1], q * z);
    let (hi, lo) = d_mul::<Nearest>(zh, zl, hi, lo);
    fast_sum::<Nearest>(Q_1[0], hi, lo)
}

/// Approximation of exp(x), where x = xh + xl: exp(x) is approximated by
/// hi + lo, with (hi + lo) / exp(xh + xl) = 1 + eps and |eps| < 2^-74.139.
/// Assumes |xl/xh| < 2^-23.89 and |xl| < 2^-14.3486. At output, we also have
/// 0.99985 < hi+lo < 1.99995 and |lo/hi| < 2^-41.4.
#[inline(always)]
fn exp_1(xh: f64, xl: f64) -> (f64, f64) {
    const INVLOG2: f64 = b(0x40b71547652b82fe); // |INVLOG2-2^12/log(2)| < 2^-43.4
    const LOG2H: f64 = b(0x3f262e42fefa39ef);
    const LOG2L: f64 = b(0x3bbabc9e3b39803f);
    let y = xh * INVLOG2;
    let k = round_ties_even(y);
    let (kh, kl) = s_mul::<Nearest>(k, LOG2H, LOG2L);
    let (yh, yl) = fast_two_sum::<Nearest>(xh - kh, xl);
    let yl = yl - kl;
    // k is an integer (|k| < 2^22): the C's `(int64_t) k`, without the
    // checks of the saturating cast
    let big_k = nearest_i64(y);
    let m = (big_k >> 12) + 0x3ff;
    let i2 = ((big_k >> 6) & 0x3f) as usize;
    let i1 = (big_k & 0x3f) as usize;
    let (t1h, t1l, t2h, t2l) = (T1[i2][0], T1[i2][1], T2[i1][0], T2[i1][1]);
    let (hi, lo) = d_mul::<Nearest>(t2h, t2l, t1h, t1l);
    let (qh, ql) = q_1(yh, yl);
    let (mut hi, mut lo) = d_mul::<Nearest>(hi, lo, qh, ql);
    // Scale by 2^k. Warning: for x near 1024, we can have k=2^22, thus
    // M = 2047, which encodes Inf
    let mut scale = f64::from_bits((m as u64) << 52);
    if m == 0x7ff {
        hi *= 2.0;
        lo *= 2.0;
        scale = f64::from_bits(((m - 1) as u64) << 52);
    }
    (hi * scale, lo * scale)
}

/// |x| <= 0.125: a double-double approximation h + l of exp2m1(x) and the
/// corresponding absolute error. We also have |x| > 0x1.0527dbd87e24dp-51;
/// the relative error is bounded by 2^-65.62.
#[inline(always)]
fn exp2m1_fast_tiny(x: f64) -> (f64, f64, f64) {
    // The maximal value of |c4*x^4/exp2m1(x)| over [-0.125,0.125] is less
    // than 2^-15.109, where c4 is the degree-4 coefficient, thus we can
    // compute the coefficients of degree 4 or higher using double precision
    // only.
    let x2 = x * x;
    let x4 = x2 * x2;
    let mut c8 = fma(P[10], x, P[9]); // degree 8
    let c6 = fma(P[8], x, P[7]); // degree 6
    let mut c4 = fma(P[6], x, P[5]); // degree 4
    c8 = fma(P[11], x2, c8); // degree 8
    c4 = fma(c6, x2, c4); // degree 4
    c4 = fma(c8, x4, c4); // degree 4
    // multiply c4 by x and add P[4]
    let (h, l) = a_mul::<Nearest>(c4, x);
    let (h, t) = fast_two_sum::<Nearest>(P[4], h);
    let l = l + t;
    // multiply (h,l) by x and add P[2]+P[3]
    let (h, l) = s_mul::<Nearest>(x, h, l);
    let (h, t) = fast_two_sum::<Nearest>(P[2], h);
    let l = l + (t + P[3]);
    // multiply (h,l) by x and add P[0]+P[1]
    let (h, l) = s_mul::<Nearest>(x, h, l);
    let (h, t) = fast_two_sum::<Nearest>(P[0], h);
    let l = l + (t + P[1]);
    // multiply (h,l) by x
    let (h, l) = s_mul::<Nearest>(x, h, l);
    (h, l, b(0x3bd4e00000000000) * h) // 2^-65.62 < 0x1.4ep-66
}

/// Given -54 < x < -0x1.0527dbd87e24dp-51 or 0x1.0527dbd87e24dp-51 < x <
/// 1024, h + l is a double-double approximation of exp2m1(x), and the third
/// value the maximal corresponding absolute error. `tiny` is true iff
/// |x| <= 0.125.
#[inline(always)]
pub(super) fn exp2m1_fast(x: f64, tiny: bool) -> (f64, f64, f64) {
    if tiny {
        return exp2m1_fast_tiny(x);
    }
    // now -54 < x < -0.125 or 0.125 < x < 1024: we approximate exp(x*log(2))
    // and subtract 1
    let (h, l) = s_mul::<Nearest>(x, LN2H, LN2L);
    let (h, l) = exp_1(h, l);
    // h_out + l_out = 2^x * (1 + eps1) with |eps1| < 2^-74.138
    let (h, u) = if x >= 0.0 {
        // implies h >= 1 and the fast_two_sum pre-condition holds
        fast_two_sum::<Nearest>(h, -1.0)
    } else {
        fast_two_sum::<Nearest>(-1.0, h) // x < 0 thus h <= 1
    };
    let l = l + u;
    // The error in the above fast_two_sum is bounded by 2^-105*|h|; the
    // relative error is bounded by 2^-70.67 < 0x1.42p-71.
    (h, l, b(0x3b84200000000000) * h)
}
