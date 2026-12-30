// Fast 192-bit arithmetic routines.
//
// Copyright (c) 2023-2025 Paul Zimmermann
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
// ExNative translated this file into Rust from src/binary64/atan2pi/tint.h of CORE-MATH at the revision pinned in flake.nix.
// Source map (the same code as src/atan2/tint.rs, from the tint.h of atan2pi, which differs from the one of atan2 in its constants, `tint_tod` and `inv_tint`): `Tint` is `tint_t` with `ZERO`, `ONE`, `ONE_HALF`, `ONE_OVER_PI` (lines 40-70); `mul_tint`, `cmp_tint_abs`, `rshift`, `lshift`, `add_tint` and `tint_fromd` follow; `tint_tod` is lines 355-431 (its report and exit returns the rounded `a` as the error, its last fused multiply-add is in the mode `R`); `inv_tint` is lines 437-480; `div_tint` and `div_tint_d` follow.

//! The 192-bit arithmetic of the accurate path of `cr_atan2pi`.

use crate::b;
use crate::rounding::{Nearest, Rounding, round_fma, round_product, round_sum};

/// `tint_t` of CORE-MATH: (-1)^sgn * (h/2^64 + m/2^128 + l/2^192) * 2^ex.
/// Either h = m = l = 0 (a zero) or the most significant bit of h is 1. In the
/// C, `h` and `m` are also the two halves of the 128-bit integer `_h`, and `l`
/// is `_l`; here [`Tint::hm`] and [`Tint::set_hm`] are that view.
#[derive(Clone, Copy)]
pub(super) struct Tint {
    pub(super) h: u64,
    pub(super) m: u64,
    pub(super) l: u64,
    pub(super) ex: i64,
    pub(super) sgn: u64,
}

impl Tint {
    /// A `tint_t` from the fields of the C's initializer.
    pub(super) const fn new(h: u64, m: u64, l: u64, ex: i64, sgn: u64) -> Tint {
        Tint { h, m, l, ex, sgn }
    }

    /// The C's `_h`: `h` above `m`.
    #[inline(always)]
    fn hm(&self) -> u128 {
        ((self.h as u128) << 64) | self.m as u128
    }

    /// Assigns the C's `_h`.
    #[inline(always)]
    fn set_hm(&mut self, v: u128) {
        self.h = (v >> 64) as u64;
        self.m = v as u64;
    }
}

/// ZERO is a tint_t representation of 0.
const ZERO: Tint = Tint::new(0, 0, 0, -1076, 0);

/// ONE is a tint_t representation of 1.
pub(super) const ONE: Tint = Tint::new(0x8000000000000000, 0, 0, 1, 0);

/// ONE_HALF is a tint_t representation of 1/2.
pub(super) const ONE_HALF: Tint = Tint::new(0x8000000000000000, 0, 0, 0, 0);

/// ONE_OVER_PI is a tint_t representation of 1/pi, with rel. error < 2^-198.59.
pub(super) const ONE_OVER_PI: Tint = Tint::new(
    0xa2f9836e4e441529,
    0xfc2757d1f534ddc0,
    0xdb6295993c439042,
    -1,
    0,
);

