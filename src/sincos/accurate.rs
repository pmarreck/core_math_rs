// Correctly-rounded sincos for binary64 value.
//
// Copyright (c) 2026 Alexei Sibidanov <sibid@uvic.ca> and Paul Zimmermann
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
// ExNative translated this file into Rust from src/binary64/sincos/sincos.c of CORE-MATH at the pinned revision 2a0cf1c8ae22c36ac3e6877ecad88447d8b18b1d.
// Source map: `u128_tod` is sincos.c lines 98-124, `mhuu` is `mhUU` (lines 180-190), `eval_ps` is `evalPS` (lines 192-213), `eval_pc` is `evalPC` (lines 215-227), `reduce_large` is lines 229-263 (in `mod.rs`), `reduce_large_acc` is lines 566-614, `exceptions` is lines 797-807, `sincos_large_accurate` is lines 812-896 and `sin_small_accurate` is lines 898-917. Rounding modes (`sincos_with`): the integer arithmetic of the accurate paths does not depend on the mode; the C's last addition of `u128_tod` (`a + b`), the sums of `exceptions` and every floating-point operation of `sin_small_accurate` are the helpers of src/rounding.rs, so that they round as the C does under `fesetround`, and the functions are generic over the mode.

//! The accurate paths of `cr_sincos`, with the rounding mode `R`.

use super::accurate_tables::{C2U, PC, PS, S1U, S2U};
use super::tables::T;
use crate::b;
use crate::fma::fma;
use crate::rounding::{Rounding, round_product, round_sum};

/// `u128_tod` of CORE-MATH: rounds (-1)^s r/2^128 to a double, for r non-zero
/// and not in the subnormal range.
///
/// The final addition `a + b` rounds in the mode `R`: `a` is the upper 53 bits
/// and `b` a quarter or half of the next place and more, so the sum is the
/// double below or above the exact value, as the mode chooses.
#[inline(always)]
fn u128_tod<R: Rounding>(r: u128, s: usize) -> f64 {
    // Since the smallest distance from a binary64 number to a multiple of pi/2
    // is 2^-60.888, sh <= 60: r >> 64 cannot be 0.
    let sh = u64::from(((r >> 64) as u64).leading_zeros());
    let h = (r >> (75 - sh)) as u64; // upper 53 non-zero bits
    let rbit = ((r >> (74 - sh)) & 1) as usize; // round bit
    // BEGIN GENERATED SGN from sincos/sincos.c Sgn (tools/tables)
    const SGN: [f64; 2] = [b(0x3ca0000000000000), b(0xbca0000000000000)];
    // END GENERATED SGN
    // Scale by 2^-sh.
    let v = b(SGN[s].to_bits().wrapping_sub(sh << 52));
    // BEGIN GENERATED LOW from sincos/sincos.c Low (tools/tables)
    const LOW: [f64; 2] = [b(0x3fd8000000000000), b(0x3fe8000000000000)];
    // END GENERATED LOW
    let a = h as f64 * v;
    let bb = LOW[rbit] * v;
    round_sum::<R>(a, bb)
}

/// `mhUU` of CORE-MATH: the high 128 bits of the product of two 128-bit
/// numbers, up to the carries of the low parts.
#[inline(always)]
fn mhuu(a: u128, b: u128) -> u128 {
    let (ah, al) = ((a >> 64) as u64, a as u64);
    let (bh, bl) = ((b >> 64) as u64, b as u64);
    let ahbh = u128::from(ah) * u128::from(bh);
    let ahbl = u128::from(ah) * u128::from(bl);
    let albh = u128::from(al) * u128::from(bh);
    ahbh.wrapping_add((ahbl >> 64).wrapping_add(albh >> 64))
}

/// `evalPS` of CORE-MATH: `Sr` such that `Sr/2^128` approximates sin2pi(r) for
/// 0 <= r < 2^-14, where `u/2^128` approximates r' = 8r, `u2/2^128` r'^2,
/// `u4/2^128` r'^4 and `u2h` is floor(u2/2^64).
#[inline(always)]
fn eval_ps(u: u128, u2: u128, u2h: u128, u4: u128) -> u128 {
    // Estrin's scheme: the degree-{1,3} part and the degree-{5,7} part
    // multiplied by r^4.
    let sh = PS[2].wrapping_sub(PS[3].wrapping_mul(u2h));
    let sh = mhuu(sh, u4);
    let s = mhuu(PS[1], u2);
    let s = PS[0].wrapping_sub(s);
    let s = s.wrapping_add(sh);
    mhuu(s, u) // multiply by r
}

