// Correctly-rounded tangent function for binary64 value.
//
// Copyright (c) 2022-2025 Paul Zimmermann and Tom Hubrecht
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
// ExNative translated this file into Rust from src/binary64/tan/tan.c of CORE-MATH at the pinned revision 4531625f19bbc37c122cb3a6d3084c00db98a70a.
// Source map: `Dint` is `dint64_t` (lines 49-78); `fast_extract` is lines 105-113; `cmp_dint_abs` is lines 134-147 (with `dint_zero_p`, `cmp` and `cmpu128`, lines 115-123); `cp_dint` (lines 149-154) is a copy of the value; `add_dint` is lines 156-259; `mul_dint` is lines 261-294; `mul_dint_21` is lines 296-319; `inv_dint` is lines 331-427; `div_dint` is lines 429-441; `dint_fromd` is lines 443-455; `subnormalize_dint` is lines 457-487 and `dint_tod` is lines 489-537. `ZERO`, `ONE`, `MAGIC` and `Tinv` are in dint_tables.rs. Rounding modes (`tan_with`): `subnormalize_dint` and `dint_tod` are generic over the mode (the C switches on `fegetround()` and rounds under `fesetround`); the sum `r + rd` and the final product are `round_sum::<R>` and `round_product::<R>`.

//! The `dint64_t` arithmetic of `cr_tan` ("code copied from dint.h and
//! pow.[ch]" in the C): a 128-bit significand, an exponent and a sign.

use super::dint_tables::{ONE, TINV, ZERO};
use crate::b;
use crate::rounding::{Rounding, RoundingMode, round_product, round_sum};

/// `dint64_t`: the number `(-1)^sgn * (hi/2^64 + lo/2^128) * 2^ex`.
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

/// `fast_extract` of CORE-MATH: the exponent and the mantissa of `x`.
#[inline(always)]
fn fast_extract(x: f64) -> (i64, u64) {
    let u = x.to_bits();
    let e = ((u >> 52) & 0x7ff) as i64;
    let m = (u & (!0u64 >> 12)) + if e != 0 { 1u64 << 52 } else { 0 };
    (e - 0x3fe, m)
}

#[inline(always)]
fn cmp(a: i64, b: i64) -> i32 {
    i32::from(a > b) - i32::from(a < b)
}

#[inline(always)]
fn cmpu128(a: u128, b: u128) -> i32 {
    i32::from(a > b) - i32::from(a < b)
}

/// `cmp_dint_abs` of CORE-MATH: -1 if |a| < |b|, 0 if |a| = |b|, +1 if |a| > |b|.
#[inline(always)]
fn cmp_dint_abs(a: &Dint, b: &Dint) -> i32 {
    if a.hi == 0 {
        return if b.hi == 0 { 0 } else { -1 };
    }
    if b.hi == 0 {
        return 1;
    }
    let c1 = cmp(a.ex, b.ex);
    if c1 != 0 { c1 } else { cmpu128(a.r(), b.r()) }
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
        a.ex.wrapping_add(b.ex)
            .wrapping_add(ex as i64)
            .wrapping_sub(1),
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
        a.ex.wrapping_add(b.ex)
            .wrapping_add(ex as i64)
            .wrapping_sub(1),
        a.sgn ^ b.sgn,
    )
}

/// `inv_dint` of CORE-MATH: an approximation of 1/a, for `a` not zero, with
/// error bounded by 4.003 ulps (relative error < 2^-124.999).
pub(super) fn inv_dint(a: &Dint) -> Dint {
    let h = a.hi; // 2^63 <= h < 2^64
    // First compute a 64-bit inverse t of h, such that t*h ~ 2^127.
    let i = ((h >> 55) & 0xff) as usize;
    let mut t = TINV[i];

    // First Newton iteration.
    let mut e = (1u128 << 127).wrapping_sub(u128::from(h) * u128::from(t)); // exact
    e = u128::from(t).wrapping_mul(e >> 55);
    t = t.wrapping_add((e >> 72) as u64);

    // Second Newton iteration.
    e = (1u128 << 127).wrapping_sub(u128::from(h) * u128::from(t));
    e = u128::from(t).wrapping_mul(e >> 47);
    t = t.wrapping_add((e >> 80) as u64);

    // Third Newton iteration.
    e = (1u128 << 127).wrapping_sub(u128::from(h) * u128::from(t));
    e = u128::from(t).wrapping_mul(e >> 31);
    t = t.wrapping_add((e >> 96) as u64);

    // If a.ex = 0, then 1/2 <= a < 1, thus 1 < 1/a <= 2 and r.ex = 1.
    let mut r = Dint {
        hi: t,
        lo: 0,
        ex: 1i64.wrapping_sub(a.ex),
        sgn: 1,
    };
    // Newton's iteration: r -> r + r*(1-a*r).
    let q = mul_dint_21(a, &r); // -a*r, error <= 2 ulps
    r.sgn = 0; // restore the sign
    let q = add_dint(&ONE, &q); // 1-a*r, error <= 2 ulps
    let q = mul_dint(&r, &q); // r*(1-a*r), error <= 6 ulps
    add_dint(&r, &q) // error <= 2 ulps
}

