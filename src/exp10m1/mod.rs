// Correctly-rounded exp10m1 function for binary64 value.
//
// Copyright (c) 2022-2025 Paul Zimmermann, Tom Hubrecht and Claude-Pierre Jeannerod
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
// ExNative translated this file into Rust from src/binary64/exp10m1/exp10m1.c of CORE-MATH at the pinned revision 2a0cf1c8ae22c36ac3e6877ecad88447d8b18b1d.
// Source map: `cr_exp10m1` is exp10m1.c lines 951-1155: `exp10m1_in` is its fast path (lines 1109-1155), `outside` its arguments with x <= -0x1.041704c068efp+4 or x > 0x1.34413509f79fep+8 (lines 955-975) and `small` its arguments with |x| <= 2^-54 (lines 976-1056, in `small.rs`). Rounding modes (`exp10m1_with`): the fast path stays in round-to-nearest; its rounding test (lines 1148-1154) is made in the mode, with `round_pair_scaled` and then the C's own sums in the mode (`c_test`); the saturation to -1 + 2^-54 (line 962) and the overflow product (line 972) are `round_sum` and `round_product`; the accurate path (`accurate.rs`) rounds every operation in the mode.

//! Correctly rounded 10^x - 1 for binary64 values.

mod accurate;
mod fast;
mod helpers;
mod small;
mod status;
mod tables;
mod tables_exceptions;
mod tables_exceptions_small;
mod tables_exceptions_tiny;
mod tables_exceptions_tiny_1;
mod tables_exceptions_tiny_2;

pub use status::exp10m1_status;

use crate::b;
use crate::nan::quieted;
use crate::rounding::{
    Downward, Nearest, Rounding, RoundingMode, TowardZero, Upward, c_test, round_pair_scaled,
    round_product, round_sum,
};
use accurate::exp10m1_accurate;
use fast::exp10m1_fast;

/// The correctly rounded 10^`x` - 1 (`cr_exp10m1` of CORE-MATH), rounded to
/// nearest: [`exp10m1_with`] with [`Nearest`].
pub fn exp10m1(x: f64) -> f64 {
    exp10m1_in::<Nearest>(x)
}

/// The correctly rounded 10^`x` - 1 in the rounding mode `R`: the result of
/// CORE-MATH's `cr_exp10m1` run under `fesetround` of that mode, bit for bit,
/// with the mode chosen by the type `R` ([`Nearest`], [`Upward`],
/// [`Downward`] or [`TowardZero`]) and never by the hardware.
///
/// The result is the double that the mode rounds the exact 10^`x` - 1 to: for
/// [`Upward`] the least double not below it, for [`Downward`] the greatest
/// double not above it, for [`TowardZero`] the one of those that is not
/// farther from zero. Results that overflow (x above 0x1.34413509f79fep+8)
/// are an infinity or the largest finite double, as the mode says. 10^`x` - 1
/// is above -1 for every finite `x`, so for x <= -0x1.041704c068efp+4 the
/// result is -1 or the double after it (toward zero), as the mode says.
/// `exp10m1(+-0.0)` is `+-0.0`, and for a tiny `x` the result is about
/// `x * log(10)`, a subnormal below 2^-1022.
///
/// [`Upward`]: crate::Upward
/// [`Downward`]: crate::Downward
/// [`TowardZero`]: crate::TowardZero
pub fn exp10m1_with<R: Rounding>(x: f64) -> f64 {
    // One function for each mode, each a copy of the body with the mode
    // folded in.
    match R::MODE {
        RoundingMode::Nearest => exp10m1(x),
        RoundingMode::Upward => exp10m1_upward(x),
        RoundingMode::Downward => exp10m1_downward(x),
        RoundingMode::TowardZero => exp10m1_toward_zero(x),
    }
}

#[inline(never)]
fn exp10m1_upward(x: f64) -> f64 {
    exp10m1_in::<Upward>(x)
}

#[inline(never)]
fn exp10m1_downward(x: f64) -> f64 {
    exp10m1_in::<Downward>(x)
}

#[inline(never)]
fn exp10m1_toward_zero(x: f64) -> f64 {
    exp10m1_in::<TowardZero>(x)
}

/// The rounding test of the fast path: the result when the interval of
/// `h + l` within `err` rounds to one double in the mode `R`, `None` when it
/// does not (`cr_exp10m1` then calls the accurate path).
///
/// In a directed mode first the test without the error terms of `round_sum`
/// (`round_pair_scaled`), which settles all but a few inputs in a thousand;
/// the C's own test, which it implies, settles the rest.
#[inline(always)]
fn finish<R: Rounding>(h: f64, l: f64, err: f64) -> Option<f64> {
    if let Some(r) = round_pair_scaled::<R>(h, l, err) {
        return Some(r);
    }
    if R::MODE == RoundingMode::Nearest {
        return None;
    }
    c_test::<R>(h, l, err)
}

/// The arguments the fast path does not handle: NaN, the infinities, x <=
/// -0x1.041704c068efp+4 and x > 0x1.34413509f79fep+8, and |x| <= 2^-54 (where
/// the second term of the Taylor expansion of 10^x - 1 is smaller in absolute
/// value than half an ulp of the first).
#[inline(never)]
#[cold]
fn outside<R: Rounding>(x: f64) -> f64 {
    let ux = x.to_bits();
    let ax = ux & (!0u64 >> 1);
    if ux >= 0xc03041704c068ef0 {
        // x = -NaN or x <= -0x1.041704c068efp+4
        if (ux >> 52) == 0xfff {
            // -NaN or -Inf
            return if ux > 0xfff0000000000000 {
                quieted(x)
            } else {
                -1.0
            };
        }
        // for x <= -0x1.041704c068efp+4, exp10m1(x) rounds to -1 to nearest
        return round_sum::<R>(-1.0, b(0x3c90000000000000));
    }
    if ax > 0x40734413509f79fe {
        // x = +NaN or x > 0x1.34413509f79fep+8
        if (ux >> 52) == 0x7ff {
            // +NaN, +Inf
            return quieted(x);
        }
        // for x > 0x1.34413509f79fep+8, exp10m1(x) rounds to +Inf to nearest
        return round_product::<R>(b(0x7fefffffffffffff), x);
    }
    small::small::<R>(x)
}

/// The body of `cr_exp10m1` and of the functions `exp10m1_with` calls for
/// the other modes, with the mode folded away.
#[inline(always)]
fn exp10m1_in<R: Rounding>(x: f64) -> f64 {
    let ux = x.to_bits();
    let ax = ux & (!0u64 >> 1);
    if ux >= 0xc03041704c068ef0 || ax > 0x40734413509f79fe || ax <= 0x3c90000000000000 {
        return outside::<R>(x);
    }
    // now -0x1.041704c068efp+4 < x < -2^-54 or 2^-54 < x <= 0x1.34413509f79fep+8

    // 10^x-1 is exact for x integer, 1 <= x <= 15
    if ux << 15 == 0 {
        let i = x.floor();
        if x == i && (1.0..=15.0).contains(&i) {
            // 10^i - 1: the C's table T, here as the integer
            return (10u64.pow(i as u32) - 1) as f64;
        }
    }
    let (h, l, err) = exp10m1_fast(x, ax <= 0x3fb0000000000000);
    finish::<R>(h, l, err).unwrap_or_else(|| exp10m1_accurate::<R>(x))
}
