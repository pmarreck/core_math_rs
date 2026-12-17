// Correctly-rounded exp2m1 function for binary64 value.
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
// ExNative translated this file into Rust from src/binary64/exp2m1/exp2m1.c of CORE-MATH at the pinned revision 2a0cf1c8ae22c36ac3e6877ecad88447d8b18b1d.
// Source map: `cr_exp2m1` is exp2m1.c lines 846-1024: `exp2m1_in` is its fast path (lines 964-1024), `outside` its arguments with x <= -54 or x >= 1024 (lines 850-870) and `small` its arguments with |x| <= 0x1.0527dbd87e24dp-51 (lines 871-1006, in `small.rs`). Rounding modes (`exp2m1_with`): the fast path stays in round-to-nearest; its rounding test (lines 1017-1022) is made in the mode, with `round_pair_scaled` and then the C's own sums in the mode (`c_test`); the saturation to -1 + 2^-54 (line 861) and the overflow expression (line 869) are `round_sum` and `round_product`; the accurate path (`accurate.rs`) rounds every operation in the mode.

//! Correctly rounded 2^x - 1 for binary64 values.

mod accurate;
mod fast;
mod helpers;
mod small;
mod status;
mod tables;
mod tables_exceptions;
mod tables_exceptions_1;
mod tables_exceptions_2;
mod tables_exceptions_small;
mod tables_exceptions_tiny;

pub use status::exp2m1_status;

use crate::b;
use crate::nan::quieted;
use crate::rounding::{
    Downward, Nearest, Rounding, RoundingMode, TowardZero, Upward, c_test, round_pair_scaled,
    round_product, round_sum,
};
use accurate::exp2m1_accurate;
use fast::exp2m1_fast;

/// The correctly rounded 2^`x` - 1 (`cr_exp2m1` of CORE-MATH), rounded to
/// nearest: [`exp2m1_with`] with [`Nearest`].
pub fn exp2m1(x: f64) -> f64 {
    exp2m1_in::<Nearest>(x)
}

/// The correctly rounded 2^`x` - 1 in the rounding mode `R`: the result of
/// CORE-MATH's `cr_exp2m1` run under `fesetround` of that mode, bit for bit,
/// with the mode chosen by the type `R` ([`Nearest`], [`Upward`],
/// [`Downward`] or [`TowardZero`]) and never by the hardware.
///
/// The result is the double that the mode rounds the exact 2^`x` - 1 to: for
/// [`Upward`] the least double not below it, for [`Downward`] the greatest
/// double not above it, for [`TowardZero`] the one of those that is not
/// farther from zero. Results that overflow (x >= 1024; at x = 1024 itself
/// downward and toward zero give the largest double) are an infinity or the
/// largest finite double, as the mode says. 2^`x` - 1 is above -1 for every
/// finite `x`, so for x <= -54 the result is -1 or the double after it
/// (toward zero), as the mode says. `exp2m1(+-0.0)` is `+-0.0`, and for a
/// tiny `x` the result is about `x * log(2)`, a subnormal below 2^-1022.
///
/// [`Upward`]: crate::Upward
/// [`Downward`]: crate::Downward
/// [`TowardZero`]: crate::TowardZero
pub fn exp2m1_with<R: Rounding>(x: f64) -> f64 {
    // One function for each mode, each a copy of the body with the mode
    // folded in.
    match R::MODE {
        RoundingMode::Nearest => exp2m1(x),
        RoundingMode::Upward => exp2m1_upward(x),
        RoundingMode::Downward => exp2m1_downward(x),
        RoundingMode::TowardZero => exp2m1_toward_zero(x),
    }
}

#[inline(never)]
fn exp2m1_upward(x: f64) -> f64 {
    exp2m1_in::<Upward>(x)
}

#[inline(never)]
fn exp2m1_downward(x: f64) -> f64 {
    exp2m1_in::<Downward>(x)
}

#[inline(never)]
fn exp2m1_toward_zero(x: f64) -> f64 {
    exp2m1_in::<TowardZero>(x)
}

/// The rounding test of the fast path: the result when the interval of
/// `h + l` within `err` rounds to one double in the mode `R`, `None` when it
/// does not (`cr_exp2m1` then calls the accurate path).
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
/// -54 and x >= 1024, and |x| <= 0x1.0527dbd87e24dp-51 (where the second
/// term of the Taylor expansion of 2^x - 1 is smaller in absolute value than
/// half an ulp of the first).
#[inline(never)]
#[cold]
fn outside<R: Rounding>(x: f64) -> f64 {
    let ux = x.to_bits();
    let ax = ux & (!0u64 >> 1);
    if ux >= 0xc04b000000000000 {
        // x = -NaN or x <= -54
        if (ux >> 52) == 0xfff {
            // -NaN or -Inf
            return if ux > 0xfff0000000000000 {
                quieted(x)
            } else {
                -1.0
            };
        }
        // for x <= -54, exp2m1(x) rounds to -1 to nearest
        return round_sum::<R>(-1.0, b(0x3c90000000000000));
    }
    if ax >= 0x4090000000000000 {
        // x = +NaN or x >= 1024
        if (ux >> 52) == 0x7ff {
            // +NaN, +Inf
            return quieted(x);
        }
        // for x >= 1024, exp2m1(x) rounds to +Inf to nearest, but for
        // RNDZ/RNDD, we should have no overflow for x = 1024
        return round_sum::<R>(
            b(0x7fefffffffffffff),
            round_product::<R>(x, b(0x7bffffffffffffff)),
        );
    }
    small::small::<R>(x)
}

/// The body of `cr_exp2m1` and of the functions `exp2m1_with` calls for the
/// other modes, with the mode folded away.
#[inline(always)]
fn exp2m1_in<R: Rounding>(x: f64) -> f64 {
    let ux = x.to_bits();
    let ax = ux & (!0u64 >> 1);
    if ux >= 0xc04b000000000000 || ax >= 0x4090000000000000 || ax <= 0x3cc0527dbd87e24d {
        return outside::<R>(x);
    }
    // now -54 < x < -0x1.0527dbd87e24dp-51 or 0x1.0527dbd87e24dp-51 < x < 1024

    // 2^x-1 is exact for x integer, -53 <= x <= 53
    if ux << 17 == 0 {
        let i = x.floor();
        if x == i && (-53.0..=53.0).contains(&i) {
            let i = i as i32;
            return if i >= 0 {
                ((1u64 << i) - 1) as f64
            } else {
                -1.0 + f64::from_bits(((i + 1023) as u64) << 52) // -1.0 + ldexp (1.0, i)
            };
        }
    }
    let (h, l, err) = exp2m1_fast(x, ax <= 0x3fc0000000000000);
    finish::<R>(h, l, err).unwrap_or_else(|| exp2m1_accurate::<R>(x))
}