/// Multiplies two tint_t numbers, with error < 10 ulps or 2^-187.67 * |r|.
/// (The C writes into `r`, which may be an operand; this returns the result.)
pub(super) fn mul_tint(a: &Tint, b: &Tint) -> Tint {
    let mut r = Tint::new(0, 0, 0, a.ex + b.ex, a.sgn ^ b.sgn);

    let (ah, am, al) = (a.h as u128, a.m as u128, a.l as u128);
    let (bh, bm, bl) = (b.h as u128, b.m as u128, b.l as u128);
    let (rh, rm1, rm2) = (ah * bh, ah * bm, am * bh);
    let (mut rl1, rl2, rl3) = (ah * bl, am * bm, al * bh);
    r.h = (rh >> 64) as u64;
    r.m = rh as u64; // cast to low 64 bits
    // accumulate rm1
    r.l = rm1 as u64; // cast to low 64 bits
    let mut h = (rm1 >> 64) as u64;
    r.m = r.m.wrapping_add(h);
    r.h = r.h.wrapping_add((r.m < h) as u64); // no overflow possible
    // accumulate rm2
    let mut l = rm2 as u64; // cast to low 64 bits
    h = (rm2 >> 64) as u64;
    r.l = r.l.wrapping_add(l);
    let mut cm = (r.l < l) as u64; // carry at r.m
    r.m = r.m.wrapping_add(h);
    r.h = r.h.wrapping_add((r.m < h) as u64); // no overflow possible
    // accumulate rl1+rl2+rl3
    rl1 = (rl1 >> 64) + (rl2 >> 64) + (rl3 >> 64);
    l = rl1 as u64; // cast to low 64 bits
    cm = cm.wrapping_add((rl1 >> 64) as u64);
    r.l = r.l.wrapping_add(l);
    cm = cm.wrapping_add((r.l < l) as u64); // carry at r.m
    // accumulate cm
    r.m = r.m.wrapping_add(cm);
    r.h = r.h.wrapping_add((r.m < cm) as u64);

    // Note: if one of the operands was zero, then r.h = r.m = r.l = 0,
    // and the normalization keeps r=0.
    if r.h >> 63 == 0 {
        // normalize
        r.h = (r.h << 1) | (r.m >> 63);
        r.m = (r.m << 1) | (r.l >> 63);
        r.l <<= 1;
        r.ex -= 1;
    }
    r
}

/// Returns true if a = 0.
#[inline(always)]
fn tint_zero_p(a: &Tint) -> bool {
    a.h == 0
}

/// `cmp`, `cmpu64` and `cmpu128` of CORE-MATH.
#[inline(always)]
fn cmp<T: Ord>(a: T, b: T) -> i32 {
    (a > b) as i32 - (a < b) as i32
}

/// Compares the absolute values of a and b: -1 if |a| < |b|, 0 if equal,
/// +1 if |a| > |b|.
fn cmp_tint_abs(a: &Tint, b: &Tint) -> i32 {
    if tint_zero_p(a) {
        return if tint_zero_p(b) { 0 } else { -1 };
    }
    if tint_zero_p(b) {
        return 1;
    }
    let c = cmp(a.ex, b.ex);
    if c != 0 {
        return c;
    }
    // now a.ex = b.ex
    let c = cmp(a.hm(), b.hm());
    if c != 0 {
        return c;
    }
    cmp(a.l, b.l)
}

/// Shifts right by k bits (only deals with the significand).
fn rshift(a: &mut Tint, b: &Tint, k: i32) {
    let bh = b.hm();
    if k == 0 {
        a.set_hm(bh);
        a.l = b.l;
    } else if k < 64 {
        a.set_hm(bh >> k);
        a.l = (bh << (64 - k)) as u64 | (b.l >> k);
    } else if k == 64 {
        a.set_hm(bh >> k);
        a.l = bh as u64;
    } else if k < 128 {
        a.set_hm(bh >> k);
        a.l = (bh >> (k - 64)) as u64;
    } else if k < 192 {
        a.set_hm(0);
        a.l = (bh >> (k - 64)) as u64;
    } else {
        a.set_hm(0);
        a.l = 0;
    }
}

/// Shifts left by k bits (only deals with the significand).
fn lshift(a: &mut Tint, b: &Tint, k: i32) {
    let bh = b.hm();
    if k == 0 {
        a.set_hm(bh);
        a.l = b.l;
    } else if k < 64 {
        a.set_hm((bh << k) | (b.l >> (64 - k)) as u128);
        a.l = b.l << k;
    } else if k == 64 {
        a.set_hm((bh << k) | b.l as u128);
        a.l = 0;
    } else if k < 128 {
        a.set_hm((bh << k) | ((b.l as u128) << (k - 64)));
        a.l = 0;
    } else if k < 192 {
        a.set_hm((b.l as u128) << (k - 64));
        a.l = 0;
    } else {
        a.set_hm(0);
        a.l = 0;
    }
}

