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
// Source map: `q_3` is pow.c lines 246-309, `p_3` is lines 480-568, `log_3` is lines 802-939 and `exp_3` is lines 1132-1228.

//! The last phase of `cr_pow`: `log_3` and `exp_3` in `qint64_t` arithmetic.

use super::pow_h::qint_toi;
use super::qint::{
    Qint, add_qint, add_qint_22, mul_qint, mul_qint_2, mul_qint_11, mul_qint_21, mul_qint_22,
    mul_qint_31, mul_qint_33, mul_qint_41,
};
use super::qint_inverse_1::INVERSE_3_1;
use super::qint_inverse_2::INVERSE_3_2;
use super::qint_log_inv_1::LOG_INV_3_1;
use super::qint_log_inv_2::LOG_INV_3_2;
use super::qint_t1::T1_3;
use super::qint_t2::T2_3;
use super::qint_tables::{LOG2_INV_Q, LOG2_Q, M_ONE_Q, P_3, Q_3};

/// `q_3` of CORE-MATH: for |y| < 0.00016923 < 2^-12.52, an approximation of
/// exp(y), with 0.999830 < r < 1.000170 and absolute/relative error < 2^-241.11.
fn q_3(y: &Qint) -> Qint {
    // The coefficients of degree 13 and 14 (Q_3[0-1]) have 64 bits only.
    let mut r = mul_qint_11(y, &Q_3[0]);
    r = add_qint_22(&Q_3[1], &r);

    // The coefficients of degree 8 to 12 (Q_3[2-6]) have 128 bits only.
    for c in &Q_3[2..7] {
        r = mul_qint_22(y, &r);
        r = add_qint_22(c, &r);
    }

    // The coefficients of degree 0 to 7 (Q_3[7-14]) have 256 bits: the full
    // add_qint() adds them, but for the larger degrees we truncate to 3 limbs.
    for c in &Q_3[7..12] {
        r = mul_qint_33(y, &r);
        r = add_qint(c, &r);
    }

    for c in &Q_3[12..15] {
        r = mul_qint(y, &r);
        r = add_qint(c, &r);
    }
    r
}

/// `p_3` of CORE-MATH: for |z| <= 2^-13 with only the upper limb of `z` non-zero,
/// an approximation of log(1+z) with relative error < 2^-252.66, absolute
/// error < 2^-265.67 and |r| < 0.0001221.
fn p_3(z: &Qint) -> Qint {
    let mut r = mul_qint_11(&P_3[0], z);
    r = add_qint_22(&P_3[1], &r);

    for c in &P_3[2..4] {
        r = mul_qint_11(&r, z);
        r = add_qint_22(c, &r);
    }

    for c in &P_3[4..8] {
        r = mul_qint_21(&r, z);
        r = add_qint_22(c, &r);
    }

    for c in &P_3[8..14] {
        r = mul_qint_31(&r, z);
        r = add_qint(c, &r);
    }

    for c in &P_3[14..18] {
        r = mul_qint_41(&r, z);
        r = add_qint(c, &r);
    }

    mul_qint_41(&r, z)
}

/// `log_3` of CORE-MATH: an approximation of log(x) for a `qint64_t` value `x`.
pub(super) fn log_3(x: &Qint) -> Qint {
    let mut x = *x;
    let mut e = x.ex;

    // Choose the exponent so that x is in [1/sqrt(2), sqrt(2)).
    let i = if x.hh() > 0xb504f333f9de6484 {
        e += 1;
        (x.hh() >> (63 + 1 - 7)) as usize
    } else {
        (x.hh() >> (63 - 7)) as usize
    };

    // Now 90 <= i <= 181 (the C changes the exponent of its argument too).
    x.ex -= e;

    let mut z = mul_qint(&x, &INVERSE_3_1[i - 90]);

    let j = (z.hh() >> (63 - 13 - z.ex)) as usize;

    z = mul_qint(&z, &INVERSE_3_2[j - 8128]);
    z = add_qint(&M_ONE_Q, &z);

    let mut r = mul_qint_2(e, &LOG2_Q);

    let mut p = p_3(&z);

    p = add_qint(&LOG_INV_3_2[j - 8128], &p);
    p = add_qint(&LOG_INV_3_1[i - 90], &p);

    r = add_qint(&p, &r);
    r
}

/// `exp_3` of CORE-MATH: an approximation of exp(x) for a `qint64_t` value `x`
/// with x.ex < 10.
pub(super) fn exp_3(x: &Qint) -> Qint {
    let big_k = mul_qint_11(x, &LOG2_INV_Q);
    let k = qint_toi(&big_k);

    let mut big_k = mul_qint_2(k, &LOG2_Q);
    big_k.ex -= 12;
    big_k.sgn = u64::from(big_k.sgn == 0);
    let y = add_qint(x, &big_k);

    let m = k >> 12;
    let i2 = ((k >> 6) & 0x3f) as usize;
    let i1 = (k & 0x3f) as usize;

    let mut r = q_3(&y);

    r = mul_qint(&T1_3[i2], &r);
    r = mul_qint(&T2_3[i1], &r);

    r.ex += m;
    r
}
