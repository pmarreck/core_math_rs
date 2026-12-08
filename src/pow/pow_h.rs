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
// Source map: `fast_extract` is pow.h lines 43-51; `fast_two_sum` is lines 108-118; `fast_sum` is lines 135-144; `a_mul` is lines 146-150; `s_mul` is lines 152-160; `d_mul` is lines 162-171; `is_int` is lines 182-183; `extract` is lines 185-195; `round_54` is lines 197-201; `pow2` is lines 203-211; `dint_toi` is lines 212-221; `dint_tod_subnormal` is lines 223-305; `dint_tod` is lines 307-373; `qint_fromd` is lines 375-390; `qint_toi` is lines 392-399; `subnormalize_qint` is lines 401-434 and `qint_tod` is lines 436-523. `roundeven_finite` is `round_ties_even`; `is_signaling` is in mod.rs. `two_sum`, `d_square` and `dtoi`, which `cr_pow` does not use, are left out. The rounding modes other than to nearest and the exception flags are dropped.

//! The helpers of `pow.h` of `cr_pow`: double-double arithmetic, the
//! conversions of `dint64_t` and `qint64_t` values to doubles and integers.

use super::dint::Dint;
use super::qint::Qint;
use crate::b;
use crate::fma::fma;

/// `fast_extract` of CORE-MATH: the exponent and the mantissa of `x`.
#[inline(always)]
pub(super) fn fast_extract(x: f64) -> (i64, u64) {
    let u = x.to_bits();
    let e = ((u >> 52) & 0x7ff) as i64;
    let m = (u & (!0u64 >> 12)) + if e != 0 { 1u64 << 52 } else { 0 };
    (e - 0x3ff, m)
}

/// `fast_two_sum` of CORE-MATH: `a + b` as `hi + lo`, for |a| >= |b|.
#[inline(always)]
pub(super) fn fast_two_sum(a: f64, b: f64) -> (f64, f64) {
    let hi = a + b;
    let e = hi - a; // exact
    (hi, b - e) // exact
}

/// `fast_sum` of CORE-MATH: `a + (bh + bl)` as `hi + lo`, assuming |a| >= |bh|.
#[inline(always)]
pub(super) fn fast_sum(a: f64, bh: f64, bl: f64) -> (f64, f64) {
    let (hi, lo) = fast_two_sum(a, bh);
    (hi, lo + bl)
}

/// `a_mul` of CORE-MATH: `a * b` exactly as `hi + lo`.
#[inline(always)]
pub(super) fn a_mul(a: f64, b: f64) -> (f64, f64) {
    let hi = a * b;
    (hi, fma(a, b, -hi))
}

/// `s_mul` of CORE-MATH: `a * (bh + bl)` as `hi + lo`, with error bounded by ulp(lo).
#[inline(always)]
pub(super) fn s_mul(a: f64, bh: f64, bl: f64) -> (f64, f64) {
    let (hi, s) = a_mul(a, bh); // exact
    (hi, fma(a, bl, s))
}