/// `evalPC` of CORE-MATH: `Cr` such that `Cr/2^128` approximates cos2pi(r).
#[inline(always)]
fn eval_pc(u2: u128, u2h: u128, u4: u128) -> u128 {
    let sh = PC[3].wrapping_sub(u2h.wrapping_mul(PC[4]));
    let sh = PC[2].wrapping_sub(mhuu(sh, u2));
    let s = mhuu(PC[1], u2);
    let s = PC[0].wrapping_sub(s);
    s.wrapping_add(mhuu(sh, u4))
}

/// `reduce_large_acc` of CORE-MATH: the argument reduction of the accurate
/// path. Returns `(r, neg, k)` such that x/(2pi) mod 1 = k/2^13 + r/2^128 + eps
/// with |r/2^128| <= 2^-14 and 0 <= eps < 2^-127.999; `neg` is whether the
/// reduced argument is negative.
#[inline(always)]
fn reduce_large_acc(x: f64) -> (u128, bool, u64) {
    let t = x.to_bits();
    let e = ((t >> 52) & 0x7ff) as i32; // 1054 <= e <= 2046
    let m = (1u64 << 52) | (t & 0xfffffffffffff);
    // x = m * 2^(e-1075)
    let i = -1 + (e - 947) / 64; // i = ceil((e-1074)/64), 0 <= i <= 16
    let f = ((e - 1011) & 0x3f) as u32;
    // Shift the table entries.
    let mut v0 = if i >= 0 { T[i as usize] } else { 0 };
    let mut v1 = T[(i + 1) as usize];
    let mut v2 = T[(i + 2) as usize];
    if f != 0 {
        v0 = (v0 << f) | (v1 >> (64 - f));
        v1 = (v1 << f) | (v2 >> (64 - f));
        v2 = (v2 << f) | (T[(i + 3) as usize] >> (64 - f));
    }
    // m*v0 contributes 64 bits to the fractional part of x/(2pi), from weight
    // 2^-1 to 2^-64, m*v1 53+64 bits from 2^-12 to 2^-128 and m*v2 53+64 bits
    // from 2^-76 to 2^-192; the ignored part contributes less than 2^-139.
    let u = u128::from(v1) | (u128::from(v0) << 64);
    let u = u128::from(m).wrapping_mul(u);
    let v = u128::from(m).wrapping_mul(u128::from(v2));
    let mut u = u.wrapping_add(v >> 64); // the contribution of m*v2 from 2^-76 to 2^-128
    let mut k = (u >> (128 - 13)) as u64;
    const MASK: u128 = 0x0007ffffffffffff_ffffffffffffffff;
    u &= MASK; // ignore the leading 13 bits
    // Round k to nearest to have |r/2^128| < 2^-14.
    let neg = (u >> 114) != 0;
    if neg {
        // Add 1 to k and subtract 1/2^13 from r.
        k = (k + 1) & ((1 << 13) - 1);
        u = MASK.wrapping_add(1).wrapping_sub(u);
    }
    (u, neg, k)
}

/// `exceptions` of CORE-MATH: the arguments whose cosine has many identical
/// bits after the round bit, which the integer path rounds wrongly; `ret` is
/// its result for the others.
#[inline(always)]
fn exceptions<R: Rounding>(x: f64, ret: f64) -> f64 {
    let ax = x.abs();
    if ax == b(0x3e88000000000009) {
        // cos(x) has 88 identical bits after round bit
        return round_sum::<R>(b(0x3fefffffffffff70), b(0x370b56666666666c));
    }
    if ax == b(0x3e98000000000024) {
        // cos(x) has 82 identical bits after round bit
        return round_sum::<R>(b(0x3feffffffffffdc0), b(0x376b56666666667e));
    }
    if ax == b(0x3ea8000000000090) {
        // cos(x) has 76 identical bits after round bit
        return round_sum::<R>(b(0x3feffffffffff700), b(0x37cb5666666666c4));
    }
    if ax == b(0x3eb20000000000f3) {
        // cos(x) has 72 identical bits after round bit
        return round_sum::<R>(b(0x3fefffffffffebc0), b(0x38037642666666fd));
    }
    ret
}

