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
// Source map: `T`, `U1` and `U2` are in tables.rs. `fasttwosum` is sincos.c lines 265-269, `fastsum` lines 271-275, `muldd` lines 277-290, `PIH` and `PIL` are `pih` and `pil` (line 923), `reduce_large` is lines 226-263, `sincos_moderate` is cr_sincos_moderate (lines 919-984), `sincos_large` is cr_sincos_large (lines 985-1039) and `sincos_in` is cr_sincos (lines 1041-1085, without `feraiseexcept` and `errno`; the pair of results is returned instead of written through pointers). The accurate paths are in accurate.rs. Rounding modes (`sincos_with`): the fast paths stay in round-to-nearest; their rounding test (lines 962-983, 1011-1038) is made in the mode, with `round_pair_scaled` and then the C's own sums in the mode (`c_test`); the tiny-argument branch (lines 1048-1066) is `tiny`.

//! Correctly rounded sine and cosine of a binary64 value, computed together.

mod accurate;
mod accurate_tables;
mod status;
mod tables;
mod tables_u1;
mod tables_u1_1;
mod tables_u1_2;
mod tables_u2;
mod tables_u2_1;
mod tables_u2_2;

use crate::fma::fma;
use crate::nan::{DEFAULT_NAN, quieted};
use crate::rounding::{
    Downward, Nearest, Rounding, RoundingMode, TowardZero, Upward, c_test, round_pair_scaled,
};
use crate::{b, nearest_i64, round_ties_even};
use accurate::{sin_small_accurate, sincos_large_accurate};
pub use status::sincos_status;
use tables::T;
use tables_u1::U1;
use tables_u2::U2;

/// The correctly rounded sine and cosine of `x` (`cr_sincos` of CORE-MATH),
/// rounded to nearest: `(sin x, cos x)`, [`sincos_with`] with [`Nearest`].
/// Each is the result of [`sin`](crate::sin) and [`cos`](crate::cos).
pub fn sincos(x: f64) -> (f64, f64) {
    sincos_in::<Nearest>(x)
}

/// The correctly rounded sine and cosine of `x` in the rounding mode `R`:
/// `(sin x, cos x)`, the pair that CORE-MATH's `cr_sincos` writes under
/// `fesetround` of that mode, bit for bit, with the mode chosen by the type
/// `R` ([`Nearest`], [`Upward`], [`Downward`] or [`TowardZero`]) and never by
/// the hardware.
///
/// Each is the double that the mode rounds the exact value to. For an
/// infinity both are NaN; for a NaN both are that NaN, quieted; `sincos(+-0)`
/// is `(+-0, 1)`; for a tiny `x` the sine is `x` or its neighbor toward zero
/// and the cosine 1 or the double below it.
///
/// [`Upward`]: crate::Upward
/// [`Downward`]: crate::Downward
/// [`TowardZero`]: crate::TowardZero
pub fn sincos_with<R: Rounding>(x: f64) -> (f64, f64) {
    // One function for each mode, each a copy of the body with the mode
    // folded in.
    match R::MODE {
        RoundingMode::Nearest => sincos(x),
        RoundingMode::Upward => sincos_upward(x),
        RoundingMode::Downward => sincos_downward(x),
        RoundingMode::TowardZero => sincos_toward_zero(x),
    }
}

#[inline(never)]
fn sincos_upward(x: f64) -> (f64, f64) {
    sincos_in::<Upward>(x)
}

#[inline(never)]
fn sincos_downward(x: f64) -> (f64, f64) {
    sincos_in::<Downward>(x)
}

#[inline(never)]
fn sincos_toward_zero(x: f64) -> (f64, f64) {
    sincos_in::<TowardZero>(x)
}

/// `fasttwosum` of CORE-MATH: the sum and its rounding error, for |x| >= |y|.
#[inline(always)]
fn fasttwosum(x: f64, y: f64) -> (f64, f64) {
    let s = x + y;
    let z = s - x;
    (s, y - z)
}

/// `fastsum` of CORE-MATH: the sum of two double-doubles.
#[inline(always)]
fn fastsum(xh: f64, xl: f64, yh: f64, yl: f64) -> (f64, f64) {
    let (sh, sl) = fasttwosum(xh, yh);
    (sh, (xl + yl) + sl)
}

/// `muldd` of CORE-MATH: the product of two double-doubles.
#[inline(always)]
fn muldd(xh: f64, xl: f64, ch: f64, cl: f64) -> (f64, f64) {
    let ahhh = xh * ch;
    (ahhh, (xh * cl + xl * ch) + fma(xh, ch, -ahhh))
}

/// `-pi/2^14` as the sum `PIH + PIL`.
const PIH: f64 = b(0xbf2921fb54442d18);
const PIL: f64 = b(0xbbc1a62633145c07);

/// `Sgn` of the C: the sign of the result for its sign bit.
// BEGIN GENERATED SGN from sincos/sincos.c Sgn (tools/tables)
const SGN: [f64; 2] = [b(0x3ff0000000000000), b(0xbff0000000000000)];
// END GENERATED SGN

