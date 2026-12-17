// Correctly-rounded power function for two binary64 values.
//
// Copyright (c) 2022-2025 CERN.
// Author: Tom Hubrecht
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
// ExNative translated this file into Rust from src/binary64/log2p1/dint_log2p1.h of CORE-MATH at the pinned revision 2a0cf1c8ae22c36ac3e6877ecad88447d8b18b1d.
// Source map: `Dint` is `dint64_t` (lines 91-96); `addu_128` is lines 66-73; `subu_128` is lines 75-83; `cmp` and `cmpu` are lines 85-87; `cp_dint` is lines 124-129 (a copy of the value); `cmp_dint` is lines 131-135; `add_dint` is lines 138-205; `mul_dint` is lines 207-233; `mul_dint_2` is lines 235-265; `dint_fromd` is lines 283-292 (with `fast_extract`, lines 273-281, inlined); `inv_dint` is lines 302-315 and `div_dint` lines 317-324.

//! The `dint64_t` arithmetic of the accurate path of `cr_log2p1`: a 128-bit
//! significand, an exponent and a sign.

use super::dint_tables::{ONE, ZERO};
use crate::rounding::{Rounding, round_div};

/// `dint64_t`: `(-1)^sgn * (hi + lo/2^64) * 2^(ex - 63)`.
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

/// The `uint128_t` of the C (`u128` here) from its halves.
#[inline(always)]
fn wide(h: u64, l: u64) -> u128 {
    ((h as u128) << 64) | l as u128
}

/// `addu_128`: the sum of two 128-bit integers, and whether it overflowed.
#[inline(always)]
fn addu_128(a: u128, b: u128) -> (u128, bool) {
    let (ah, al) = ((a >> 64) as u64, a as u64);
    let (bh, bl) = ((b >> 64) as u64, b as u64);
    let rl = al.wrapping_add(bl);
    let rh = ah.wrapping_add(bh).wrapping_add((rl < al) as u64);
    // Return the overflow
    (wide(rh, rl), if rh == ah { rl < al } else { rh < ah })
}

/// `subu_128`: the difference of two 128-bit integers, and whether it underflowed.
#[inline(always)]
fn subu_128(a: u128, b: u128) -> (u128, bool) {
    let (ah, al) = ((a >> 64) as u64, a as u64);
    let c = 0u128.wrapping_sub(b);
    let (ch, cl) = ((c >> 64) as u64, c as u64);
    let rl = al.wrapping_add(cl);
    let rh = ah.wrapping_add(ch).wrapping_add((rl < al) as u64);
    // Return the underflow
    (wide(rh, rl), if ah != rh { rh > ah } else { rl > al })
}

#[inline(always)]
fn cmp(a: i64, b: i64) -> i32 {
    (a > b) as i32 - (a < b) as i32
}

#[inline(always)]
fn cmpu(a: u64, b: u64) -> i32 {
    (a > b) as i32 - (a < b) as i32
}

#[inline(always)]
fn cmp_dint(a: &Dint, b: &Dint) -> i32 {
    if cmp(a.ex, b.ex) != 0 {
        cmp(a.ex, b.ex)
    } else if cmpu(a.hi, b.hi) != 0 {
        cmpu(a.hi, b.hi)
    } else {
        cmpu(a.lo, b.lo)
    }
}

/// `add_dint`: the sum of two `dint64_t` values.
pub(super) fn add_dint(a: &Dint, b: &Dint) -> Dint {
    if (a.hi | a.lo) == 0 {
        return *b;
    }

    if (b.hi | b.lo) == 0 {
        return *a;
    }

    match cmp_dint(a, b) {
        0 => {
            if (a.sgn ^ b.sgn) != 0 {
                return ZERO;
            }

            let mut r = *a;
            r.ex = r.ex.wrapping_add(1);
            return r;
        }
        -1 => return add_dint(b, a),
        _ => {}
    }

    // From now on, |A| > |B|
    let a_wide = wide(a.hi, a.lo);
    let mut b_wide = wide(b.hi, b.lo);
    let mut m_ex = a.ex;

    if a.ex > b.ex {
        // The C's `int sh`.
        let sh = a.ex.wrapping_sub(b.ex) as i32;
        // round to nearest
        if sh <= 128 {
            b_wide = b_wide.wrapping_add(0x1 & (b_wide >> (sh - 1)));
        }
        if sh < 128 {
            b_wide >>= sh;
        } else {
            b_wide = 0;
        }
    }

    let mut c_wide;
    let sgn = a.sgn;

    if (a.sgn ^ b.sgn) != 0 {
        // a and b have different signs C = A + (-B)
        (c_wide, _) = subu_128(a_wide, b_wide);
    } else {
        let overflow;
        (c_wide, overflow) = addu_128(a_wide, b_wide);
        if overflow {
            c_wide = c_wide.wrapping_add((c_wide as u64 & 0x1) as u128);
            c_wide = (1u128 << 127) | (c_wide >> 1);
            m_ex = m_ex.wrapping_add(1);
        }
    }

    let (ch, cl) = ((c_wide >> 64) as u64, c_wide as u64);
    let ex: u64 = if ch != 0 {
        ch.leading_zeros() as u64
    } else {
        64u64.wrapping_add(if cl != 0 {
            cl.leading_zeros() as u64
        } else {
            a.ex as u64
        })
    };
    c_wide <<= ex;

    Dint {
        sgn,
        hi: (c_wide >> 64) as u64,
        lo: c_wide as u64,
        ex: m_ex.wrapping_sub(ex as i64),
    }
}

