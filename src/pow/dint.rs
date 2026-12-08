// Correctly-rounded power function for two binary64 values.
//
// Copyright (c) 2022, 2023 CERN and Inria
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
// ExNative translated this file into Rust from src/binary64/pow/dint.h of CORE-MATH at the pinned revision 4531625f19bbc37c122cb3a6d3084c00db98a70a.
// Source map: `Dint` is `dint64_t` (lines 95-123); `cmp`, `cmpu` and `cmpu128` are lines 87-91; `cmp_dint_abs` is lines 162-180 (with `dint_zero_p`); `cmp_dint_11` is lines 182-185; `add_dint` is lines 194-296; `add_dint_11` is lines 298-397; `mul_dint` is lines 399-430; `mul_dint_21` is lines 432-455; `mul_dint_11` is lines 488-505; `mul_dint_int64` is lines 506-545 and `dint_fromd` is lines 547-561. `mul_dint_2`, `inv_dint` and `div_dint`, which `cr_pow` does not use, are left out. The constants and tables are in dint_tables.rs, dint_inverse_tables.rs and dint_log_tables.rs.

//! The `dint64_t` arithmetic of `cr_pow`: a 128-bit significand, an exponent and a sign.

use super::dint_tables::ZERO;
use super::pow_h::fast_extract;

/// `dint64_t`: the number `(-1)^sgn * (hi + lo/2^64) * 2^(ex-63)`.
#[derive(Clone, Copy)]
pub(super) struct Dint {
    pub(super) hi: u64,
    pub(super) lo: u64,
    pub(super) ex: i64,
    pub(super) sgn: u64,
}

/// A `dint64_t` from the fields of the C's initializers (`.hi`, `.lo`, `.ex`, `.sgn`).
pub(super) const fn d(hi: u64, lo: u64, ex: i64, sgn: u64) -> Dint {
    Dint { hi, lo, ex, sgn }
}

impl Dint {
    /// The field `r` of the C's union: `hi` and `lo` as one 128-bit integer.
    #[inline(always)]
    fn r(&self) -> u128 {
        (u128::from(self.hi) << 64) | u128::from(self.lo)
    }

    /// A `dint64_t` from `r`, the exponent and the sign.
    #[inline(always)]
    fn from_r(r: u128, ex: i64, sgn: u64) -> Dint {
        Dint {
            hi: (r >> 64) as u64,
            lo: r as u64,
            ex,
            sgn,
        }
    }
}

#[inline(always)]
fn cmp(a: i64, b: i64) -> i32 {
    i32::from(a > b) - i32::from(a < b)
}

#[inline(always)]
fn cmpu(a: u64, b: u64) -> i32 {
    i32::from(a > b) - i32::from(a < b)
}

#[inline(always)]
fn cmpu128(a: u128, b: u128) -> i32 {
    i32::from(a > b) - i32::from(a < b)
}

/// `cmp_dint_abs` of CORE-MATH: -1 if |a| < |b|, 0 if |a| = |b|, +1 if |a| > |b|.
#[inline(always)]
pub(super) fn cmp_dint_abs(a: &Dint, b: &Dint) -> i32 {
    if a.hi == 0 {
        return if b.hi == 0 { 0 } else { -1 };
    }
    if b.hi == 0 {
        return 1;
    }
    let c1 = cmp(a.ex, b.ex);
    if c1 != 0 { c1 } else { cmpu128(a.r(), b.r()) }
}

/// `cmp_dint_11` of CORE-MATH: like `cmp_dint_abs`, comparing only the high limbs.
#[inline(always)]
fn cmp_dint_11(a: &Dint, b: &Dint) -> i32 {
    let c1 = cmp(a.ex, b.ex);
    if c1 != 0 { c1 } else { cmpu(a.hi, b.hi) }
}

