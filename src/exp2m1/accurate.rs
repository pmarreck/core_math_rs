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
// Source map: `q_2` is exp2m1.c lines 361-411 (with its table `Q_2` in `tables.rs`), `exp_2` lines 413-455, `exp2m1_accurate_tiny` lines 580-706 (with its table of exceptions, here `EXCEPTIONS_TINY`, and `Q` in `tables.rs`) and `exp2m1_accurate` lines 708-844 (with `EXCEPTIONS`). Every operation rounds in the mode `R`, as the C's under `fesetround` (`helpers.rs`); the multiplications by a power of two of the scaling (`hi *= _d.f`) are exact in every mode.

//! The accurate path of `cr_exp2m1`, with every operation rounded in the
//! mode `R`.

use super::fast::{LN2H, LN2L};
use super::helpers::{d_mul, fast_two_sum, s_mul};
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
    use super::helpers::a_mul;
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

/// A double-double approximation hi + lo of exp(x*log(2)) for |x| < 745.
#[inline(always)]
fn exp_2<R: Rounding>(x: f64) -> (f64, f64) {
    let k = round_ties_even(x * b(0x40b0000000000000)); // x * 0x1p12
    // since |x| <= 745 we have k <= 3051520
    let yh = round_fma::<R>(-k, b(0x3f30000000000000), x); // exact, |yh| <= 2^-13
    // now x = k + yh, thus 2^x = 2^k * 2^yh, and we multiply yh by log(2)
    // to use the accurate path of exp()
    let (yh, yl) = s_mul::<R>(yh, LN2H, LN2L);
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

/// The accurate path for 0x1.0527dbd87e24dp-51 < |x| <= 0.125.
#[inline(always)]
fn exp2m1_accurate_tiny<R: Rounding>(x: f64) -> f64 {
    // The following exceptional cases have at least 51 identical bits after
    // the round bit, thus are hard to correctly round with double-double
    // arithmetic. They are sorted by increasing values of the first entry (x).
    if let Some((hi, lo)) = exceptional(&EXCEPTIONS_TINY, x) {
        return round_sum::<R>(hi, lo);
    }
    let x2 = round_product::<R>(x, x);
    let x4 = round_product::<R>(x2, x2);
    let c13 = round_fma::<R>(Q[20], x, Q[19]); // degree 13
    let c11 = round_fma::<R>(Q[18], x, Q[17]); // degree 11
    let c13 = round_fma::<R>(Q[21], x2, c13); // degree 13
    // add Q[16]*x+c11*x2+c13*x4 to Q[15] (degree 9)
    let sum = round_sum::<R>(
        round_sum::<R>(round_product::<R>(Q[16], x), round_product::<R>(c11, x2)),
        round_product::<R>(c13, x4),
    );
    let (h, l) = fast_two_sum::<R>(Q[15], sum);
    // multiply h+l by x and add Q[14] (degree 8)
    let (h, l) = s_mul::<R>(x, h, l);
    let (h, t) = fast_two_sum::<R>(Q[14], h);
    let l = round_sum::<R>(l, t);
    // The degrees 7 to 1: multiply h+l by x and add Q[2k]+Q[2k+1].
    let (mut h, mut l) = (h, l);
    for k in (0..=6).rev() {
        (h, l) = s_mul::<R>(x, h, l);
        let t;
        (h, t) = fast_two_sum::<R>(Q[2 * k], h);
        l = round_sum::<R>(l, round_sum::<R>(t, Q[2 * k + 1]));
    }
    // multiply h+l by x
    let (h, l) = s_mul::<R>(x, h, l);
    round_sum::<R>(h, l) // exp2m1_accurate_tiny returns h + l
}

/// The accurate path of `cr_exp2m1` in the mode `R`, for -54 < x < 1024.
#[inline(never)]
#[cold]
pub(super) fn exp2m1_accurate<R: Rounding>(x: f64) -> f64 {
    let ax = x.to_bits() & (!0u64 >> 1);
    if ax <= 0x3fc0000000000000 {
        // |x| <= 0.125
        return exp2m1_accurate_tiny::<R>(x);
    }
    // now -54 < x < -0.125 or 0.125 < x < 1024: we approximate exp(x*log(2))
    // and subtract 1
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
    round_sum::<R>(h, l) // exp2m1_accurate returns h + l
}
