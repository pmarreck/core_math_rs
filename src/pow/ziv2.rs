// Correctly-rounded power function for two binary64 values.
//
// Copyright (c) 2022-2025 CERN and Inria
// Authors: Tom Hubrecht and Paul Zimmermann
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
// ExNative translated this file into Rust from src/binary64/pow/pow.c of CORE-MATH at the pinned revision 4531625f19bbc37c122cb3a6d3084c00db98a70a.
// Source map: `q_2` is pow.c lines 130-244, `p_2` is lines 338-478, `log_2` is lines 650-800 and `exp_2` is lines 1059-1130.

//! The second phase of `cr_pow`: `log_2` and `exp_2` in `dint64_t` arithmetic.

use super::dint::{
    Dint, add_dint, add_dint_11, mul_dint, mul_dint_11, mul_dint_21, mul_dint_int64,
};
use super::dint_inverse_tables::{INVERSE_2_1, INVERSE_2_2};
use super::dint_log_tables::{LOG_INV_2_1, LOG_INV_2_2};
use super::dint_tables::{LOG2, LOG2_INV, M_ONE, P_2, Q_2, T1_2, T2_2};
use super::pow_h::dint_toi;

/// `q_2` of CORE-MATH: for |y| < 0.00016923 < 2^-12.52, an approximation of
/// exp(y) with relative error < 2^-122.29.
fn q_2(y: &Dint) -> Dint {
    let mut r = mul_dint_11(y, &Q_2[0]);
    r = add_dint_11(&r, &Q_2[1], &r);

    r = mul_dint_11(y, &r);
    r = add_dint_11(&r, &Q_2[2], &r);

    r = mul_dint_11(y, &r);
    r = add_dint(&Q_2[3], &r);

    r = mul_dint(y, &r);
    r = add_dint(&Q_2[4], &r);

    r = mul_dint(y, &r);
    r = add_dint(&Q_2[5], &r);

    r = mul_dint(y, &r);
    r = add_dint(&Q_2[6], &r);

    r = mul_dint(y, &r);
    add_dint(&Q_2[7], &r)
}

/// `p_2` of CORE-MATH: for |z| <= 2^-13, with the low part of `z` assumed to
/// be 0, an approximation of log(1+z) with relative error < 2^-124.82 and
/// absolute error < 2^-137.95. The coefficients of degree 6 to 9 (`P_2[0]` to
/// `P_2[3]`) have precision 64 bits only.
fn p_2(z: &Dint) -> Dint {
    let mut r = mul_dint_11(z, &P_2[0]);
    r = add_dint_11(&r, &P_2[1], &r);

    r = mul_dint_11(z, &r);
    r = add_dint_11(&r, &P_2[2], &r);

    r = mul_dint_11(z, &r);
    r = add_dint_11(&r, &P_2[3], &r);

    r = mul_dint_11(z, &r);
    r = add_dint(&P_2[4], &r);

    r = mul_dint_21(&r, z);
    r = add_dint(&P_2[5], &r);

    r = mul_dint_21(&r, z);
    r = add_dint(&P_2[6], &r);

    r = mul_dint_21(&r, z);
    r = add_dint(&P_2[7], &r);

    r = mul_dint_21(&r, z);
    r = add_dint(&P_2[8], &r);

    mul_dint_21(&r, z)
}

/// `log_2` of CORE-MATH: an approximation of log(x) for a `dint64_t` value `x`.
pub(super) fn log_2(x: &Dint) -> Dint {
    let mut x = *x;
    let mut e = x.ex;

    // Choose the exponent so that x is in [1/sqrt(2), sqrt(2)).
    let i = if x.hi > 0xb504f333f9de6484 {
        e += 1;
        (x.hi >> (63 + 1 - 7)) as usize
    } else {
        (x.hi >> (63 - 7)) as usize
    };

    // Now 90 <= i <= 181, and x is brought to [1/sqrt(2), sqrt(2)) (the C
    // changes the exponent of its argument too).
    x.ex -= e;

    // z = x * INVERSE_2_1[i-90]: -2^-7 < z - 1 < 2^-7.
    let mut z = mul_dint_11(&x, &INVERSE_2_1[i - 90]);

    // Now z is in [1-2^-7, 1+2^-7]: the index of the second table.
    let j = (z.hi >> (63 - 13 - z.ex)) as usize;

    // z = z * INVERSE_2_2[j-8128], then z - 1.
    z = mul_dint_11(&z, &INVERSE_2_2[j - 8128]);
    z = add_dint(&M_ONE, &z);

    // log(x) = E*log(2) - log(INVERSE_2_1[i-90]) - log(INVERSE_2_2[j-8128]) + log(1+z).
    let mut r = mul_dint_int64(&LOG2, e);

    let mut p = p_2(&z);

    p = add_dint(&LOG_INV_2_2[j - 8128], &p);
    p = add_dint(&LOG_INV_2_1[i - 90], &p);

    r = add_dint(&p, &r);
    r
}

/// `exp_2` of CORE-MATH: an approximation of exp(x) for |x| < 744.45, with
/// relative error < 2^-121.70.
pub(super) fn exp_2(x: &Dint) -> Dint {
    if x.ex >= 10 {
        let mut r = *x;
        r.ex = if x.sgn == 0x1 { -1076 } else { 1025 };
        r.sgn = 0;
        return r;
    }

    // k = round-toward-zero(x * 2^12/log(2)), with |k| < 2^22.
    let big_k = mul_dint_11(x, &LOG2_INV);
    let k = dint_toi(&big_k);

    // y = x - k*log(2)/2^12.
    let mut big_k = mul_dint_int64(&LOG2, k);
    big_k.ex -= 12;
    big_k.sgn = u64::from(big_k.sgn == 0);
    let y = add_dint(x, &big_k);

    // exp(x) = 2^M * T1_2[i2] * T2_2[i1] * exp(y).
    let m = k >> 12;
    let i2 = ((k >> 6) & 0x3f) as usize;
    let i1 = (k & 0x3f) as usize;

    let mut r = q_2(&y);

    r = mul_dint(&T1_2[i2], &r);
    r = mul_dint(&T2_2[i1], &r);

    r.ex += m;
    r
}
