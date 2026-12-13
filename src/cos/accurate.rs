// Correctly-rounded cosine function for binary64 value.
//
// Copyright (c) 2026 Paul Zimmermann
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
// ExNative translated this file into Rust from src/binary64/cos/cos.c of CORE-MATH at the pinned revision 4531625f19bbc37c122cb3a6d3084c00db98a70a.
// Source map: `mhuu` is `mhUU` (cos.c lines 129-136), `eval_ps` is `evalPS` (lines 138-159), `eval_pc` is `evalPC` (lines 161-173), `reduce_large_acc` is lines 675-721, `u128_tod` is lines 723-747, `exceptions` is lines 749-762 and `cos_large_accurate` is lines 764-825. Rounding modes (`cos_with`): the integer arithmetic of the accurate path does not depend on the mode; the C's last addition of `u128_tod` (`a + b`) and the sums of `exceptions` are the helpers of src/rounding.rs, so that they round as the C does under `fesetround`, and the functions are generic over the mode.

//! Correctly rounded cosine of a binary64 value: the accurate path.

use super::accurate_tables::{C2U, PC, PS, S1U, S2U};
use super::tables::T;
use crate::b;
use crate::rounding::{Nearest, Rounding, round_sum};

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
    // BEGIN GENERATED SGN from cos/cos.c Sgn (tools/tables)
    const SGN: [f64; 2] = [b(0x3ca0000000000000), b(0xbca0000000000000)];
    // END GENERATED SGN
    // Scale by 2^-sh.
    let v = b(SGN[s].to_bits().wrapping_sub(sh << 52));
    // BEGIN GENERATED LOW from cos/cos.c Low (tools/tables)
    const LOW: [f64; 2] = [b(0x3fd8000000000000), b(0x3fe8000000000000)];
    // END GENERATED LOW
    let a = h as f64 * v;
    let bb = LOW[rbit] * v;
    round_sum::<R>(a, bb)
}

/// `exceptions` of CORE-MATH: the hard-to-round cases the accurate path
/// rounds wrongly, with their correctly rounded results as sums of two doubles.
///
/// Each sum is a double plus a tiny positive number, which the C adds in the
/// mode (`fesetround`), so it rounds in the mode `R` here: the double itself
/// to nearest, downward and toward zero, the next one up upward. In round-to-nearest
/// the fast path decides these four arguments (the sum is within `eps` of the
/// double, which both of its tests round alike), but not in a directed mode,
/// where they reach this function.
#[inline(always)]
fn exceptions<R: Rounding>(x: f64, ret: f64) -> f64 {
    let ax = x.abs();
    if ax == b(0x3e88000000000009) {
        // 0x1.8000000000009p-23: cos(x) has 88 identical bits after round bit.
        return round_sum::<R>(b(0x3fefffffffffff70), b(0x370b56666666666c)); // 0x1.fffffffffff7p-1 + 0x1.b56666666666cp-143
    }
    if ax == b(0x3e98000000000024) {
        // 0x1.8000000000024p-22: cos(x) has 82 identical bits after round bit.
        return round_sum::<R>(b(0x3feffffffffffdc0), b(0x376b56666666667e)); // 0x1.ffffffffffdcp-1 + 0x1.b56666666667ep-137
    }
    if ax == b(0x3ea8000000000090) {
        // 0x1.800000000009p-21: cos(x) has 76 identical bits after round bit.
        return round_sum::<R>(b(0x3feffffffffff700), b(0x37cb5666666666c4)); // 0x1.ffffffffff7p-1 + 0x1.b5666666666c4p-131
    }
    if ax == b(0x3eb20000000000f3) {
        // 0x1.20000000000f3p-20: cos(x) has 72 identical bits after round bit.
        return round_sum::<R>(b(0x3fefffffffffebc0), b(0x38037642666666fd)); // 0x1.fffffffffebcp-1 + 0x1.37642666666fdp-127
    }
    ret
}

/// `cos_large_accurate` of CORE-MATH: the accurate path for 2^-27 <= x.
#[inline(never)]
pub(super) fn cos_large_accurate(x: f64) -> f64 {
    cos_large_accurate_in::<Nearest>(x)
}

/// `cos_large_accurate` in the other rounding modes: a function of its own,
/// so that the round-to-nearest one stays as it was.
#[inline(never)]
pub(super) fn cos_large_accurate_with<R: Rounding>(x: f64) -> f64 {
    cos_large_accurate_in::<R>(x)
}

