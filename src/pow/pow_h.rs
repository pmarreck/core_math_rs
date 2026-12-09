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
// ExNative translated this file into Rust from src/binary64/pow/pow.h of CORE-MATH at the pinned revision 4531625f19bbc37c122cb3a6d3084c00db98a70a.
// Source map: `fast_extract` is pow.h lines 43-51; `fast_two_sum` is lines 108-118; `fast_sum` is lines 135-144; `a_mul` is lines 146-150; `s_mul` is lines 152-160; `d_mul` is lines 162-171; `is_int` is lines 182-183; `extract` is lines 185-195; `round_54` is lines 197-201; `pow2` is lines 203-211; `dint_toi` is lines 212-221; `qint_fromd` is lines 375-390 and `qint_toi` is lines 392-399. The conversions to doubles (`dint_tod`, `qint_tod` and their helpers) are in convert.rs. `roundeven_finite` is `round_ties_even`; `is_signaling` is in mod.rs. `two_sum`, `d_square` and `dtoi`, which `cr_pow` does not use, are left out.

//! The helpers of `pow.h` of `cr_pow`: double-double arithmetic, the
//! conversions of `dint64_t` and `qint64_t` values to doubles and integers.

use super::dint::Dint;
use super::qint::Qint;
use crate::rounding::{Rounding, round_fma, round_product, round_sum};

/// `fast_extract` of CORE-MATH: the exponent and the mantissa of `x`.
#[inline(always)]
pub(super) fn fast_extract(x: f64) -> (i64, u64) {
    let u = x.to_bits();
    let e = ((u >> 52) & 0x7ff) as i64;
    let m = (u & (!0u64 >> 12)) + if e != 0 { 1u64 << 52 } else { 0 };
    (e - 0x3ff, m)
}

// The arithmetic of the first phase, in the rounding mode `M`: every operation
// the C does in the hardware (`fesetround` of the mode) is a helper of
// src/rounding.rs, which for `Nearest` is the plain operation. The fast paths
// of every mode compute in `Nearest` (CORE-MATH's error bounds hold in every
// mode); the exception flags of a directed mode are computed by running the
// first phase in that mode (`status.rs`).

/// `fast_two_sum` of CORE-MATH: `a + b` as `hi + lo`, for |a| >= |b|.
#[inline(always)]
pub(super) fn fast_two_sum<M: Rounding>(a: f64, b: f64) -> (f64, f64) {
    let hi = round_sum::<M>(a, b);
    let e = round_sum::<M>(hi, -a); // exact
    (hi, round_sum::<M>(b, -e)) // exact
}

/// `fast_sum` of CORE-MATH: `a + (bh + bl)` as `hi + lo`, assuming |a| >= |bh|.
#[inline(always)]
pub(super) fn fast_sum<M: Rounding>(a: f64, bh: f64, bl: f64) -> (f64, f64) {
    let (hi, lo) = fast_two_sum::<M>(a, bh);
    (hi, round_sum::<M>(lo, bl))
}

/// `a_mul` of CORE-MATH: `a * b` exactly as `hi + lo`.
#[inline(always)]
pub(super) fn a_mul<M: Rounding>(a: f64, b: f64) -> (f64, f64) {
    let hi = round_product::<M>(a, b);
    (hi, round_fma::<M>(a, b, -hi))
}

/// `s_mul` of CORE-MATH: `a * (bh + bl)` as `hi + lo`, with error bounded by ulp(lo).
#[inline(always)]
pub(super) fn s_mul<M: Rounding>(a: f64, bh: f64, bl: f64) -> (f64, f64) {
    let (hi, s) = a_mul::<M>(a, bh); // exact
    (hi, round_fma::<M>(a, bl, s))
}

/// `d_mul` of CORE-MATH: `(ah + al) * (bh + bl) - al * bl`, which is the product
/// when al <= ulp(ah) and bl <= ulp(bh).
#[inline(always)]
pub(super) fn d_mul<M: Rounding>(ah: f64, al: f64, bh: f64, bl: f64) -> (f64, f64) {
    let (hi, s) = a_mul::<M>(ah, bh);
    let t = round_fma::<M>(al, bh, s);
    (hi, round_fma::<M>(ah, bl, t))
}

/// `is_int` of CORE-MATH: whether `x` is an integer.
#[inline(always)]
pub(super) fn is_int(x: f64) -> bool {
    x == crate::round_ties_even(x)
}

/// `extract` of CORE-MATH: `(e, m)` such that `m` is odd and `x = 2^e * m`.
pub(super) fn extract(x: f64) -> (i64, u64) {
    let u = x.to_bits();
    let mut e = ((u >> 52) & 0x7ff) as i64;
    let mut m = (u & (!0u64 >> 12)) + if e != 0 { 1u64 << 52 } else { 0 };
    let t = m.trailing_zeros();
    m >>= t;
    e = e + i64::from(t) - (0x433 - i64::from(e == 0));
    (e, m)
}

/// `round_54` of CORE-MATH: rounds a `dint64_t` value to 54 bits; a shortcut
/// is taken as in `exact_pow`, we only consider numbers that end with only
/// ones or only zeroes. Returns `(G, k)`.
pub(super) fn round_54(x: &Dint) -> (i64, i64) {
    (x.ex - 53, ((x.hi >> 10) + ((x.hi >> 9) & 0x1)) as i64)
}

/// `dint_toi` of CORE-MATH: converts a `dint64_t` value to an integer,
/// rounding towards zero.
pub(super) fn dint_toi(a: &Dint) -> i64 {
    if a.ex < 0 {
        return 0;
    }
    let r = (a.hi >> (63 - a.ex)) as i64;
    if a.sgn != 0 { r.wrapping_neg() } else { r }
}

/// `qint_fromd` of CORE-MATH: the `qint64_t` value of a non-zero double.
pub(super) fn qint_fromd(x: f64) -> Qint {
    let (ex, hh) = fast_extract(x);
    // |x| = 2^(ex-52) hh
    let t = hh.leading_zeros();
    // x = 2^ex hh/2^64 where 1 <= hh/2^63 < 2.
    Qint {
        rh: u128::from(hh << t) << 64,
        rl: 0,
        ex: ex - i64::from(if t > 11 { t - 12 } else { 0 }),
        sgn: u64::from(x < 0.0),
    }
}

/// `qint_toi` of CORE-MATH: converts a `qint64_t` value to an integer.
pub(super) fn qint_toi(a: &Qint) -> i64 {
    if a.ex < 0 {
        return 0;
    }
    let r = (a.hh() >> (63 - a.ex)) as i64;
    if a.sgn != 0 { r.wrapping_neg() } else { r }
}
