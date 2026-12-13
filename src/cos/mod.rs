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
// Source map: `T`, `U1` and `U2` are in tables.rs, tables_u1.rs and tables_u2.rs. `fasttwosum` is cos.c lines 123-127, `fastsum` lines 175-179, `muldd` lines 181-185, `PIH` and `PIL` are `pih` and `pil` (lines 460-461), `cos_moderate` is cr_cos_moderate (lines 827-870), `reduce_large` is lines 872-909, `cos_large` is cr_cos_large (lines 911-940) and `cos` is cr_cos (lines 942-971, without `feraiseexcept` and `errno`). The accurate path is in accurate.rs. Rounding modes (`cos_with`): `cos` and the fast paths above are round-to-nearest and stay as they are, so that `cos` keeps its machine code; the directed modes' functions, with their own copies of the fast paths' approximations (approx.rs), are in modes.rs.

//! Correctly rounded cosine of a binary64 value: the fast paths.

mod accurate;
mod accurate_tables;
mod approx;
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
use crate::{b, nearest_i64, round_ties_even};
use accurate::cos_large_accurate;
pub use modes::cos_with;
pub use status::cos_status;
use tables::T;
use tables_u1::U1;
use tables_u2::U2;

/// `fasttwosum` of CORE-MATH: the sum and its rounding error, for |x| >= |y|.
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
// BEGIN GENERATED SGN from cos/cos.c Sgn (tools/tables)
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

/// `cr_cos_moderate` of CORE-MATH: the fast path for 2^-27 <= x < 2^31.
#[inline(always)]
fn cos_moderate(x: f64) -> f64 {
    let invpi = b(0x40b45f306dc9c883); // |invpi/2^14 - 1/pi| < 2^-55.496
    let k = round_ties_even(invpi * x);
    // |2^14*(pih + pil) + pi| < 2^-108.041
    let rh = fma(k, PIH, x); // rh is exact
    let rl = k * PIL;
    let r = rh + rl; // |r| < 2^-13.339
    let r2 = r * r;
    // k is an integer below 2^45 here, so this is `(int64_t)k` of the C.
    let j = nearest_i64(k);
    let sbit = ((j >> 14) & 1) as usize; // reduction by an odd multiple of pi?
    let i1 = ((j >> 7) & 0x7f) as usize;
    let i2 = (j & 0x7f) as usize;
    // c1h approximates cos(t1) cos(t2) where t1 = i1 pi/2^7 and t2 = i2 pi/2^14.
    let (c1h, c1l) = muldd(U1[i1][2], U1[i1][3], U2[i2][2], U2[i2][3]);
    // c2h approximates sin(t1) sin(t2).
    let (c2h, c2l) = muldd(U2[i2][0], U2[i2][1], U1[i1][0], U1[i1][1]);
    // Ch + Cl approximates cos(t1+t2) = cos(t1) cos(t2) - sin(t1) sin(t2).
    let (big_ch, big_cl) = fastsum(c1h, c1l, -c2h, -c2l);
    // Sh approximates sin(t1+t2) = sin(t1) cos(t2) + cos(t1) sin(t2).
    let big_sh = U1[i1][0] * U2[i2][2] + U1[i1][2] * U2[i2][0];

    // For |r| <= 2^-13.339, r - 0x1.55555553068fp-3 r^3 approximates sin(r)
    // with absolute error < 2^-76.494, and -0.5 r^2 + 0x1.55555553bfd3p-5 r^4
    // approximates cos(r)-1 with absolute error < 2^-92.723.
    let sh = r * (1.0 - b(0x3fc55555553068f0) * r2);
    let ch = r2 * (-0.5 + b(0x3fa55555553bfd30) * r2);
    let fh = big_ch;
    let fl = big_cl + big_ch * ch - big_sh * sh;
    let fh = SGN[sbit] * fh;
    let fl = SGN[sbit] * fl;
    let eps = b(0x3bfde00000000000); // 0x1.dep-64
    let lb = fh + (fl - eps);
    let ub = fh + (fl + eps);
    if ub == lb {
        return lb;
    }
    cos_large_accurate(x)
}

/// `cr_cos_large` of CORE-MATH: the fast path for x >= 2^31.
#[inline(never)]
fn cos_large(x: f64) -> f64 {
    let (j, r) = reduce_large(x);
    // Now x/(2pi) ~ k + j/2^15 + r with 0 <= r < 2^-15.
    let r2 = r * r;
    let sbit = (j >> 14) as usize; // reduction by an odd multiple of pi?
    let i1 = ((j >> 7) & 0x7f) as usize;
    let i2 = (j & 0x7f) as usize;
    let (c1h, c1l) = muldd(U1[i1][2], U1[i1][3], U2[i2][2], U2[i2][3]);
    let (c2h, c2l) = muldd(U2[i2][0], U2[i2][1], U1[i1][0], U1[i1][1]);
    let (big_ch, big_cl) = fastsum(c1h, c1l, -c2h, -c2l);
    let big_sh = U1[i1][0] * U2[i2][2] + U1[i1][2] * U2[i2][0];

    let sh = r * (b(0x401921fb54442d18) - b(0x4044abbcdb6b26d1) * r2);
    let ch = r2 * (b(0xc033bd3cc9be45de) + b(0x40503c1eee483083) * r2);
    let fh = big_ch;
    let fl = big_cl + big_ch * ch - big_sh * sh;
    let fh = SGN[sbit] * fh;
    let fl = SGN[sbit] * fl;
    // Fails with eps=0x1.7fp-64 and x=0x1.64dd7934d0fdfp+953 (rndz, no FMA).
    let eps = b(0x3c00100000000000); // 0x1.01p-63
    let lb = fh + (fl - eps);
    let ub = fh + (fl + eps);
    if lb == ub {
        return lb;
    }
    cos_large_accurate(x)
}

/// The correctly rounded cosine of `x` (`cr_cos` of CORE-MATH).
pub fn cos(x: f64) -> f64 {
    let z = x.abs();
    let t = z.to_bits();
    let e = (t >> 52) as i32;

    // Deal with tiny x to avoid underflow.
    if e < 0x3ff - 27 {
        // |x| < 2^-27: cos(x) rounds to 1 to nearest.
        return fma(x, -x, 1.0);
    }
    if e < 0x3ff + 31 {
        return cos_moderate(z); // |x| < 2^31
    }
    if e == 0x7ff {
        // NaN, +Inf and -Inf (the C raises the invalid exception for Inf and
        // a signaling NaN; the flags are dropped): an infinity is invalid,
        // a NaN quieted (nan.rs).
        if t == 0x7ffu64 << 52 {
            return DEFAULT_NAN; // +Inf or -Inf
        }
        return quieted(x); // NaN
    }
    // Now z >= 2^31.
    cos_large(z)
}