/// `sincos_large_accurate` of CORE-MATH: the accurate path for |x| >= 2^-16,
/// for the sine (`want_s`) and the cosine (`want_c`) of `x` (the C's `s` and
/// `c` pointers, each null or not): the result is `(sin, cos)`, with 0 for
/// one that is not wanted.
///
/// As in the C, it is called for one of them: when both are wanted, the cosine
/// is made from the sine's already combined values, which the C never does.
#[inline(never)]
#[cold]
pub(super) fn sincos_large_accurate<R: Rounding>(x: f64, want_s: bool, want_c: bool) -> (f64, f64) {
    let (r, neg, k) = reduce_large_acc(x);
    let r = r << 3; // replace r by 8r
    let u2 = mhuu(r, r);
    let u4 = mhuu(u2, u2);
    let u2h = u2 >> 64;

    // x/(2pi) mod 1 = k/2^13 + r + eps with |r| <= 2^-14 and 0 <= eps < 2^-127.999
    // then sin(x) ~ sin(pi k/2^12 + 2 pi r)
    //             ~ sin(pi k/2^12) cos(2 pi r) + cos(pi k/2^12) sin(2 pi r)
    // Write k = 2^12 s + 2^6 i1 + i2, t1 = pi i1/2^6 and t2 = pi i2/2^12 then
    // sin(pi k/2^12) = (-1)^s [sin(t1) cos(t2) + cos(t1) sin(t2)] and
    // cos(pi k/2^12) = (-1)^s [cos(t1) cos(t2) - sin(t1) sin(t2)].
    let mut sbit: usize = if x > 0.0 { 0 } else { 1 };
    let mut cbit = ((k >> 12) & 1) as usize;
    sbit ^= cbit;
    let i1 = ((k >> 6) & 0x3f) as usize;
    let i2 = (k & 0x3f) as usize;

    // Approximate |sin(z)| in s1u/2^128.
    let s1 = if i1 <= 32 { S1U[i1] } else { S1U[64 - i1] }; // sin(pi-x) = sin(x)
    // Since cos(x) = sin(x+pi/2), |C1u[i1]| = |S1u[(i1+32) mod 64]|.
    let c1 = if i1 <= 32 { S1U[32 - i1] } else { S1U[i1 - 32] };
    let s1u = mhuu(s1, C2U[i2]);
    let t = mhuu(c1, S2U[i2]);
    // If i1 >= 32, t has to be subtracted: s1u +/- t approximates
    // sin(z = t1+t2) >= 0 for 0 <= z < pi.
    let mut s1u = if i1 < 32 {
        s1u.wrapping_add(t)
    } else {
        s1u.wrapping_sub(t)
    };

    // Approximate cos(z) in c1u/2^128.
    let c1u = mhuu(c1, C2U[i2]);
    let t = mhuu(s1, S2U[i2]);
    let mut c1u = if i1 < 32 {
        c1u.wrapping_sub(t)
    } else {
        c1u.wrapping_add(t)
    };

    let sr = eval_ps(r, u2, u2h, u4); // Sr/2^128 approximates |sin(2 pi r)|
    let cr = eval_pc(u2, u2h, u4); // Cr/2^128 approximates cos(2 pi r)

    let (mut sine, mut cosine) = (0.0, 0.0);
    if want_s {
        // Now combine: sin(x) ~ s1 C + c1 S.
        s1u = mhuu(s1u, cr);
        c1u = mhuu(c1u, sr);
        // s1u/2^128 approximates sin(z) cos(r) >= 0, while c1u/2^128
        // approximates cos(z) sin(r), where cos(z) > 0 for i1 < 32 and
        // cos(z) <= 0 for i1 >= 32, and sin(r) has the sign of r.
        if (i1 < 32) ^ neg {
            // cos(z) * r > 0
            s1u = s1u.wrapping_add(c1u);
        } else if s1u < c1u {
            s1u = c1u.wrapping_sub(s1u);
            sbit ^= 1;
        } else {
            s1u = s1u.wrapping_sub(c1u);
        }
        sine = u128_tod::<R>(s1u, sbit);
    }
    if want_c {
        // Now combine: cos(x) ~ c1 C - s1 S.
        c1u = mhuu(c1u, cr);
        s1u = mhuu(s1u, sr);
        // c1u/2^128 approximates cos(z) cos(r), where cos(z) > 0 for i1 < 32
        // and cos(z) <= 0 for i1 >= 32; s1u/2^128 approximates sin(z) sin(r),
        // which has the sign of r.
        if (i1 >= 32) ^ neg {
            // cos(z) * r < 0
            c1u = c1u.wrapping_add(s1u);
        } else if c1u <= s1u {
            c1u = s1u.wrapping_sub(c1u);
            cbit ^= 1;
        } else {
            c1u = c1u.wrapping_sub(s1u);
        }
        // if i1 >= 32, cos(z) <= 0 thus we should exchange signs
        let ret = u128_tod::<R>(c1u, cbit ^ usize::from(i1 >= 32));
        let d = (c1u as u64).wrapping_add(5);
        cosine = if d <= 3 { exceptions::<R>(x, ret) } else { ret };
    }
    (sine, cosine)
}