/// `reduce_large` of CORE-MATH, for x >= 2^31: `k` and `r` such that
/// x/(2pi) mod 1 = k/2^15 + r + s with 0 <= r < 2^-15 and 0 <= s < 2^-67.988.
#[inline(always)]
fn reduce_large(x: f64) -> (u64, f64) {
    let t = x.to_bits();
    let e = ((t >> 52) & 0x7ff) as i32; // 1054 <= e <= 2046
    let m = (1u64 << 52) | (t & 0xfffffffffffff);
    // x = m * 2^(e-1075); T[j] corresponds to T[j]/2^(64 j).
    let i = ((e - 1011) / 64) as usize; // 0 <= i <= 16
    let f = ((e - 1011) & 0x3f) as u32;
    let (v0, v1) = if f == 0 {
        (T[i], T[i + 1])
    } else {
        (
            (T[i] << f) | (T[i + 1] >> (64 - f)),
            (T[i + 1] << f) | (T[i + 2] >> (64 - f)),
        )
    };
    let u = u128::from(v1) | (u128::from(v0) << 64);
    let u = u128::from(m).wrapping_mul(u);
    // Round r to nearest, where 0x810000000000000 = 2^59 + 2^52.
    const MAGIC: u128 = (1 << 112) + (129 << 52);
    let u = u.wrapping_add(MAGIC);
    // The next 53 bits of u after the first 15, converted to a double.
    let tf = (((u << 15) >> 75) as u64) as f64;
    let r = tf * b(0x3bb0000000000000) - b(0x3ef0000000000000); // 0x1p-68, 0x1p-16
    ((u >> 113) as u64, r)
}

/// The rounding test of a fast path: the result when the interval of
/// `h + l` within `eps` rounds to one double in the mode `R`, `None` when it
/// does not (the C then calls the accurate path).
///
/// In a directed mode first the test without the error terms of `round_sum`
/// (`round_pair_scaled`), which settles all but a few inputs in a thousand;
/// the C's own test, which it implies, settles the rest.
#[inline(always)]
fn finish<R: Rounding>(h: f64, l: f64, eps: f64) -> Option<f64> {
    if let Some(r) = round_pair_scaled::<R>(h, l, eps) {
        return Some(r);
    }
    if R::MODE == RoundingMode::Nearest {
        return None;
    }
    c_test::<R>(h, l, eps)
}

/// The double-doubles of the fast paths: `sh + sl` approximates the sine and
/// `ch + cl` the cosine, from the reduced argument `r` and the table
/// entries `i1` and `i2`; `sbit` and `cbit` are the signs of the results.
#[inline(always)]
fn combine(
    r: f64,
    large: bool,
    i1: usize,
    i2: usize,
    sbit: usize,
    cbit: usize,
) -> (f64, f64, f64, f64) {
    let r2 = r * r;
    let (s1h, s1l, c1h, c1l) = (U1[i1][0], U1[i1][1], U1[i1][2], U1[i1][3]);
    let (s2h, s2l, c2h, c2l) = (U2[i2][0], U2[i2][1], U2[i2][2], U2[i2][3]);
    let (s12h, s12l) = muldd(s1h, s1l, c2h, c2l);
    let (th, tl) = muldd(c1h, c1l, s2h, s2l);
    let (mut s12h, mut s12l) = fastsum(s12h, s12l, th, tl);

    let (c12h, c12l) = muldd(c1h, c1l, c2h, c2l);
    let (th, tl) = muldd(s1h, s1l, s2h, s2l);
    let (mut c12h, mut c12l) = fastsum(c12h, c12l, -th, -tl);

    let (sh, ch) = if large {
        (
            r * (b(0x401921fb54442d18) - b(0x4044abbcdb6b26d1) * r2),
            r2 * (b(0x4033bd3cc9be45de) - b(0x40503c1eee483083) * r2),
        )
    } else {
        (
            r * (1.0 - b(0x3fc55555553068f0) * r2),
            r2 * (0.5 - b(0x3fa55555553bfd30) * r2),
        )
    };

    s12l -= s12h * ch - c12h * sh;
    c12l -= c12h * ch + s12h * sh;
    s12h *= SGN[sbit];
    s12l *= SGN[sbit];
    c12h *= SGN[cbit];
    c12l *= SGN[cbit];
    (s12h, s12l, c12h, c12l)
}