/// `div_dint` of CORE-MATH: an approximation of b/a, for `a` not zero, with
/// relative error < 2^-123.67.
pub(super) fn div_dint(b: &Dint, a: &Dint) -> Dint {
    let r = inv_dint(a); // relative error bounded by 2^-124.999
    mul_dint(&r, b) // error bounded by 6 ulps
}

/// `dint_fromd` of CORE-MATH: the `dint64_t` value of a non-zero double.
pub(super) fn dint_fromd(x: f64) -> Dint {
    let (ex, hi) = fast_extract(x);
    // |x| = 2^(ex-52) hi
    let t = hi.leading_zeros();
    // x = 2^ex hi/2^64 where 1/2 <= hi/2^64 < 1.
    Dint {
        hi: hi << t,
        lo: 0,
        ex: ex - i64::from(if t > 11 { t - 12 } else { 0 }),
        sgn: u64::from(x < 0.0),
    }
}

/// `subnormalize_dint` of CORE-MATH in the mode `R` (the C switches on
/// `fegetround()`): rounds the 64 upper bits to the precision of a subnormal.
fn subnormalize_dint<R: Rounding>(a: &Dint) -> Dint {
    if a.ex > -1023 {
        return *a;
    }
    let ex = (-(1011 + a.ex)) as u64;
    // x86 and arm64 take a shift count modulo 64, which the C's shifts rely on.
    let sh = |v: u64, n: u64| v.wrapping_shr(n as u32);
    let hi = sh(a.hi, ex);
    let md = sh(a.hi, ex.wrapping_sub(1)) & 0x1;
    let lo = u64::from((a.hi & sh(!0u64, ex)) != 0 || a.lo != 0);
    let inexact = md | lo;
    let hi = hi.wrapping_add(match R::MODE {
        // FE_TONEAREST
        RoundingMode::Nearest => {
            if lo != 0 {
                md
            } else {
                hi & md
            }
        }
        // FE_DOWNWARD: a negative value goes away from zero.
        RoundingMode::Downward => a.sgn & inexact,
        // FE_UPWARD
        RoundingMode::Upward => (a.sgn ^ 1) & inexact,
        // FE_TOWARDZERO: the C adds nothing.
        RoundingMode::TowardZero => 0,
    });
    let mut r = *a;
    r.hi = hi.wrapping_shl(ex as u32);
    r.lo = 0;
    if r.hi == 0 {
        r.ex += 1;
        r.hi = 1u64 << 63;
    }
    r
}

/// `dint_tod` of CORE-MATH in the mode `R`: converts a `dint64_t` value to a
/// double. The C's two roundings under `fesetround`, the sum `r + rd` (a
/// double in [1, 2) and the round and sticky bits as a small signed double) and
/// the final product by a power of two, which rounds only for a subnormal
/// result, are [`round_sum`] and [`round_product`]; the subnormal rounding of
/// the integer part is [`subnormalize_dint`]. With [`Nearest`](crate::Nearest) they are the
/// plain operations.
pub(super) fn dint_tod<R: Rounding>(a: &Dint) -> f64 {
    let a = subnormalize_dint::<R>(a);

    let mut r = (a.hi >> 11) | (0x3ffu64 << 52);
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
    let mut rf = round_sum::<R>(f64::from_bits(r), rd);

    let e;
    if a.ex > -1022 {
        // The result is a normal double.
        if a.ex > 1024 {
            if a.ex == 1025 {
                rf *= b(0x4000000000000000); // 0x1p+1
                e = b(0x7fe0000000000000); // 0x1p+1023
            } else {
                rf = b(0x7fefffffffffffff); // 0x1.fffffffffffffp+1023
                e = b(0x7fefffffffffffff);
            }
        } else {
            e = f64::from_bits((((a.ex + 1022) & 0x7ff) as u64) << 52);
        }
    } else if a.ex < -1073 {
        if a.ex == -1074 {
            rf *= b(0x3fe0000000000000); // 0x1p-1
            e = b(0x0000000000000001); // 0x1p-1074
        } else {
            rf = b(0x0000000000000001); // 0x0.0000000000001p-1022
            e = b(0x0000000000000001);
        }
    } else {
        e = f64::from_bits(1u64 << (a.ex + 1073));
    }
    round_product::<R>(rf, e)
}

#[cfg(test)]
mod tests;
