// Correctly rounded base-2 logarithm of binary64 values.
//
// Copyright (c) 2023-2026 Alexei Sibidanov <sibid@uvic.ca>.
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
// ExNative translated this file into Rust from src/binary64/log2/log2.c of CORE-MATH at the pinned revision 4531625f19bbc37c122cb3a6d3084c00db98a70a.

//! Correctly rounded base-2 logarithm of a binary64 value: the fast path.

mod modes;
mod plain;
mod refine;
mod refine_tables;
mod status;
mod tables;

pub use status::log2_status;

use crate::b;
use crate::fma::fma;
use crate::nan::{DEFAULT_NAN, quieted};
use crate::rounding::{Downward, Rounding, RoundingMode, TowardZero, Upward};
use tables::{B, L1, L2, R1, R2};

// BEGIN GENERATED C4 from log2/log2.c c (tools/tables)
const C4: [f64; 4] = [
    b(0xbfd62e41d56c6400),
    b(0x3fc47fd2632d2d32),
    b(0xbfb5504497831ba7),
    b(0x3fa7a3314c5bef3c),
];
// END GENERATED C4

/// The error bound of the fast path's rounding test (the C's `eps`).
const EPS: f64 = 2.64e-22;

/// The cases of `cr_log2` that are not a positive normal argument, and the
/// normalization of a subnormal one: `Ok((t, e))`, where `t` is the 52
/// fraction bits of `x` (of its normalization, for a subnormal) and `e` its
/// exponent, and `Err(result)` for a zero, an infinity or a NaN, or a
/// negative argument (the same in every mode: exact results, or no result).
#[inline(always)]
fn normalize(x: f64) -> Result<(u64, i32), f64> {
    let mut t = x.to_bits();
    // The C's `int ex = t.u>>52` keeps the sign bit: ex >= 0x800 is negative.
    let ex = (t >> 52) as i32;
    let mut e = ex - 0x3ff;
    if ex == 0 {
        // 0 or subnormal
        if x == 0.0 {
            // +0
            return Err(f64::NEG_INFINITY);
        }
        let k = t.leading_zeros() as i32;
        e -= k - 12;
        t <<= k - 11;
    }
    if ex >= 0x7ff {
        if t & (!0u64 >> 1) == 0 {
            // -0
            return Err(f64::NEG_INFINITY);
        }
        if (t << 1) > (0x7ffu64 << 53) {
            // nan
            return Err(quieted(x));
        }
        if (t >> 63) != 0 {
            // < 0
            return Err(DEFAULT_NAN);
        }
        // inf
        return Err(x);
    }
    Ok((t & (!0u64 >> 12), e))
}

/// The fast path of `cr_log2`: the double-double `(lh, ll)` that approximates
/// log2(x) within `EPS`, for `x = 2^e * (1 + t/2^52)` with `t` not zero (a
/// power of two is the exact case of the C, `as_log2_exact`).
#[inline(always)]
fn approximate(t: u64, e: i32) -> (f64, f64) {
    let ed = e as f64;
    let i = (t >> (52 - 5)) as usize;
    let d = (t & (!0u64 >> 17)) as i64;
    let j = t
        .wrapping_add(u64::from(B[i].0) << 33)
        .wrapping_add((i64::from(B[i].1) * (d >> 16)) as u64)
        >> (52 - 10);
    let tm = t | (0x3ffu64 << 52);
    let i1 = (j >> 5) as usize;
    let i2 = (j & 0x1f) as usize;
    const L2H: f64 = b(0x3ff7154800000000);
    const L2L: f64 = b(0xbe9ad47a2f472159);
    let r = R1[i1] * R2[i2];
    let tf = f64::from_bits(tm);
    let o = r * tf;
    let dx_low = fma(r, tf, -o);
    let dxh = o - L2H;
    let dx = dxh + dx_low;
    let dx2 = dx * dx;
    let f = dx2 * ((C4[0] + dx * C4[1]) + dx2 * (C4[2] + dx * C4[3]));
    let lt = (L1[i1][1] + L2[i2][1]) + ed;
    let lh = lt + dxh;
    let mut ll = (lt - lh) + dxh;
    ll += ((L1[i1][0] + L2[i2][0]) + dx_low) + dxh * L2L;
    ll += f;
    (lh, ll)
}