/// The count of leading zero bits of the 192-bit significand of `t`, as the
/// C computes it with `__builtin_clzll`.
#[inline(always)]
fn leading_zeros_192(t: &Tint) -> u64 {
    if t.h != 0 {
        u64::from(t.h.leading_zeros())
    } else if t.hm() != 0 {
        64 + u64::from(t.m.leading_zeros())
    } else {
        128 + u64::from(t.l.leading_zeros())
    }
}

/// Adds two tint_t values, with error bounded by 2 ulps.
pub(super) fn add_tint(a: &Tint, b: &Tint) -> Tint {
    let (mut a, mut b) = (a, b);
    match cmp_tint_abs(a, b) {
        0 => {
            // |a| = |b|, return 0 or 2*a (exact)
            if a.sgn ^ b.sgn != 0 {
                return ZERO;
            }
            let mut r = *a;
            r.ex += 1;
            return r;
        }
        -1 => {
            // |a| < |b|: swap operands, then fall through the case |a| > |b|
            std::mem::swap(&mut a, &mut b);
        }
        _ => {}
    }

    // From now on, |a| > |b| thus a.ex >= b.ex
    let mut t = ZERO;
    let sh = (a.ex - b.ex) as u64;
    rshift(&mut t, b, sh as i32);
    let mut r = ZERO;

    if a.sgn ^ b.sgn != 0 {
        // opposite signs, it's a subtraction
        t.l = a.l.wrapping_sub(t.l);
        let th = a
            .hm()
            .wrapping_sub(t.hm())
            .wrapping_sub(u128::from(t.l > a.l));
        t.set_hm(th);
        let ex = leading_zeros_192(&t);
        if ex <= 1 || sh == 0 {
            // The maximal error of 1 ulp for the neglected low part of b is
            // shifted by ex bits, thus contributes to < 2 ulps. And for sh=0,
            // there is no neglected low part of b, thus the subtraction is
            // exact.
            lshift(&mut r, &t, ex as i32);
            r.ex = a.ex - ex as i64;
        } else {
            // ex >= 2 and sh >= 1: since we had a cancellation of ex bits with
            // the neglected low part of b, we'll have a cancellation of at
            // least ex bits if we don't neglect the low part of b, thus we can
            // shift left a and b/2^sh by ex bits, and subtract. This case
            // (ex >= 2) can only occur when sh=1, since for sh>=2 we have (up
            // to the exponent) a >= 1 and b < 0.5, thus a-b >= 0.5, and the
            // exponent decrease ex is at most 1.
            lshift(&mut t, b, ex.wrapping_sub(sh) as i32);
            lshift(&mut r, a, ex as i32);
            t.l = r.l.wrapping_sub(t.l);
            let th = r
                .hm()
                .wrapping_sub(t.hm())
                .wrapping_sub(u128::from(t.l > r.l));
            t.set_hm(th);
            let ex1 = leading_zeros_192(&t);
            lshift(&mut r, &t, ex1 as i32);
            r.ex = a.ex - (ex + ex1) as i64;
            // Since we shifted b left in this case, there is no neglected bit
            // of b, and the subtraction is exact.
        }
    } else {
        // same signs, it's an addition
        let ah = a.hm();
        let al = a.l;
        r.l = al.wrapping_add(t.l);
        let cl = u64::from(r.l < al);
        let mut rh = ah.wrapping_add(t.hm());
        let mut ch = u64::from(rh < ah);
        rh = rh.wrapping_add(u128::from(cl));
        ch += u64::from(rh < u128::from(cl));
        r.set_hm(rh);
        // up to here, the maximal error is < ulp(r) [shifted part of b]
        if ch != 0 {
            // can be at most 1
            r.ex = a.ex + 1;
            r.l = (rh << 63) as u64 | (r.l >> 1);
            r.set_hm((u128::from(ch) << 127) | (rh >> 1));
            // the maximal error from the shifted part of b is now < 1/2
            // ulp(r), and in addition the low bit of r.l that disappeared
            // might give 1/2 ulp(r), thus the total error is still < ulp(r)
        } else {
            r.ex = a.ex;
        }
        // in the addition case, the error is bounded by ulp(r)
    }
    r.sgn = a.sgn;
    r
}