/// `add_dint` of CORE-MATH: the sum of two `dint64_t` values, with error
/// bounded by 2 ulps (1 ulp when `a` and `b` have the same sign).
pub(super) fn add_dint(a: &Dint, b: &Dint) -> Dint {
    if (a.hi | a.lo) == 0 {
        return *b;
    }
    let (a, b) = match cmp_dint_abs(a, b) {
        0 => {
            if (a.sgn ^ b.sgn) != 0 {
                return ZERO;
            }
            let mut r = *a;
            r.ex += 1;
            return r;
        }
        -1 => (b, a), // swap the operands
        _ => (a, b),
    };

    // From now on, |A| > |B| thus a.ex >= b.ex.
    let big_a = a.r();
    let mut big_b = b.r();
    let k = a.ex.wrapping_sub(b.ex) as u64;
    if k > 0 {
        // The right shift is only defined for 0 <= k < 128.
        big_b = if k < 128 { big_b >> k } else { 0 };
    }

    let mut ex_r = a.ex; // tentative exponent for the result
    let mut c;
    if (a.sgn ^ b.sgn) != 0 {
        // Different signs: C = A + (-B). C cannot be 0 here.
        c = big_a.wrapping_sub(big_b);
        let ch = (c >> 64) as u64;
        let mut ex = if ch != 0 {
            u64::from(ch.leading_zeros())
        } else {
            64 + u64::from((c as u64).leading_zeros())
        };
        if ex > 0 {
            if k == 1 {
                // Sterbenz case.
                c = (big_a << ex).wrapping_sub(b.r() << (ex - 1));
            } else {
                c = (big_a << ex).wrapping_sub(big_b << ex);
            }
            ex_r = ex_r.wrapping_sub(ex as i64);
            ex = u64::from(((c >> 64) as u64).leading_zeros());
            // Fall through with the code for ex = 0.
        }
        c <<= ex;
        ex_r = ex_r.wrapping_sub(ex as i64);
    } else {
        c = big_a.wrapping_add(big_b);
        if c < big_a {
            c = (1u128 << 127) | (c >> 1);
            ex_r += 1;
        }
    }
    Dint::from_r(c, ex_r, a.sgn)
}

/// `add_dint_11` of CORE-MATH: like `add_dint`, but assumes the low limbs of
/// `a` and `b` are zero; the error is bounded by 2 ulps (ulp_64). The C writes
/// only `hi`, `ex` and `sgn` of the result: `lo` is that of the destination
/// before the call, `r` here (the same variable as `a` or `b` in every call).
pub(super) fn add_dint_11(r: &Dint, a: &Dint, b: &Dint) -> Dint {
    if a.hi == 0 {
        return *b;
    }
    if b.hi == 0 {
        return *a;
    }
    let (a, b) = match cmp_dint_11(a, b) {
        0 => {
            if (a.sgn ^ b.sgn) != 0 {
                return ZERO;
            }
            let mut res = *a;
            res.ex += 1;
            return res;
        }
        -1 => (b, a), // swap the operands
        _ => (a, b),
    };

    // From now on, |A| > |B| thus a.ex >= b.ex.
    let big_a = a.hi;
    let mut big_b = b.hi;
    if a.ex > b.ex {
        // The right shift is only defined for 0 <= k < 64.
        let k = a.ex.wrapping_sub(b.ex) as u64;
        big_b = if k < 64 { big_b >> k } else { 0 };
    }

    let mut ex_r = a.ex; // tentative exponent for the result
    let mut c;
    if (a.sgn ^ b.sgn) != 0 {
        // Different signs: C = A + (-B). C cannot be 0 here.
        c = big_a.wrapping_sub(big_b);
        let mut ex = u64::from(c.leading_zeros());
        if ex > 0 {
            c = (big_a << ex).wrapping_sub(big_b << ex);
            ex_r = ex_r.wrapping_sub(ex as i64);
            ex = u64::from(c.leading_zeros());
            // Fall through with the code for ex = 0.
        }
        c <<= ex;
        ex_r = ex_r.wrapping_sub(ex as i64);
    } else {
        c = big_a.wrapping_add(big_b);
        if c < big_a {
            c = (1u64 << 63) | (c >> 1);
            ex_r += 1;
        }
    }
    Dint {
        hi: c,
        lo: r.lo,
        ex: ex_r,
        sgn: a.sgn,
    }
}

