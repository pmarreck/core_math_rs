// Correctly-rounded sine function for binary64 value.
//
// Copyright (c) 2026 Paul Zimmermann and Alexei Sibidanov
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
// ExNative translated this file into Rust from src/binary64/sin/sin.c of CORE-MATH at the pinned revision 4531625f19bbc37c122cb3a6d3084c00db98a70a.
// Source map: `T`, `U1` and `U2` are in tables.rs. `fasttwosum` is sin.c lines 264-268, `fastsum` lines 270-274, `muldd` lines 276-288, `PIH` and `PIL` are `pih` and `pil` (lines 563-564), `reduce_large` is lines 225-262, `sin_moderate` is cr_sin_moderate (lines 879-919), `sin_large` is cr_sin_large (lines 921-952) and `sin` is cr_sin (lines 954-991, without `feraiseexcept` and `errno`). The accurate paths are in accurate.rs. Rounding modes (`sin_with`): `sin` and the fast paths above are round-to-nearest and stay as they are, so that `sin` keeps its machine code; the directed modes' functions, with their own copies of the fast paths' approximations, are in modes.rs, the double-double helpers of the accurate paths in each mode in arith.rs, and the tiny-argument branch of `sin` (lines 957-974) is `modes::tiny`. In accurate.rs the last addition of `u128_tod` and every floating-point operation of `sin_small_accurate` are the helpers of src/rounding.rs that round as the C does under `fesetround`.

//! Correctly rounded sine of a binary64 value: the fast paths.

mod accurate;
mod accurate_tables;
mod approx;
mod arith;
mod modes;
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
use crate::{b, nearest_i64};
use accurate::{sin_large_accurate, sin_small_accurate};
pub use modes::sin_with;
pub use status::sin_status;
use tables::T;
use tables_u1::U1;
use tables_u2::U2;