/// Converts `x` (not NaN, Inf or 0) to a tint_t. This operation is exact.
fn tint_fromd(x: f64) -> Tint {
    let u = x.to_bits();
    let mut a = Tint::new(0, 0, 0, 0, u >> 63);
    let ax = u & 0x7fffffffffffffff;
    let mut e = (ax >> 52) as i64;
    if e != 0 {
        // normal: 1 has e=0x3ff
        a.ex = e - 0x3fe;
        a.h = (1u64 << 63) | (ax << 11);
    } else {
        // subnormal: 2^-1074 has ax=1
        e = i64::from(ax.leading_zeros());
        a.ex = -0x3f2 - e;
        a.h = ax << e;
    }
    a
}

/// `ldexp (1.0, i)` for -1022 <= i <= 1023: the power of two, as bits.
#[inline(always)]
fn ldexp_one(i: i64) -> f64 {
    f64::from_bits(((i + 1023) as u64) << 52)
}

/// The C's `(a->sgn ? -0x1p-1074 : 0x1p-1074) * m` for `m` = 0.5 or 0.75, a
/// product in the mode: `m = 0.5` is a tie in round-to-nearest.
#[inline(always)]
fn tiny_product<R: Rounding>(negative: bool, three_quarters: bool) -> f64 {
    let least = if negative { -b(1) } else { b(1) };
    round_product::<R>(least, if three_quarters { 0.75 } else { 0.5 })
}

/// Converts a to a double with correct rounding in the mode `R`. If err=0, we
/// are converting a double value. Otherwise, err is a bound in ulps on the
/// maximal error on a.l.
///
/// Where the C cannot round correctly, prints the inputs of atan2pi with a
/// request to report them and exits, this finishes the conversion of `a` and
/// returns it as the error: the closest result the accurate path reached. With
/// err=0 the conversion is exact and never an error.
pub(super) fn tint_tod<R: Rounding>(a: &Tint, err: u64) -> Result<f64, f64> {
    if a.ex >= 1025 {
        // overflow: |a| >= 2^1024: the C's 0x1p1023 + 0x1p1023, in the mode
        let m = if a.sgn != 0 {
            -b(0x7fe0000000000000)
        } else {
            b(0x7fe0000000000000)
        };
        return Ok(round_sum::<R>(m, m));
    }
    if a.ex <= -1074 {
        // underflow: |a| < 2^-1074
        if a.ex < -1074 {
            // |a| < 2^-1075
            return Ok(tiny_product::<R>(a.sgn != 0, false));
        }
        // 2^-1075 <= |a| < 2^-1074
        let mid = a.h == (1u64 << 63) && a.m == 0 && a.l == 0;
        // if mid, |a| = 2^-1075
        return Ok(tiny_product::<R>(a.sgn != 0, !mid));
    }
    let mut hh = a.h;
    let mut mm = a.m;
    let mut ll = a.l;
    let mut ex = a.ex as i32;
    let mut low = hh & 0x7ff; // low 11 bits from a.h
    // We can't determine the correct rounding when:
    // (a) a.m = 0 and the low 10 bits of a.h are zero and a.l < err
    // (b) a.m = 111...111 and the low 10 bits of a.h are 1 and
    //     a.l > 2^64 - err
    // (The C prints the inputs and exits here; the rest of the conversion is
    // the closest result, returned as the error.)
    let undecided = (mm == 0 || !mm == 0)
        && ((mm == 0 && (low == 0 || low == 0x400) && ll < err)
            || (!mm == 0 && (low == 0x3ff || low == 0x7ff) && !ll < err));
    let subnormal = ex <= -1022;
    if subnormal {
        // subnormal case
        let sh = -1021 - ex; // 1 <= sh <= 52
        ll = (mm << (64 - sh)) | (ll >> sh);
        mm = (hh << (64 - sh)) | (mm >> sh);
        hh >>= sh;
        low = hh & 0x7ff;
        ex += sh;
    }
    let h = (hh >> 11) as f64; // significant bits from a.h
    // If err=0, we are converting a double value, thus low=0, and the
    // conversion is exact.
    let l = if err == 0 {
        0.0
    } else if low < 0x400 {
        0.25 // round to zero
    } else if low > 0x400 {
        0.75 // round away
    } else if mm == 0 && ll == 0 {
        0.5 // middle case
    } else {
        0.75 // round away
    };
    // BEGIN GENERATED S from atan2pi/tint.h S (tools/tables)
    const S: [f64; 2] = [b(0x3ff0000000000000), b(0xbff0000000000000)];
    // END GENERATED S
    let s = S[a.sgn as usize];
    // The C's fused multiply-add rounds in the mode (h is below 2^53, so that
    // adding the fraction l rounds to the grid of h), and so does its last
    // product, which for a subnormal result rounds to the grid of the
    // subnormals: both are the C's operations, in the mode.
    let mut h = round_fma::<R>(l, s, s * h);
    h *= b(0x3cb0000000000000);
    // now -1021 <= ex <= 1024, thus 2^(ex-1) does not underflow/overflow
    let r = round_product::<R>(h, ldexp_one(i64::from(ex - 1)));
    if undecided { Err(r) } else { Ok(r) }
}