/// `mul_dint`: the product of two `dint64_t` numbers, with 126 bits of accuracy.
pub(super) fn mul_dint(a: &Dint, b: &Dint) -> Dint {
    let mut t = (a.hi as u128) * (b.hi as u128);
    let m1 = (a.hi as u128) * (b.lo as u128);
    let m2 = (a.lo as u128) * (b.hi as u128);

    let (m, carry) = addu_128(m1, m2);
    t = wide(((t >> 64) as u64).wrapping_add(carry as u64), t as u64);
    t = t.wrapping_add((m >> 64) as u64 as u128);

    // Ensure that r->hi starts with a 1
    let ex = (((t >> 64) as u64) >> 63 == 0) as u64;
    if ex != 0 {
        t <<= 1;
    }

    t = t.wrapping_add(((m as u64) >> 63) as u128);

    // Exponent and sign
    Dint {
        hi: (t >> 64) as u64,
        lo: t as u64,
        ex: a
            .ex
            .wrapping_add(b.ex)
            .wrapping_sub(ex as i64)
            .wrapping_add(1),
        sgn: a.sgn ^ b.sgn,
    }
}

/// `mul_dint_2`: the product of an integer and a `dint64_t` value.
pub(super) fn mul_dint_2(b: i64, a: &Dint) -> Dint {
    if b == 0 {
        return ZERO;
    }

    let c: u64 = if b < 0 {
        b.wrapping_neg() as u64
    } else {
        b as u64
    };
    let sgn = if b < 0 { (a.sgn == 0) as u64 } else { a.sgn };

    let mut t = (a.hi as u128) * (c as u128);

    let mut m: i32 = if (t >> 64) as u64 != 0 {
        ((t >> 64) as u64).leading_zeros() as i32
    } else {
        64
    };
    t <<= m;

    // Will pose issues if b is too large but for now we assume it never happens
    // TODO: FIXME
    let mut l = (a.lo as u128) * (c as u128);
    l = (l << (m - 1)) >> 63;

    let (sum, overflow) = addu_128(l, t);
    t = sum;
    if overflow {
        t = t.wrapping_add(t & 0x1);
        t = (1u128 << 127) | (t >> 1);
        m -= 1;
    }

    Dint {
        sgn,
        hi: (t >> 64) as u64,
        lo: t as u64,
        ex: a.ex.wrapping_add(64).wrapping_sub(m as i64),
    }
}

/// `dint_fromd`: a `dint64_t` value from a double (`fast_extract` inlined).
pub(super) fn dint_fromd(x: f64) -> Dint {
    let bits = x.to_bits();
    let mut ex = ((bits >> 52) & 0x7ff) as i64;
    let mut hi = (bits & (!0u64 >> 12)).wrapping_add(if ex != 0 { 1u64 << 52 } else { 0 });
    ex -= 0x3ff;

    let t = if hi != 0 { hi.leading_zeros() } else { 0 };

    let sgn = (x < 0.0) as u64;
    hi <<= t;
    ex -= if t > 11 { t - 12 } else { 0 } as i64;
    Dint { hi, lo: 0, ex, sgn }
}

/// `inv_dint`: an approximation of `1/a`, assuming `a` is not zero.
pub(super) fn inv_dint<R: Rounding>(a: f64) -> Dint {
    // we convert 4/a and divide by 4 to avoid a spurious underflow
    let mut r = dint_fromd(round_div::<R>(4.0, a)); // accurate to about 53 bits, the C's division in the mode
    r.ex -= 2;
    // we use Newton's iteration: r -> r + r*(1-a*r)
    let a_neg = dint_fromd(-a);
    let mut q = mul_dint(&a_neg, &r); // -a*r
    q = add_dint(&ONE, &q); // 1-a*r
    q = mul_dint(&r, &q); // r*(1-a*r)
    add_dint(&r, &q)
}

/// `div_dint`: an approximation of `b/a`, assuming `a` is not zero.
pub(super) fn div_dint<R: Rounding>(b: f64, a: f64) -> Dint {
    let r = inv_dint::<R>(a);
    let big_b = dint_fromd(b);
    mul_dint(&r, &big_b)
}