/// The correctly rounded base-2 logarithm of `x` (`cr_log2` of CORE-MATH).
///
/// The C returns the platform's NaN for a negative `x`; this returns
/// `DEFAULT_NAN` (`nan.rs`), and a NaN argument quieted.
pub fn log2(x: f64) -> f64 {
    // The front end is `normalize`, written out: kept as the C has it, so that
    // `log2` stays the code it was before the modes.
    let mut t = x.to_bits();
    // The C's `int ex = t.u>>52` keeps the sign bit: ex >= 0x800 is negative.
    let ex = (t >> 52) as i32;
    let mut e = ex - 0x3ff;
    if ex == 0 {
        // 0 or subnormal
        if t == 0 {
            // +0
            return f64::NEG_INFINITY;
        }
        let k = t.leading_zeros() as i32;
        e -= k - 12;
        t <<= k - 11;
    }
    if ex >= 0x7ff {
        if (t << 1) == 0 {
            // -0
            return f64::NEG_INFINITY;
        }
        if (t << 1) > (0x7ffu64 << 53) {
            // nan
            return quieted(x);
        }
        if (t >> 63) != 0 {
            // < 0
            return DEFAULT_NAN;
        }
        // inf
        return x;
    }
    t &= !0u64 >> 12;
    if t == 0 {
        // as_log2_exact
        return e as f64;
    }
    // `approximate`, written out as the C has it (with the one in `approximate`
    // a unit test compares it): `log2` stays the code it was before the modes.
    let ed = e as f64;
    let i = (t >> (52 - 5)) as usize;
    let d = (t & (!0u64 >> 17)) as i64;
    let j = t
        .wrapping_add(u64::from(B[i].0) << 33)
        .wrapping_add((i64::from(B[i].1) * (d >> 16)) as u64)
        >> (52 - 10);
    t |= 0x3ffu64 << 52;
    let i1 = (j >> 5) as usize;
    let i2 = (j & 0x1f) as usize;
    const L2H: f64 = b(0x3ff7154800000000);
    const L2L: f64 = b(0xbe9ad47a2f472159);
    let r = R1[i1] * R2[i2];
    let tf = f64::from_bits(t);
    let o = r * tf;
    let dxl = fma(r, tf, -o);
    let dxh = o - L2H;
    let dx = dxh + dxl;
    let dx2 = dx * dx;
    let f = dx2 * ((C4[0] + dx * C4[1]) + dx2 * (C4[2] + dx * C4[3]));
    let lt = (L1[i1][1] + L2[i2][1]) + ed;
    let lh = lt + dxh;
    let mut ll = (lt - lh) + dxh;
    ll += ((L1[i1][0] + L2[i2][0]) + dxl) + dxh * L2L;
    ll += f;
    let lb = lh + (ll - EPS);
    let ub = lh + (ll + EPS);
    if lb == ub {
        return lb;
    }
    plain::as_log2_refine(x, ub)
}

/// The correctly rounded base-2 logarithm of `x` in the rounding mode `R`:
/// the result of CORE-MATH's `cr_log2` run under `fesetround` of that mode,
/// bit for bit, with the mode chosen by the type `R` ([`Nearest`], [`Upward`],
/// [`Downward`] or [`TowardZero`]) and never by the hardware.
///
/// The result is the double that mode rounds the exact log2(`x`) to. It is
/// exact, in every mode, for a power of two (the integer exponent, `+0` for
/// `x = 1`, never `-0`). `log2(+-0)` is -inf, the logarithm of a negative
/// number or of -inf is NaN, and `log2(+inf)` is +inf, in every mode.
pub fn log2_with<R: Rounding>(x: f64) -> f64 {
    // One function for each mode (see `log_with`): `log2` stays the code it was.
    match R::MODE {
        RoundingMode::Nearest => log2(x),
        RoundingMode::Upward => log2_upward(x),
        RoundingMode::Downward => log2_downward(x),
        RoundingMode::TowardZero => log2_toward_zero(x),
    }
}

#[inline]
fn log2_upward(x: f64) -> f64 {
    modes::log2_in::<Upward>(x)
}

#[inline]
fn log2_downward(x: f64) -> f64 {
    modes::log2_in::<Downward>(x)
}

#[inline]
fn log2_toward_zero(x: f64) -> f64 {
    modes::log2_in::<TowardZero>(x)
}