/// Returns an approximation of 1/A, assuming A is not zero. Assuming
/// 1 <= r <= 2, the absolute error is bounded by 2^-103.9. In terms of ulp,
/// it is bounded by 2^87.1 * ulp(r).
fn inv_tint(a_in: &Tint) -> Tint {
    let (Ok(a) | Err(a)) = tint_tod::<Nearest>(a_in, 0); // exact (err=0 never fails)
    // To simplify the error analysis, we assume 0.5 <= a < 1
    // BEGIN GENERATED SCALE from atan2pi/tint.h scale (tools/tables)
    const SCALE: [f64; 2] = [b(0x3fd0000000000000), b(0x4340000000000000)];
    // END GENERATED SCALE
    // BEGIN GENERATED LSCALE from atan2pi/tint.h lscale (tools/tables)
    const LSCALE: [i64; 2] = [-2, 53];
    // END GENERATED LSCALE
    let i = usize::from(a.abs() < 1.0);
    // If |a| < 1, we scale to a' = a*2^53, so that |a'| is in the range
    // [2^-1021, 2^-969], and 1/a' does not overflow nor underflow. Otherwise
    // we scale to a' = a/4, so that 1/4 < |a'| < 2^1022, and 1/a' does not
    // underflow nor overflow.
    let a = a * SCALE[i];
    let mut r = tint_fromd(1.0 / a); // accurate to about 53 bits
    r.ex += LSCALE[i];
    // We have 1 <= r <= 2, with |r - 1/a| < ulp(r) = 2^-52.
    // We use Newton's iteration: r1 = r0 + r0*(1-a*r0).
    // Let e0 = 1-a*r0 and e1 = 1-a*r1 then we have e1 = e0^2.
    // Since a < 1 and |r - 1/a| < 2^-52 we have e0 < 2^-52 thus e1 < 2^-104.
    let mut q = mul_tint(a_in, &r); // approximates a*r
    // The rounding error in mul_tint is bounded by 10 ulps (on 192 bits),
    // and a*r < 2, thus we have |q - ar| < 10*2^-191 < 2^-187.
    // This error is multiplied by r below, thus contributes to < 2^-186.
    q.sgn = 1 - q.sgn; // -a*r
    q = add_tint(&ONE, &q); // approximates 1-a*r
    // The rounding error in add_tint is bounded by 2 ulps (on 192 bits),
    // and we have |round(1-a*r)| < 2^-51 thus this is bounded by 2*2^-243
    // = 2^-242. This error is multiplied by r below, thus contributes to
    // < 2^-241.
    q = mul_tint(&r, &q); // approximates r*(1-a*r)
    // Since |q_in| < 2^-51 and r <= 2, we have |q| < 2^-50, and the rounding
    // error on mul_tint is bounded by 10 ulps (on 192 bits), it is bounded
    // by 10*2^-242 < 2^-238.
    add_tint(&r, &q)
    // The rounding error in add_tint is bounded by 2 ulps (on 192 bits),
    // and we have |r| <= 2, thus it is bounded by 2*2^-191 = 2^-190.
    // The total error on r is bounded by 2^-104 for the mathematical error
    // and 2^-186 + 2^-241 + 2^-238 + 2^-190 < 2^-185 for the rounding errors,
    // thus by 2^-103.9. Since 1 <= r <= 2, this is bounded by 2^87.1 * ulp(r).
}

