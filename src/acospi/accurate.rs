// Correctly-rounded acospi of binary64 value.
//
// Copyright (c) 2021-2023 Paul Zimmermann and Tom Hubrecht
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
// ExNative translated this file into Rust from src/binary64/acospi/acospi.c of CORE-MATH at the revision pinned in flake.nix.
// Source map: `a_mul` is lines 50-54, `d_mul` lines 56-63, `sqrt_dbl_dbl` lines 76-112, `fast_two_sum` lines 114-120, `mul2_1` lines 122-128 and `accurate_path` lines 817-933. The modes: every operation of the accurate path is the C's under `fesetround`: a plain operation in round-to-nearest, `add`, `mul`, `fm` and `round_div` of the mode otherwise.

//! The accurate path of `acospi`.

use super::tables_exceptions::EXCEPTIONS;
use super::tables_exceptions_rnd::EXCEPTIONS_RND;
use super::tables_t2::T2;
use super::{ONE_OVER_PIH, ONE_OVER_PIL, PI_HI, PI_LO};
use crate::b;
use crate::rounding::{Rounding, RoundingMode, round_div, round_fma, round_sum, sqrt};
use crate::sinpi::{add, fasttwosum, fm, mul, sub};

/// `a_mul` of the C: `hi + lo = a * b`.
#[inline(always)]
pub(super) fn a_mul<R: Rounding>(a: f64, bb: f64) -> (f64, f64) {
    let hi = mul::<R>(a, bb);
    (hi, fm::<R>(a, bb, -hi))
}

/// `d_mul` of the C, with `a_mul (hi, lo, ah, bh)` of its first line:
/// `(ah + al) * (bh + bl) - al * bl`.
#[inline(always)]
pub(super) fn d_mul<R: Rounding>(ah: f64, al: f64, bh: f64, bl: f64) -> (f64, f64) {
    let (hi, lo) = a_mul::<R>(ah, bh);
    let lo = fm::<R>(ah, bl, lo);
    let lo = fm::<R>(al, bh, lo);
    (hi, lo)
}

/// `fast_two_sum` of the C: `s + t = a + b`, for |a| >= |b|.
#[inline(always)]
pub(super) fn fast_two_sum<R: Rounding>(a: f64, bb: f64) -> (f64, f64) {
    fasttwosum::<R>(a, bb)
}

/// `mul2_1` of the C: `h_out + l_out = (h_in + l_in) * y`.
#[inline(always)]
fn mul2_1<R: Rounding>(h_in: f64, l_in: f64, y: f64) -> (f64, f64) {
    let (h_out, l_out) = a_mul::<R>(h_in, y);
    (h_out, add::<R>(l_out, mul::<R>(l_in, y)))
}

/// `sqrt_dbl_dbl` of the C: `h = sqrt(x)` and `l` such that `h + l`
/// approximates sqrt(x) with relative error 2^-102.677, for 0 <= x <= 0.25.
#[inline(always)]
pub(super) fn sqrt_dbl_dbl<R: Rounding>(x: f64) -> (f64, f64) {
    let h = if R::MODE == RoundingMode::Nearest {
        x.sqrt()
    } else {
        sqrt::<R>(x).0
    };
    // e = x - h^2, exact
    let e = -fm::<R>(h, h, -x);
    (h, round_div::<R>(e, add::<R>(h, h)))
}

/// The polynomial of the row `p` of `T2` at `y`, as the pair `(h, l)`: the
/// coefficients of degree below 8 are double-doubles, the others doubles;
/// `check_order` is the test of the C for the branch |x| < 0.5, where the
/// coefficient may be smaller than the product (`fast_two_sum` needs the larger
/// first).
#[inline(always)]
fn polynomial<R: Rounding>(p: &[f64; 21], y: f64, check_order: bool) -> (f64, f64) {
    const DEGREE: usize = 11;
    const LARGE: usize = 8;
    let mut h = p[DEGREE + LARGE];
    let mut l = 0.0;
    for j in (0..DEGREE).rev() {
        if j >= LARGE {
            // use double only
            h = add::<R>(p[LARGE + j], mul::<R>(h, y));
            l = 0.0;
        } else {
            // use double-double: multiply by y, add the coefficient of degree j
            let (u, v) = mul2_1::<R>(h, l, y);
            if !check_order || p[2 * j].abs() >= u.abs() {
                (h, l) = fast_two_sum::<R>(p[2 * j], u);
            } else {
                (h, l) = fast_two_sum::<R>(u, p[2 * j]);
            }
            l = add::<R>(l, add::<R>(p[2 * j + 1], v));
        }
    }
    (h, l)
}