/// `sin_small_accurate` of CORE-MATH: the accurate path of the sine for
/// |x| < 2^-16, with every operation rounded in the mode `R`, as the C's are
/// under `fesetround`. The fused multiply-add of the product's error is exact
/// in every mode.
///
/// It is reached for 2^-27 < |x| < 2^-16 only, so that every product is far
/// above the 2^-969 that the helpers need (the least is x*x, at 2^-54).
#[inline(never)]
#[cold]
pub(super) fn sin_small_accurate<R: Rounding>(x: f64) -> f64 {
    // x + (c3h+c3l) x^3 + c5 x^5 approximates sin(x) on [0, 2^-16] with
    // relative error < 2^-112.743; c3h = c[0], c3l = c[1] and c5 = c[2].
    // BEGIN GENERATED C from sincos/sincos.c c (tools/tables)
    const C: [f64; 3] = [
        b(0xbfc5555555555555),
        b(0xbc655554b00de7e8),
        b(0x3f81111111108480),
    ];
    // END GENERATED C
    let x2h = round_product::<R>(x, x);
    let x2l = fma(x, x, -x2h);
    let mut h = round_product::<R>(C[2], x2h); // relative error less than ulp(c5 x^4)/ulp(x) ~ 2^-123
    h = round_sum::<R>(h, C[1]); // relative error less than ulp(c3l x^2)/ulp(x) ~ 2^-141
    let (h, l) = fasttwosum::<R>(C[0], h);
    let (h, l) = muldd::<R>(h, l, x2h, x2l);
    let (h, l) = muldd::<R>(h, l, x, 0.0);
    let (h, t) = fasttwosum::<R>(x, h);
    let l = round_sum::<R>(l, t);
    round_sum::<R>(h, l)
}

/// `fasttwosum` of CORE-MATH in the mode `R`: the sum and its error.
#[inline(always)]
fn fasttwosum<R: Rounding>(x: f64, y: f64) -> (f64, f64) {
    let s = round_sum::<R>(x, y);
    let z = round_sum::<R>(s, -x);
    (s, round_sum::<R>(y, -z))
}

/// `muldd` of CORE-MATH in the mode `R`: the product of two double-doubles.
#[inline(always)]
fn muldd<R: Rounding>(xh: f64, xl: f64, ch: f64, cl: f64) -> (f64, f64) {
    let ahhh = round_product::<R>(xh, ch);
    let cross = round_sum::<R>(round_product::<R>(xh, cl), round_product::<R>(xl, ch));
    (ahhh, round_sum::<R>(cross, fma(xh, ch, -ahhh)))
}

#[cfg(test)]
mod tests;
