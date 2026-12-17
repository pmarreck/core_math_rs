// Correctly-rounded exp10m1 function for binary64 value.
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
// ExNative translated this file into Rust from src/binary64/exp10m1/exp10m1.c of CORE-MATH at the pinned revision 2a0cf1c8ae22c36ac3e6877ecad88447d8b18b1d.
// Source map: `q_2` is exp10m1.c lines 362-412 (with its table `Q_2` in `tables.rs`), `exp_2` lines 414-466, `exp10m1_accurate_tiny` lines 601-823 (with its table of exceptions, `EXCEPTIONS_TINY`, and `Q` in `tables.rs`) and `exp10m1_accurate` lines 825-950 (with `EXCEPTIONS`). Every operation rounds in the mode `R`, as the C's under `fesetround` (`helpers.rs`); the multiplications by a power of two of the scaling (`hi *= _d.f`) are exact in every mode.

//! The accurate path of `cr_exp10m1`, with every operation rounded in the
//! mode `R`.

use super::fast::{LN10H, LN10L};
use super::helpers::{a_mul, d_mul, fast_two_sum, s_mul};
use super::tables::{Q, Q_2, T1, T2};
use super::tables_exceptions::EXCEPTIONS;
use super::tables_exceptions_tiny::EXCEPTIONS_TINY;
use crate::rounding::{Rounding, round_fma, round_product, round_sum};
use crate::{b, round_ties_even};

/// The C's binary search of a table of exceptional cases `[x, hi, lo]`,
/// sorted by increasing x: the result `hi + lo` for an `x` in the table.
#[inline(always)]
pub(super) fn exceptional(table: &[[f64; 3]], x: f64) -> Option<(f64, f64)> {
    let (mut a, mut b) = (0, table.len());
    while a + 1 != b {
        // Invariant: if x is an exceptional case, we have
        // exceptions[a][0] <= x and (x < exceptions[b][0] or b = EXCEPTIONS)
        let c = (a + b) / 2;
        if table[c][0] <= x {
            a = c;
        } else {
            b = c;
        }
    }
    (x == table[a][0]).then(|| (table[a][1], table[a][2]))
}

/// The following is a degree-7 polynomial for exp(z) over
/// [-0.000130273, 0.000130273], with z = zh + zl and |zl| < 2^-42.6.
#[inline(always)]
fn q_2<R: Rounding>(zh: f64, zl: f64) -> (f64, f64) {
    // The ulp of q[7]*z^7 is at most 2^-155, thus we can compute q[7]*z^7 in
    // double precision only, and so on for the degrees 6 and 5.
    let z = round_sum::<R>(zh, zl);
    let mut q = round_fma::<R>(Q_2[8], zh, Q_2[7]);
    q = round_fma::<R>(q, z, Q_2[6]);
    q = round_fma::<R>(q, z, Q_2[5]);
    // multiply q by z and add Q_2[3] + Q_2[4]
    let (hi, lo) = a_mul::<R>(q, z);
    let (hi, t) = fast_two_sum::<R>(Q_2[3], hi);
    let lo = round_sum::<R>(lo, round_sum::<R>(t, Q_2[4]));
    // multiply hi+lo by zh+zl and add Q_2[2]
    let (hi, lo) = d_mul::<R>(hi, lo, zh, zl);
    let (hi, t) = fast_two_sum::<R>(Q_2[2], hi);
    let lo = round_sum::<R>(lo, t);
    // multiply hi+lo by zh+zl and add Q_2[1]
    let (hi, lo) = d_mul::<R>(hi, lo, zh, zl);
    let (hi, t) = fast_two_sum::<R>(Q_2[1], hi);
    let lo = round_sum::<R>(lo, t);
    // multiply hi+lo by zh+zl and add Q_2[0]
    let (hi, lo) = d_mul::<R>(hi, lo, zh, zl);
    let (hi, t) = fast_two_sum::<R>(Q_2[0], hi);
    (hi, round_sum::<R>(lo, t))
}