/// `fasttwosum` of CORE-MATH: the sum and its rounding error, for |x| >= |y|.
pub(super) fn fasttwosum(x: f64, y: f64) -> (f64, f64) {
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
pub(super) fn muldd(xh: f64, xl: f64, ch: f64, cl: f64) -> (f64, f64) {
    let ahhh = xh * ch;
    (ahhh, (xh * cl + xl * ch) + fma(xh, ch, -ahhh))
}

/// `-pi/2^14` as the sum `PIH + PIL`.
const PIH: f64 = b(0xbf2921fb54442d18);
const PIL: f64 = b(0xbbc1a62633145c07);

/// `Sgn` of the C: the sign of the result for its sign bit.
// BEGIN GENERATED SGN from sin/sin.c Sgn (tools/tables)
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

/// `cr_sin_moderate` of CORE-MATH: the fast path for 2^-26 < |x| < 2^31;
/// `sbit` is the sign bit of x.
#[inline(always)]
fn sin_moderate(x: f64, mut sbit: usize) -> f64 {
    let ax = x.abs();
    let invpi = b(0x40b45f306dc9c883); // |invpi/2^14 - 1/pi| < 2^-55.496
    let k = crate::round_ties_even(invpi * ax);
    // |2^14*(pih + pil) + pi| < 2^-108.041
    let rh = fma(k, PIH, ax); // rh is exact
    let rl = k * PIL;
    let r = rh + rl; // |r| < 2^-13.339
    let r2 = r * r;
    // k is an integer below 2^45 here, so this is `(int64_t)k` of the C.
    let j = nearest_i64(k);
    sbit ^= ((j >> 14) & 1) as usize; // reduction by an odd multiple of pi?
    let i1 = ((j >> 7) & 0x7f) as usize;
    let i2 = (j & 0x7f) as usize;
    let (s1h, s1l) = muldd(U1[i1][0], U1[i1][1], U2[i2][2], U2[i2][3]);
    let (s2h, s2l) = muldd(U2[i2][0], U2[i2][1], U1[i1][2], U1[i1][3]);
    let (big_sh, big_sl) = fastsum(s1h, s1l, s2h, s2l);
    let big_ch = U1[i1][2] * U2[i2][2] - U1[i1][0] * U2[i2][0];

    // For |r| <= 2^-13.339, r - 0x1.55555553068fp-3 r^3 approximates sin(r)
    // with absolute error < 2^-76.494, and -0.5 r^2 + 0x1.55555553bfd3p-5 r^4
    // approximates cos(r)-1 with absolute error < 2^-92.723.
    let sh = r * (1.0 - b(0x3fc55555553068f0) * r2);
    let ch = r2 * (-0.5 + b(0x3fa55555553bfd30) * r2);
    let fh = big_sh;
    let fl = big_sl + big_sh * ch + big_ch * sh;
    let fh = SGN[sbit] * fh;
    let fl = SGN[sbit] * fl;
    let eps = b(0x3bfde00000000000); // 0x1.dep-64
    let lb = fh + (fl - eps);
    let ub = fh + (fl + eps);
    if ub == lb {
        return lb;
    }
    if x.abs() < b(0x3ef0000000000000) {
        // 0x1p-16
        return sin_small_accurate(x);
    }
    sin_large_accurate(x)
}

/// `cr_sin_large` of CORE-MATH: the fast path for |x| >= 2^31.
#[inline(never)]
fn sin_large(x: f64) -> f64 {
    let ax = x.abs();
    let (j, r) = reduce_large(ax);
    // Now x/(2pi) ~ k + j/2^15 + r with 0 <= r < 2^-15.
    let sbit: usize = if x > 0.0 { 0 } else { 1 };
    let r2 = r * r;
    let sbit = sbit ^ (j >> 14) as usize; // reduction by an odd multiple of pi?
    let i1 = ((j >> 7) & 0x7f) as usize;
    let i2 = (j & 0x7f) as usize;
    let (s1h, s1l) = muldd(U1[i1][0], U1[i1][1], U2[i2][2], U2[i2][3]);
    let (s2h, s2l) = muldd(U2[i2][0], U2[i2][1], U1[i1][2], U1[i1][3]);
    let (big_sh, big_sl) = fastsum(s1h, s1l, s2h, s2l);
    let big_ch = U1[i1][2] * U2[i2][2] - U1[i1][0] * U2[i2][0];

    let sh = r * (b(0x401921fb54442d18) - b(0x4044abbcdb6b26d1) * r2);
    let ch = r2 * (b(0xc033bd3cc9be45de) + b(0x40503c1eee483083) * r2);
    let fh = big_sh;
    let fl = big_sl + big_sh * ch + big_ch * sh;
    let fh = SGN[sbit] * fh;
    let fl = SGN[sbit] * fl;
    // Fails with eps=0x1.7fp-64 and x=0x1.54a9ad28f0a25p+225 (rndz, no FMA).
    let eps = b(0x3c00100000000000); // 0x1.01p-63
    let lb = fh + (fl - eps);
    let ub = fh + (fl + eps);
    if lb == ub {
        return lb;
    }
    sin_large_accurate(x)
}

/// The correctly rounded sine of `x` (`cr_sin` of CORE-MATH).
pub fn sin(x: f64) -> f64 {
    let t = x.to_bits();
    let e = ((t >> 52) & 0x7ff) as i32;
    // Deal with tiny x to avoid underflow.
    if e < 0x3ff - 26 {
        // |x| < 2^-26: |sin(x) - x| < 1/2 ulp.
        let au = t << 1;
        if au == 0 {
            return x;
        }
        // Taylor expansion of sin(x) is x - x^3/6 around zero. For x = -0,
        // fma(x, -0x1p-54, x) returns +0, so the zeros are returned above.
        return fma(x, b(0xbc90000000000000), x); // -0x1p-54
    }
    if e < 0x3ff + 31 {
        return sin_moderate(x, (t >> 63) as usize); // |x| < 2^31
    }
    if e == 0x7ff {
        // NaN, +Inf and -Inf (the C raises the invalid exception for Inf and
        // a signaling NaN; the flags are dropped). The C returns its
        // 0x7ff8000000000000 for a NaN too; this quiets the NaN (nan.rs).
        if t << 1 == 0x7ffu64 << 53 {
            return DEFAULT_NAN; // +Inf or -Inf
        }
        return quieted(x); // NaN
    }
    // Now |x| >= 2^31.
    sin_large(x)
}