/// `d_mul` of CORE-MATH: `(ah + al) * (bh + bl) - al * bl`, which is the product
/// when al <= ulp(ah) and bl <= ulp(bh).
#[inline(always)]
pub(super) fn d_mul(ah: f64, al: f64, bh: f64, bl: f64) -> (f64, f64) {
    let (hi, s) = a_mul(ah, bh);
    let t = fma(al, bh, s);
    (hi, fma(ah, bl, t))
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

/// `pow2` of CORE-MATH: `x` multiplied by 2^e.
pub(super) fn pow2(mut x: f64, e: i64) -> f64 {
    if (e & 0x1) != 0 {
        x *= b(0x4000000000000000); // 0x1p+1
    }
    let e2 = f64::from_bits((((e >> 1) + 0x3ff) as u64 & 0x7ff) << 52);
    (x * e2) * e2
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

/// `dint_tod_subnormal` of CORE-MATH, in the default rounding mode: rounds `a`
/// to a double, assuming it is in the subnormal range.
fn dint_tod_subnormal(a: &Dint) -> f64 {
    let ex = (-(1011 + a.ex)) as u64; // ex >= 12
    // Shift hi, lo right by ex bits so that the least significant bit of hi
    // corresponds to 2^-1074.
    if ex >= 64 {
        // All bits disappear: |a| < 2^-1074.
        let rb = a.hi >> 63; // only used when ex = 64
        let sb = (a.hi << 1) | a.lo; // idem
        let ret = if ex > 64 || rb == 0 || sb == 0 {
            0.0
        } else {
            b(0x0000000000000001) // 0x1p-1074
        };
        return if a.sgn != 0 { -ret } else { ret };
    }

    // Now ex < 64.
    let mut hi = a.hi >> ex;
    let rb = (a.hi >> (ex - 1)) & 0x1; // round bit
    let sb = u64::from((a.hi << (65 - ex)) != 0 || a.lo != 0); // sticky bit
    hi += if sb != 0 { rb } else { hi & rb };

    // Now hi <= 2^52 stores the low bits of the result (up to sign); if hi has
    // overflowed into 2^52 this is exactly what we want.
    f64::from_bits(hi | (a.sgn << 63))
}

/// `dint_tod` of CORE-MATH: converts a `dint64_t` value to a double.
pub(super) fn dint_tod(a: &Dint) -> f64 {
    if a.ex < -1022 {
        return dint_tod_subnormal(a);
    }

    // r is the significand in [1,2).
    let mut r = (a.hi >> 11) | (0x3ffu64 << 52);

    // Round r.
    let mut rd = 0.0f64;
    if (a.hi >> 10) & 0x1 != 0 {
        rd += b(0x3ca0000000000000); // 0x1p-53
    }
    if (a.hi & 0x3ff) != 0 || a.lo != 0 {
        rd += b(0x3c90000000000000); // 0x1p-54
    }
    if a.sgn != 0 {
        rd = -rd;
    }
    r |= a.sgn << 63;
    let mut rf = f64::from_bits(r) + rd;

    let e;
    if a.ex > -1023 {
        // The result is a normal double.
        if a.ex > 1023 {
            if a.ex == 1024 {
                // 2^1024 <= |a| < 2^1025
                rf *= b(0x4000000000000000); // 0x1p+1
                e = b(0x7fe0000000000000); // 0x1p+1023
            } else {
                // |a| >= 2^1025
                rf = b(0x7fefffffffffffff); // 0x1.fffffffffffffp+1023
                e = b(0x7fefffffffffffff);
            }
        } else {
            e = f64::from_bits((((a.ex + 1023) & 0x7ff) as u64) << 52);
        }
    } else if a.ex < -1074 {
        // The subnormal case (not reached: `a.ex < -1022` returned above).
        if a.ex == -1075 {
            rf *= b(0x3fe0000000000000); // 0x1p-1
            e = b(0x0000000000000001); // 0x1p-1074
        } else {
            rf = b(0x0000000000000001); // 0x0.0000000000001p-1022
            e = b(0x0000000000000001);
        }
    } else {
        e = f64::from_bits(1u64 << (a.ex + 1074));
    }
    rf * e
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

/// `subnormalize_qint` of CORE-MATH, in the default rounding mode, assuming
/// `a.ex > -1075`.
fn subnormalize_qint(a: &Qint) -> Qint {
    if a.ex > -1023 {
        return *a;
    }
    let ex = (-(1011 + a.ex)) as u64; // 12 <= ex < 64
    let mut hi = a.hh() >> ex;
    let md = (a.hh() >> (ex - 1)) & 0x1;
    let lo = u64::from((a.hh() & (!0u64 >> ex)) != 0 || a.hl() != 0 || a.lh() != 0 || a.ll() != 0);
    hi += if lo != 0 { md } else { hi & md };
    let hh = hi << ex;
    let mut r = Qint {
        rh: u128::from(hh) << 64,
        rl: 0,
        ex: a.ex,
        sgn: a.sgn,
    };
    if hh == 0 {
        r.ex += 1;
        r.rh = u128::from(1u64 << 63) << 64;
    }
    r
}

/// `qint_tod` of CORE-MATH: converts a `qint64_t` value to a double.
pub(super) fn qint_tod(a: &Qint) -> f64 {
    // First check the case a.ex == -1075 (adapted from dint_tod_subnormal()).
    if a.ex == -1075 {
        let ex = (-(1011 + a.ex)) as u64;
        let rb = a.hh() >> 63; // only used when ex = 64
        let sb = (a.hh() << 1) != 0 || a.hl() != 0 || a.lh() != 0 || a.ll() != 0;
        let ret = if ex > 64 || rb == 0 || !sb {
            0.0
        } else {
            b(0x0000000000000001) // 0x1p-1074
        };
        return if a.sgn != 0 { -ret } else { ret };
    }

    // Now a.ex > -1075.
    let a = subnormalize_qint(a);

    let mut r = (a.hh() >> 11) | (0x3ffu64 << 52);
    let mut rd = 0.0f64;
    if (a.hh() & 0x400) != 0 {
        rd += b(0x3ca0000000000000); // 0x1p-53
    }
    if (a.hh() & 0x3ff) != 0 || a.hl() != 0 || a.lh() != 0 || a.ll() != 0 {
        rd += b(0x3c90000000000000); // 0x1p-54
    }
    if a.sgn != 0 {
        rd = -rd;
    }
    r |= a.sgn << 63;
    let mut rf = f64::from_bits(r) + rd;

    let e;
    if a.ex > -1023 {
        // The result is a normal double.
        if a.ex > 1023 {
            if a.ex == 1024 {
                rf *= b(0x4000000000000000); // 0x1p+1
                e = b(0x7fe0000000000000); // 0x1p+1023
            } else {
                rf = b(0x7fefffffffffffff); // 0x1.fffffffffffffp+1023
                e = b(0x7fefffffffffffff);
            }
        } else {
            e = f64::from_bits((((a.ex + 1023) & 0x7ff) as u64) << 52);
        }
    } else if a.ex < -1074 {
        // Subnormal case.
        if a.ex == -1075 {
            rf *= b(0x3fe0000000000000); // 0x1p-1
            e = b(0x0000000000000001); // 0x1p-1074
        } else {
            rf = b(0x0000000000000001); // 0x0.0000000000001p-1022
            e = b(0x0000000000000001);
        }
    } else {
        e = f64::from_bits(1u64 << (a.ex + 1074));
    }
    rf * e
}