/// `cr_sincos_moderate` of CORE-MATH: the fast path for 2^-27 < |x| < 2^31.
#[inline(always)]
fn sincos_moderate<R: Rounding>(x: f64) -> (f64, f64) {
    let mut sbit = (x.to_bits() >> 63) as usize;
    let ax = x.abs();
    let invpi = b(0x40b45f306dc9c883); // |invpi/2^14 - 1/pi| < 2^-55.496
    let k = round_ties_even(invpi * ax);
    // |2^14*(pih + pil) + pi| < 2^-108.041
    let rh = fma(k, PIH, ax); // rh is exact
    let rl = k * PIL;
    let r = rh + rl; // |r| < 2^-13.339
    // k is an integer below 2^45 here, so this is `(int64_t)k` of the C.
    let j = nearest_i64(k);
    let cbit = ((j >> 14) & 1) as usize;
    sbit ^= cbit; // reduction by an odd multiple of pi?
    let i1 = ((j >> 7) & 0x7f) as usize;
    let i2 = (j & 0x7f) as usize;
    let (s12h, s12l, c12h, c12l) = combine(r, false, i1, i2, sbit, cbit);

    let eps = b(0x3bfde00000000000); // 0x1.dep-64
    let s = finish::<R>(s12h, s12l, eps).unwrap_or_else(|| {
        if ax < b(0x3ef0000000000000) {
            // 0x1p-16
            sin_small_accurate::<R>(x)
        } else {
            sincos_large_accurate::<R>(x, true, false).0
        }
    });
    let c = finish::<R>(c12h, c12l, eps)
        .unwrap_or_else(|| sincos_large_accurate::<R>(x, false, true).1);
    (s, c)
}

/// `cr_sincos_large` of CORE-MATH: the fast path for |x| >= 2^31.
#[inline(never)]
fn sincos_large<R: Rounding>(x: f64) -> (f64, f64) {
    let mut sbit = (x.to_bits() >> 63) as usize;
    let ax = x.abs();
    let (j, r) = reduce_large(ax);
    // Now x/(2pi) ~ k + j/2^15 + r with 0 <= r < 2^-15.
    let cbit = (j >> 14) as usize;
    sbit ^= cbit; // reduction by an odd multiple of pi?
    let i1 = ((j >> 7) & 0x7f) as usize;
    let i2 = (j & 0x7f) as usize;
    let (s12h, s12l, c12h, c12l) = combine(r, true, i1, i2, sbit, cbit);

    // Fails with eps=0x1.7fp-64 and x=0x1.54a9ad28f0a25p+225 (rndz, no FMA).
    let eps = b(0x3c00100000000000); // 0x1.01p-63
    let s = finish::<R>(s12h, s12l, eps)
        .unwrap_or_else(|| sincos_large_accurate::<R>(x, true, false).0);
    let c = finish::<R>(c12h, c12l, eps)
        .unwrap_or_else(|| sincos_large_accurate::<R>(x, false, true).1);
    (s, c)
}

/// The arguments with |x| < 2^-27, where the sine is `x` or its neighbor
/// toward zero and the cosine 1 or the double below it, as the mode says
/// (the C's `fma(x, -x, 1.0)` and `fma(x, -0x1p-54, x)`: the exact values
/// 1 - x^2 and x (1 - 2^-54) are within half an ulp of those doubles).
#[inline(always)]
pub(crate) fn tiny<R: Rounding>(x: f64) -> (f64, f64) {
    let t = x.to_bits();
    // for |x| < 2^-27, cos(x) rounds to 1 to nearest
    let c = if x == 0.0 {
        1.0
    } else {
        match R::MODE {
            RoundingMode::Nearest | RoundingMode::Upward => 1.0,
            RoundingMode::Downward | RoundingMode::TowardZero => b(0x3fefffffffffffff),
        }
    };
    // for |x| < 2^-26 |sin(x) - x| < 1/2 ulp; Taylor expansion of sin(x) is
    // x - x^3/6 around zero
    if t << 1 == 0 {
        // for x = -0, fma (x, -0x1p-54, x) returns +0, so the zeros are returned
        return (x, c);
    }
    let toward_zero = match R::MODE {
        RoundingMode::Nearest => false,
        RoundingMode::Upward => x < 0.0,
        RoundingMode::Downward => x > 0.0,
        RoundingMode::TowardZero => true,
    };
    let s = if toward_zero {
        f64::from_bits(t - 1)
    } else {
        x
    };
    (s, c)
}

/// The sine and the cosine of a NaN or an infinity: a NaN argument returns
/// itself, quieted; an infinity, an invalid operation, the default NaN
/// (src/nan.rs).
#[inline(never)]
#[cold]
fn special(x: f64) -> f64 {
    if x.is_nan() { quieted(x) } else { DEFAULT_NAN }
}

/// The body of `cr_sincos` and of the functions `sincos_with` calls for the
/// other modes, with the mode folded away.
#[inline(always)]
fn sincos_in<R: Rounding>(x: f64) -> (f64, f64) {
    let t = x.to_bits();
    let e = ((t >> 52) & 0x7ff) as i32;
    // deal with tiny x to avoid underflow
    if e < 0x3ff - 27 {
        // |x| < 2^-27
        return tiny::<R>(x);
    }
    if e < 0x3ff + 31 {
        return sincos_moderate::<R>(x); // |x| < 2^31
    }
    if e == 0x7ff {
        // NaN and +/-Inf: the C raises the invalid exception for an infinity
        // and a signaling NaN (the flags are in `status`). A NaN argument
        // returns itself, quieted; an infinity, an invalid operation, the
        // default NaN (src/nan.rs).
        let q = special(x);
        return (q, q);
    }
    sincos_large::<R>(x)
}