/// `mul_dint` of CORE-MATH: the product of two `dint64_t` numbers, with error
/// bounded by 6 ulps.
pub(super) fn mul_dint(a: &Dint, b: &Dint) -> Dint {
    let bh = u128::from(b.hi);
    let bl = u128::from(b.lo);
    // The two middle terms.
    let m1 = u128::from(a.hi) * bl;
    let m2 = u128::from(a.lo) * bh;
    // The 128-bit product of the high terms; there can be no overflow in the
    // addition, since the sum is bounded by (2^64-1)^2 + 2 (2^64-1) = 2^128 - 1.
    let r = (u128::from(a.hi) * bh).wrapping_add((m1 >> 64) + (m2 >> 64));
    // Ensure that hi starts with a 1.
    let ex = ((r >> 64) as u64) >> 63;
    let r = r << (1 - ex);
    Dint::from_r(
        r,
        a.ex.wrapping_add(b.ex).wrapping_add(ex as i64),
        a.sgn ^ b.sgn,
    )
}

/// `mul_dint_21` of CORE-MATH: the product of two `dint64_t` numbers, assuming
/// the low part of `b` is zero, with error bounded by 2 ulps.
pub(super) fn mul_dint_21(a: &Dint, b: &Dint) -> Dint {
    let bh = u128::from(b.hi);
    let hi = u128::from(a.hi) * bh;
    let lo = u128::from(a.lo) * bh;
    // The high terms plus the middle term.
    let r = hi.wrapping_add(lo >> 64);
    // Ensure that hi starts with a 1.
    let ex = ((r >> 64) as u64) >> 63;
    let r = r << (1 - ex);
    Dint::from_r(
        r,
        a.ex.wrapping_add(b.ex).wrapping_add(ex as i64),
        a.sgn ^ b.sgn,
    )
}

/// `mul_dint_11` of CORE-MATH: like `mul_dint_21`, but assumes the low part of
/// `a` and `b` is zero. This operation is exact.
pub(super) fn mul_dint_11(a: &Dint, b: &Dint) -> Dint {
    // The 128-bit product of the high terms.
    let r = u128::from(a.hi) * u128::from(b.hi);
    // Ensure that hi starts with a 1.
    let ex = ((r >> 64) as u64) >> 63;
    let r = r << (1 - ex);
    Dint::from_r(
        r,
        a.ex.wrapping_add(b.ex).wrapping_add(ex as i64),
        a.sgn ^ b.sgn,
    )
}

/// `mul_dint_int64` of CORE-MATH: the product of a `dint64_t` value and an
/// integer, with error < 1 ulp.
pub(super) fn mul_dint_int64(a: &Dint, b: i64) -> Dint {
    if b == 0 {
        return ZERO;
    }
    let c = b.unsigned_abs();
    let sgn = if b < 0 { u64::from(a.sgn == 0) } else { a.sgn };
    let mut ex = a.ex.wrapping_add(64);

    let mut r = u128::from(a.hi) * u128::from(c);

    // Warning: if c=1, we might have r.hi=0.
    let m = if (r >> 64) as u64 != 0 {
        ((r >> 64) as u64).leading_zeros()
    } else {
        64
    };
    r <<= m;
    ex = ex.wrapping_sub(i64::from(m));

    // Will pose issues if b is too large but for now we assume it never
    // happens. We align the low part with hi*c: 64 bits to the right, and m
    // to the left; l*2^(m-1) < 2^128 so the shift does not overflow.
    let mut l = u128::from(a.lo) * u128::from(c);
    l = (l << (m - 1)) >> 63;

    r = r.wrapping_add(l);
    if r < l {
        r = (1u128 << 127) | (r >> 1);
        ex = ex.wrapping_add(1);
    }
    Dint::from_r(r, ex, sgn)
}

/// `dint_fromd` of CORE-MATH: the `dint64_t` value of a non-zero double.
pub(super) fn dint_fromd(x: f64) -> Dint {
    let (ex, hi) = fast_extract(x);
    // |x| = 2^(ex-52) hi
    let t = hi.leading_zeros();
    // x = 2^ex hi/2^63 where 1 <= hi/2^63 < 2.
    Dint {
        hi: hi << t,
        lo: 0,
        ex: ex - i64::from(if t > 11 { t - 12 } else { 0 }),
        sgn: u64::from(x < 0.0),
    }
}