/// The pair `(u, v)` of `accurate_path` for the argument `x` and the row `i`
/// of `T2` (neither an exception nor beyond the cases dealt with before), with
/// the arithmetic of the mode `R`.
#[inline(always)]
fn accurate_pair<R: Rounding>(x: f64, i: usize) -> (f64, f64) {
    const DEGREE: usize = 11;
    const LARGE: usize = 8;
    let absx = x.abs();
    let p = &T2[i];
    let y = sub::<R>(absx, p[DEGREE + LARGE + 1]); // exact
    if i < 64 {
        // |x| < 0.5
        let (mut h, mut l) = polynomial::<R>(p, y, true);
        // acos(x) ~ pi/2 + (h + l) for x > 0, pi/2 - (h + l) for x < 0
        if x < 0.0 {
            h = -h;
            l = -l;
        }
        let (u, v) = fast_two_sum::<R>(PI_HI / 2.0, h);
        let v = add::<R>(v, add::<R>(PI_LO / 2.0, l));
        // multiply by 1/pi
        d_mul::<R>(u, v, ONE_OVER_PIH, ONE_OVER_PIL)
    } else {
        // 0.5 <= |x| < 1
        let h1 = sub::<R>(1.0, absx); // exact since |x| >= 0.5
        let (h1, l1) = sqrt_dbl_dbl::<R>(h1);
        let (h, l) = polynomial::<R>(p, y, false);
        // acos(x) ~ (h1 + l1) * (h + l)
        let (mut u, mut v) = a_mul::<R>(h1, h);
        v = add::<R>(v, add::<R>(mul::<R>(l1, h), mul::<R>(h1, l)));
        if x < 0.0 {
            let l;
            (u, l) = fast_two_sum::<R>(PI_HI, -u);
            v = sub::<R>(add::<R>(l, PI_LO), v);
        }
        // multiply by 1/pi
        d_mul::<R>(u, v, ONE_OVER_PIH, ONE_OVER_PIL)
    }
}

/// `accurate_path` of CORE-MATH, which assumes |x| < 1, in the mode `R`: the
/// exceptional cases, then the sum `u + v` of the pair of `accurate_pair`,
/// every floating-point operation the C's, rounded in the mode.
#[inline(never)]
pub(super) fn accurate_path<R: Rounding>(x: f64) -> f64 {
    let absx = x.abs();
    let w = add::<R>(1.0, absx); // 1 <= w <= 2
    // Warning: w might be 2 for rounding up or nearest.
    let i = if w == 2.0 {
        127
    } else {
        ((w.to_bits() >> 45) & 127) as usize
    };
    if i < 64 {
        // |x| < 0.5: deal with exceptional cases (sorted by increasing values)
        let (mut a, mut bb) = (0usize, EXCEPTIONS.len());
        while a + 1 != bb {
            let c = (a + bb) / 2;
            if EXCEPTIONS[c][0] <= x {
                a = c;
            } else {
                bb = c;
            }
        }
        if x == EXCEPTIONS[a][0] {
            let hi = EXCEPTIONS[a][1];
            // hi > 0 for all exceptions
            let del = f64::from(EXCEPTIONS_RND[a]);
            return round_sum::<R>(hi, hi * b(0x3c90000000000000) * del);
        }
        // for |x| <= 0x1.921fb54442d18p-54, acospi(x) rounds to 0.5 to nearest
        if absx <= b(0x3c9921fb54442d18) {
            return round_fma::<R>(x, -0.125, 0.5);
        }
    } else {
        // 0.5 <= |x| < 1: exceptional cases
        if x == b(0x3feb32b7ac93ddef) {
            return round_sum::<R>(b(0x3fc69c0e1dfbf177), -b(0x39316beadd718baf));
        }
        if x == b(0x3fee55a7fa9a24c4) {
            return round_sum::<R>(b(0x3fba67c4d04a9236), -b(0x391edc5fcb35e5e3));
        }
    }
    let (u, v) = accurate_pair::<R>(x, i);
    round_sum::<R>(u, v)
}