/// A double-double approximation hi + lo of exp(x*log(10)), assuming
/// -0x1.041704c068efp+4 < x <= 0x1.34413509f79fep+8.
#[inline(always)]
fn exp_2<R: Rounding>(x: f64) -> (f64, f64) {
    const INVLOG2_10: f64 = b(0x40ca934f0979a371); // 2^12*log(10)/log(2)
    let mut k = round_ties_even(round_product::<R>(x, INVLOG2_10)); // -221184 <= k <= 4194304
    if k == 4194304.0 {
        k = 4194303.0; // ensures M < 2047 below
    }
    // LOG2H+LOG2_10M+LOG2L approximates log(2)/log(10)/2^12, with LOG2_10M
    // representable on 30 bits so that LOG2_10M*k is exact
    const LOG2_10H: f64 = b(0x3f134413509f79ff);
    const LOG2_10M: f64 = b(0xbb89dc1da9800000);
    const LOG2_10L: f64 = b(0xb984fd20dba1f655);
    let yh = round_fma::<R>(-k, LOG2_10H, x); // exact (the C's comment)
    let (yh, yl) = fast_two_sum::<R>(yh, -k * LOG2_10M);
    let yl = round_fma::<R>(-k, LOG2_10L, yl);
    // now multiply yh+yl by log(10)
    let (eh, el) = s_mul::<R>(yh, LN10H, LN10L);
    let yh = eh;
    let yl = round_fma::<R>(yl, LN10H, el);
    let big_k = k as i64;
    let m = (big_k >> 12) + 0x3ff;
    let i2 = ((big_k >> 6) & 0x3f) as usize;
    let i1 = (big_k & 0x3f) as usize;
    let (t1h, t1l, t2h, t2l) = (T1[i2][0], T1[i2][1], T2[i1][0], T2[i1][1]);
    let (hi, lo) = d_mul::<R>(t2h, t2l, t1h, t1l);
    let (qh, ql) = q_2::<R>(yh, yl);
    let (mut hi, mut lo) = d_mul::<R>(hi, lo, qh, ql);
    let mut scale = f64::from_bits((m as u64) << 52);
    if m == 0x7ff {
        hi *= 2.0;
        lo *= 2.0;
        scale = f64::from_bits(((m - 1) as u64) << 52);
    }
    (hi * scale, lo * scale)
}

/// The accurate path for 2^-54 < |x| <= 0.0625.
#[inline(always)]
fn exp10m1_accurate_tiny<R: Rounding>(x: f64) -> f64 {
    // The following exceptional cases have at least 50 identical bits after
    // the round bit, thus are hard to correctly round with double-double
    // arithmetic. They are sorted by increasing values of the first entry (x).
    if let Some((hi, lo)) = exceptional(&EXCEPTIONS_TINY, x) {
        return round_sum::<R>(hi, lo);
    }
    let x2 = round_product::<R>(x, x);
    let x4 = round_product::<R>(x2, x2);
    let c15 = round_fma::<R>(Q[23], x, Q[22]); // degree 15
    let c13 = round_fma::<R>(Q[21], x, Q[20]); // degree 13
    let c15 = round_fma::<R>(Q[24], x2, c15); // degree 15
    // add Q[19]*x+c13*x2+c15*x4 to Q[18] (degree 11)
    let sum = round_sum::<R>(
        round_sum::<R>(round_product::<R>(Q[19], x), round_product::<R>(c13, x2)),
        round_product::<R>(c15, x4),
    );
    let (h, l) = fast_two_sum::<R>(Q[18], sum);
    // multiply h+l by x and add Q[17] (degree 10)
    let (h, l) = s_mul::<R>(x, h, l);
    let (h, t) = fast_two_sum::<R>(Q[17], h);
    let l = round_sum::<R>(l, t);
    // multiply h+l by x and add Q[16] (degree 9)
    let (h, l) = s_mul::<R>(x, h, l);
    let (h, t) = fast_two_sum::<R>(Q[16], h);
    let l = round_sum::<R>(l, t);
    // The degrees 8 to 1: multiply h+l by x and add Q[2k]+Q[2k+1].
    let (mut h, mut l) = (h, l);
    for k in (0..=7).rev() {
        (h, l) = s_mul::<R>(x, h, l);
        let t;
        (h, t) = fast_two_sum::<R>(Q[2 * k], h);
        l = round_sum::<R>(l, round_sum::<R>(t, Q[2 * k + 1]));
    }
    // multiply h+l by x
    let (h, l) = s_mul::<R>(x, h, l);
    round_sum::<R>(h, l) // exp10m1_accurate_tiny returns h + l
}

/// The accurate path of `cr_exp10m1` in the mode `R`, for
/// -0x1.041704c068efp+4 < x < -2^-54 or 2^-54 < x <= 0x1.34413509f79fep+8.
#[inline(never)]
#[cold]
pub(super) fn exp10m1_accurate<R: Rounding>(x: f64) -> f64 {
    let ax = x.to_bits() & (!0u64 >> 1);
    if ax <= 0x3fb0000000000000 {
        // |x| <= 0.0625
        return exp10m1_accurate_tiny::<R>(x);
    }
    // now -0x1.041704c068efp+4 < x < -0.0625 or 0.0625 < x <=
    // 0x1.34413509f79fep+8: we approximate exp(x*log(10)) and subtract 1
    // The following table is sorted by increasing values of the first entry (x).
    if let Some((hi, lo)) = exceptional(&EXCEPTIONS, x) {
        return round_sum::<R>(hi, lo);
    }
    let (h, l) = exp_2::<R>(x);
    let (h, u) = if x >= 0.0 {
        // implies h >= 1 and the fast_two_sum pre-condition holds
        fast_two_sum::<R>(h, -1.0)
    } else {
        fast_two_sum::<R>(-1.0, h) // x < 0 thus h <= 1
    };
    let l = round_sum::<R>(l, u);
    // the error in the above fast_two_sum is bounded by 2^-105*|h|, with the
    // new value of h
    round_sum::<R>(h, l) // exp10m1_accurate returns h + l
}