/// The body of `cos_large_accurate` and `cos_large_accurate_with`.
#[inline(always)]
fn cos_large_accurate_in<R: Rounding>(x: f64) -> f64 {
    let (r, neg, k) = reduce_large_acc(x);
    let r = r << 3; // replace r by 8r
    let u2 = mhuu(r, r);
    let u4 = mhuu(u2, u2);
    let u2h = u2 >> 64;

    // x/(2pi) mod 1 = k/2^13 + r + eps with |r| <= 2^-14, so
    // cos(x) ~ cos(pi k/2^12 + 2 pi r) = cos(pi k/2^12) cos(2 pi r) - sin(pi k/2^12) sin(2 pi r).
    // Write k = 2^12 s + 2^6 i1 + i2, t1 = pi i1/2^6 and t2 = pi i2/2^12.
    let mut sbit = ((k >> 12) & 1) as usize;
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
    let s1u = if i1 < 32 {
        s1u.wrapping_add(t)
    } else {
        s1u.wrapping_sub(t)
    };

    // Approximate cos(z) in c1u/2^128.
    let c1u = mhuu(c1, C2U[i2]);
    let t = mhuu(s1, S2U[i2]);
    let c1u = if i1 < 32 {
        c1u.wrapping_sub(t)
    } else {
        c1u.wrapping_add(t)
    };

    let sr = eval_ps(r, u2, u2h, u4); // Sr/2^128 approximates |sin(2 pi r)|
    let cr = eval_pc(u2, u2h, u4); // Cr/2^128 approximates cos(2 pi r)

    // Now combine: cos(x) ~ c1 C - s1 S.
    let mut c1u = mhuu(c1u, cr);
    let s1u = mhuu(s1u, sr);

    // c1u/2^128 approximates cos(z) cos(r), where cos(z) > 0 for i1 < 32 and
    // cos(z) <= 0 for i1 >= 32; s1u/2^128 approximates sin(z) sin(r), which has
    // the sign of r.
    if (i1 >= 32) ^ neg {
        // cos(z) * r < 0
        c1u = c1u.wrapping_add(s1u);
    } else if c1u <= s1u {
        c1u = s1u.wrapping_sub(c1u);
        sbit ^= 1;
    } else {
        c1u = c1u.wrapping_sub(s1u);
    }
    // If i1 >= 32, cos(z) <= 0 thus the signs are exchanged.
    let ret = u128_tod::<R>(c1u, sbit ^ usize::from(i1 >= 32));
    let d = (c1u as u64).wrapping_add(5);
    if d <= 3 {
        return exceptions::<R>(x, ret);
    }
    ret
}

#[cfg(test)]
mod tests {
    use super::{cos_large_accurate, cos_large_accurate_with};
    use crate::cos;
    use crate::rounding::{Downward, TowardZero, Upward};

    /// The four arguments of `exceptions` are decided by the fast path, so
    /// `cos` never sends them here and the oracle comparison cannot see
    /// `exceptions`; this path alone must round them correctly, as `cos` does.
    #[test]
    fn exceptions_are_rounded_correctly() {
        for bits in [
            0x3e88000000000009u64,
            0x3e98000000000024,
            0x3ea8000000000090,
            0x3eb20000000000f3,
        ] {
            let x = f64::from_bits(bits);
            assert_eq!(
                cos_large_accurate(x).to_bits(),
                cos(x).to_bits(),
                "the accurate path of cos rounds {x:e} wrongly"
            );
        }
    }

    /// In a directed mode the table of exceptions rounds each sum in the mode:
    /// cos(x) is the double `hi` plus a tiny positive amount (the sum of the
    /// two doubles of the table: 2^-143 and less, 90 bits below the last place
    /// of `hi`), so upward gives the double above `hi`, and downward and toward
    /// zero give `hi`.
    #[test]
    fn exceptions_are_rounded_in_each_directed_mode() {
        for (bits, hi) in [
            (0x3e88000000000009u64, 0x3fefffffffffff70u64),
            (0x3e98000000000024, 0x3feffffffffffdc0),
            (0x3ea8000000000090, 0x3feffffffffff700),
            (0x3eb20000000000f3, 0x3fefffffffffebc0),
        ] {
            let x = f64::from_bits(bits);
            assert_eq!(
                cos_large_accurate_with::<Upward>(x).to_bits(),
                hi + 1,
                "{x:e} upward"
            );
            assert_eq!(
                cos_large_accurate_with::<Downward>(x).to_bits(),
                hi,
                "{x:e} downward"
            );
            assert_eq!(
                cos_large_accurate_with::<TowardZero>(x).to_bits(),
                hi,
                "{x:e} toward zero"
            );
        }
    }
}