/// Returns an approximation of b/a, assuming a is not zero, with relative
/// error bounded by 2^-185.53.
pub(super) fn div_tint(b: &Tint, a: &Tint) -> Tint {
    // to simplify the error analysis, we assume 0.5 <= a, b < 1
    let y = inv_tint(a); // |Y - 1/a| < 2^-103.9, with Y <= 2
    let r = mul_tint(&y, b); // r approximates b/a
    // The rounding error of mul_tint is at most 10 ulps, thus since r <= 2
    // this corresponds to < 2^187: |r - Y*b| < 2^187. Now |Y - 1/a|,
    // thus |r - b/a| <= |r - Y*b| + b*|Y-1/a| < 2^187 + 2^-103.9 < 2^-103.89.
    // We use Karp-Markstein's trick: r1 = r0 + y*(b-a*r0).
    // Let e0 = b-a*r0 and e1 = b-a*r1, we have e1 = e0*(1-a*y).
    // Since |Y - 1/a| < 2^-103.9 and a < 1 we have |1-a*y| < 2^-103.9.
    // Since |r - b/a| < 2^-103.89 and a < 1 we have |e0| < 2^-103.89.
    // This gives |e1| < 2^-103.89 * 2^-103.9 < 2^-207.
    let mut z = mul_tint(a, &r); // approximates a*r
    // We have |z| <= 2 and the rounding error is bounded by 10 ulps,
    // thus < 2^-187.67. This error is multiplied by Y <= 2 below,
    // thus contributes to < 2^-186.67.
    z.sgn = 1 - z.sgn; // -a*r
    z = add_tint(b, &z); // approximates b-a*r
    // Since |b-a*r| < 2^-103.89, and |Zin-ar| < 2^-186.67, we have
    // |b-Zin| < 2^-103.89 + 2^-186.67 < 2^-103.88, thus since the
    // rounding error is at most 2 ulps, it is < 2*2^-295 = 2^-294.
    // This error is multiplied by Y <= 2 below, thus contributes to < 2^-293.
    z = mul_tint(&y, &z); // approximates y*(b-a*r)
    // Since Y <= 2 and |Zin| < 2^-103.88, we have |Z| < 2^-102.88.
    // The rounding error of mul_tint is thus bounded by 10*ulp(2^-102.88)
    // = 10 * 2^-294 < 2^-290.67.
    add_tint(&r, &z)
    // Since r <= 2, and the rounding error is bounded by 2 ulps,
    // it is bounded by 2 * ulp(1.5) = 2 * 2^-191 = 2^-190.
    // The total error is bounded by 2^-207 for the mathematical error e1 and
    // 2^-186.67 + 2^-293 + 2^-290.67 + 2^-190, which gives a bound of
    // 2^-186.53 for 1/2 <= r <= 2, thus a relative error < 2^185.53.
}

