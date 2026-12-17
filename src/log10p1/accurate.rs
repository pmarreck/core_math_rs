// Correctly rounded log10(1+x) for binary64 values.
//
// Copyright (c) 2022-2025 INRIA and CERN.
// Authors: Paul Zimmermann and Tom Hubrecht.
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
// ExNative translated this file into Rust from src/binary64/log10p1/log10p1.c of CORE-MATH at the pinned revision 2a0cf1c8ae22c36ac3e6877ecad88447d8b18b1d.
// Source map: `cr_log10p1_accurate_small` is lines 725-1225 (its exceptional cases are in `exceptions.rs` and `exceptions_rnd.rs`, the search of them lines 1184-1198) and `cr_log10p1_accurate` is lines 1228-1283. The mode `R` decides the exceptional cases' two sums (line 1197 and, for the hard cases of `hard.rs`, line 1257), the last sum of the polynomial (line 1225) and `dint_tod`'s last sum (in `dint_log.rs`). The polynomial of the small range runs in the mode as well, operation by operation (`fast_two_sum_in`, `a_mul_in`, `s_mul_in`: the C's directed arithmetic decides some inputs that round-to-nearest intermediates get one unit wrong); the pair `(xh, xl) = 1 + x` is the C's `fast_two_sum` in the mode too (`one_plus_x`); the seed `4.0 / a` of `inv_dint` is `round_div::<R>` (the C's division in the mode), and the rest of its `dint64_t` path is integer arithmetic.

//! The accurate path of `log10p1`: a polynomial with exceptional cases for
//! small arguments, and `dint64_t` arithmetic for the others.

use super::dint::{add_dint, dint_fromd, div_dint, mul_dint};
use super::dint_log::{dint_tod, log_2};
use super::dint_tables::LOG10_INV;
use super::exceptions::EXCEPTIONS;
use super::exceptions_rnd::EXCEPTIONS_RND;
use super::hard::HARD;
use super::tables::PACC;
use super::tiny::tiny;
use crate::b;
use crate::rounding::{Rounding, round_fma, round_product, round_sum};

/// `fast_two_sum` of the C under `fesetround` of the mode `R`: in a directed
/// mode `hi + lo` is not always `a + b` exactly (the C's comment says so), and
/// that is what this keeps.
#[inline(always)]
fn fast_two_sum_in<R: Rounding>(a: f64, b: f64) -> (f64, f64) {
    let hi = round_sum::<R>(a, b);
    let e = round_sum::<R>(hi, -a); // exact, as the C's proof shows
    (hi, round_sum::<R>(b, -e))
}

/// `(xh,xl) <- 1+x` of the C under `fesetround` of the mode `R`: `fast_two_sum` of `x` and 1 in
/// the mode, which in a directed mode is not always an exact split (the C's comment on `fast_two_sum`).
#[inline(always)]
pub(super) fn one_plus_x<R: Rounding>(x: f64) -> (f64, f64) {
    if x > 1.0 {
        fast_two_sum_in::<R>(x, 1.0)
    } else {
        fast_two_sum_in::<R>(1.0, x)
    }
}

/// `a_mul` of the C under `fesetround` of the mode `R`: the error of a product
/// rounded in a directed mode is still a double, so `hi + lo` is exact.
#[inline(always)]
pub(super) fn a_mul_in<R: Rounding>(a: f64, b: f64) -> (f64, f64) {
    let hi = round_product::<R>(a, b);
    (hi, round_fma::<R>(a, b, -hi))
}

/// `s_mul` of the C under `fesetround` of the mode `R`.
#[inline(always)]
pub(super) fn s_mul_in<R: Rounding>(a: f64, bh: f64, bl: f64) -> (f64, f64) {
    let (hi, s) = a_mul_in::<R>(a, bh);
    (hi, round_fma::<R>(a, bl, s))
}

/// `cr_log10p1_accurate_small`: 2^-900 <= |x| < 2^-5, using the polynomial
/// `PACC`, rounded in the mode `R`.
fn cr_log10p1_accurate_small<R: Rounding>(x: f64) -> f64 {
    // The following exceptional cases have at least 50 identical bits after
    // the round bit, thus are hard to correctly round with double-double
    // arithmetic. They are sorted by increasing values of the first entry (x).
    let mut a = 0;
    let mut b_end = EXCEPTIONS.len();
    while a + 1 != b_end {
        // Invariant: if x is an exceptional case, we have
        // exceptions[a][0] <= x and (x < exceptions[b][0] or b = EXCEPTIONS)
        let c = (a + b_end) / 2;
        if EXCEPTIONS[c][0] <= x {
            a = c;
        } else {
            b_end = c;
        }
    }
    if x == EXCEPTIONS[a][0] {
        let h = EXCEPTIONS[a][1];
        let del = if h > 0.0 {
            EXCEPTIONS_RND[a]
        } else {
            -EXCEPTIONS_RND[a]
        };
        return round_sum::<R>(h, h * b(0x3c90000000000000) * del as f64); // h * 0x1p-54
    }

    // for degree 11 or more, ulp(c[d]*x^d) < 2^-105.7*|log10p1(x)|
    // where c[d] is the degree-d coefficient of Pacc, thus we can compute
    // with a double only, and even with degree 10 (this does not increase
    // the number of exceptional cases)
    let mut h = round_fma::<R>(PACC[24], x, PACC[23]); // degree 16
    // degrees 15 down to 10
    for i in (10..=15).rev() {
        h = round_fma::<R>(h, x, PACC[i + 7]);
    }
    // degree 9
    let mut l;
    (h, l) = a_mul_in::<R>(x, h);
    let t;
    (h, t) = fast_two_sum_in::<R>(PACC[9 + 7], h);
    l = round_sum::<R>(l, t);
    // degrees 8 down to 1
    for i in (1..=8).rev() {
        (h, l) = s_mul_in::<R>(x, h, l);
        let t;
        (h, t) = fast_two_sum_in::<R>(PACC[2 * i - 2], h);
        l = round_sum::<R>(l, round_sum::<R>(t, PACC[2 * i - 1]));
    }
    // final multiplication by x
    (h, l) = s_mul_in::<R>(x, h, l);
    round_sum::<R>(h, l)
}

/// `cr_log10p1_accurate`: the accurate path, in the mode `R`.
#[inline(never)]
pub(super) fn cr_log10p1_accurate<R: Rounding>(x: f64) -> f64 {
    let ax = x.abs();

    if ax < b(0x3fa0000000000000) {
        // 2^-5
        return if ax < b(0x07b0000000000000) {
            // 2^-900
            tiny::<R>(x)
        } else {
            cr_log10p1_accurate_small::<R>(x)
        };
    }

    // The exceptional cases of the large arguments: the C's table holds
    // `(x, h, l)` and returns `h + l` in the mode.
    for hard in HARD.iter() {
        if x == hard[0] {
            return round_sum::<R>(hard[1], hard[2]);
        }
    }

    let (xh, xl) = one_plus_x::<R>(x);

    let x_dint = dint_fromd(xh);
    let y = log_2(&x_dint);

    let c = div_dint::<R>(xl, xh);
    let mut square = mul_dint(&c, &c);
    // multiply X by -1/2
    square.ex -= 1;
    square.sgn = 0x1;
    // C <- C - C^2/2
    let c = add_dint(&c, &square);
    // |C-log(1+xl/xh)| ~ 2e-64
    let y = add_dint(&y, &c);

    // multiply by 1/log(10)
    let y = mul_dint(&y, &LOG10_INV);

    dint_tod::<R>(&y)
}