/// The same as div_tint, taking doubles, same relative error bound of 2^185.53.
pub(super) fn div_tint_d(b: f64, a: f64) -> Tint {
    // Keep the reciprocal in the normal range when both inputs are tiny.
    let scale = if a.is_subnormal() && b.is_subnormal() {
        f64::from_bits(0x43f0000000000000)
    } else {
        1.0
    };
    let a = tint_fromd(a * scale);
    let b = tint_fromd(b * scale);
    div_tint(&b, &a)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rounding::{Downward, Upward};

    /// `tint_tod` gives up where the C prints a request to report the input and exits: a value
    /// whose low 10 bits of `h` are zero, `m` is zero and `l` is below the error bound is within
    /// that error of a double or of the middle of two (the case (a) of its comment), and the same
    /// for a value just below such a point (case (b)); anything else is decided.
    #[test]
    fn tint_tod_gives_up_where_the_rounding_cannot_be_established() {
        // (a): h = 1.0 + 2^-52 exactly on the middle bit pattern, m = 0, l = 5 < err = 683.
        let hard = Tint::new(0x8000_0000_0000_0400, 0, 5, 1, 0);
        assert!(tint_tod::<Nearest>(&hard, 683).is_err());
        // The same with l above the bound is decided, and so is an exact conversion (err = 0).
        let easy = Tint::new(0x8000_0000_0000_0400, 0, 700, 1, 0);
        assert!(tint_tod::<Nearest>(&easy, 683).is_ok());
        assert!(tint_tod::<Nearest>(&hard, 0).is_ok());
        // (b): m all ones, the low 10 bits of h ones, and ~l below the bound.
        let hard_below = Tint::new(0x8000_0000_0000_03ff, !0, !3, 1, 0);
        assert!(tint_tod::<Nearest>(&hard_below, 683).is_err());
        // Where it gives up, the closest result is still returned as the error.
        let (Ok(r) | Err(r)) = tint_tod::<Nearest>(&hard, 683);
        assert_eq!(r, 1.0 + f64::EPSILON);
    }

    /// The conversion of `h + l/2^64` with a fraction below the middle rounds down to nearest and
    /// toward zero and up in the upward mode, the mirror for a negative value and downward, and a
    /// subnormal result is rounded to the grid in the mode (not by the plain product).
    #[test]
    fn tint_tod_rounds_in_the_mode() {
        // 1 + 2^-53 * 0.25 (below the middle) and 1 + 3 * 2^-53 (above), positive and negative.
        let below = Tint::new(0x8000_0000_0000_0100, 0, 1, 1, 0);
        let above = Tint::new(0x8000_0000_0000_0600, 0, 1, 1, 0);
        assert_eq!(tint_tod::<Nearest>(&below, 683), Ok(1.0));
        assert_eq!(tint_tod::<Upward>(&below, 683), Ok(1.0 + f64::EPSILON));
        assert_eq!(tint_tod::<Downward>(&below, 683), Ok(1.0));
        assert_eq!(tint_tod::<Nearest>(&above, 683), Ok(1.0 + f64::EPSILON));
        let negative = Tint::new(0x8000_0000_0000_0100, 0, 1, 1, 1);
        assert_eq!(tint_tod::<Upward>(&negative, 683), Ok(-1.0));
        assert_eq!(
            tint_tod::<Downward>(&negative, 683),
            Ok(-1.0 - f64::EPSILON)
        );
        // A subnormal value (0.65625 2^-1070, a little above 21 units of 2^-1074): the
        // fraction is dropped or rounded up to the grid by the mode.
        let tiny = Tint::new(0xa800_0000_0000_0000, 0x1234, 1, -1070, 0);
        let (down, up) = (
            tint_tod::<Downward>(&tiny, 683).unwrap(),
            tint_tod::<Upward>(&tiny, 683).unwrap(),
        );
        assert_eq!(up.to_bits(), down.to_bits() + 1);
    }
}
