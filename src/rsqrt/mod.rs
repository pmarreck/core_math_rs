// Correctly-rounded reciprocal square root of binary64 value.
//
// Copyright (c) 2022-2026 Alexei Sibidanov <sibid@uvic.ca>.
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
// ExNative translated this file into Rust from src/binary64/rsqrt/rsqrt.c of CORE-MATH at the pinned revision 2a0cf1c8ae22c36ac3e6877ecad88447d8b18b1d.
// Source map: `rsqrt_with` is `cr_rsqrt` (lines 171-216) with the mode of `get_rounding_mode` (lines 81-120) as the type `R`; `rsqrt` is `rsqrt_with::<Nearest>`. The refinement `as_rsqrt_refine` (lines 122-169) is in `refine.rs`. Rounding modes: the one operation of the fast path that the mode decides is the subtraction `r - dr` that ends it, which rounds in the mode (`round_sum`, or `round_sum_biased` where the conditions of its lemma hold); the rest (`1/x`, `sqrt` and the product that make `r`, and the correction `dr`) stays in round-to-nearest here, since the refinement test that follows (lines 213-216) sends every argument the mode could change to the integer refinement, which takes the mode only in its last step. `errno` and `feraiseexcept` (lines 183-201) are dropped (the flags are `status.rs`'s).

//! Correctly rounded reciprocal square root of a binary64 value, in each rounding mode.

mod refine;
mod status;

pub use status::rsqrt_status;

use crate::fma::fma;
use crate::nan::{DEFAULT_NAN, quieted};
use crate::rounding::{Rounding, RoundingMode, below_half_gap, round_sum, round_sum_biased};
use refine::as_rsqrt_refine;

/// The C's last sum `r - dr` in a directed mode, by `round_sum_biased` (one
/// addition after a bias computed from r's exponent while dr is computed),
/// where the lemmas of tests/proofs/rsqrt_biased_*.smt2 prove it equal to
/// `r - dr` rounded in the mode for every pair of doubles that meets the
/// conditions checked here: r's fraction at least 8 places from either end of
/// its binade, 2^-513 <= r < 2^538, 50 < de (|dr| below 4 units of r's last
/// place), and the C's test (`refine`, returned too) not sending the argument
/// to the refinement. `None` elsewhere, and always to nearest: the caller then
/// rounds the sum exactly, as the C's path does.
#[inline(always)]
pub(crate) fn fast_sum<R: Rounding>(r: f64, dr: f64) -> (Option<f64>, bool) {
    let ir = r.to_bits();
    let idr = dr.to_bits();
    let de = (ir >> 52) as i32 - ((idr >> 52) & 0x7ff) as i32;
    let d = idr.wrapping_add(18) & (!0u64 >> 13);
    let refine = d <= 23 || de > 100;
    let fast = R::MODE != RoundingMode::Nearest
        && !refine
        && de > 50
        && (ir & (!0u64 >> 12)).wrapping_sub(8) < (1u64 << 52) - 16
        && (ir >> 52).wrapping_sub(0x1fe) < 0x619 - 0x1fe;
    if fast {
        (
            Some(round_sum_biased::<R>(r, -dr, below_half_gap(r))),
            refine,
        )
    } else {
        (None, refine)
    }
}

/// The correctly rounded reciprocal square root of `x` (`cr_rsqrt` of
/// CORE-MATH, in round-to-nearest).
pub fn rsqrt(x: f64) -> f64 {
    rsqrt_with::<crate::Nearest>(x)
}

/// The correctly rounded reciprocal square root of `x` in the rounding mode
/// `R`: the result of CORE-MATH's `cr_rsqrt` run under `fesetround` of that
/// mode, bit for bit, with the mode chosen by the type `R`
/// ([`Nearest`](crate::Nearest), [`Upward`](crate::Upward),
/// [`Downward`](crate::Downward) or [`TowardZero`](crate::TowardZero)) and
/// never by the hardware.
///
/// The result is the double that mode rounds the exact 1/sqrt(`x`) to: for
/// [`Upward`](crate::Upward) the least double not below it, for
/// [`Downward`](crate::Downward) and [`TowardZero`](crate::TowardZero) (the
/// result is positive) the greatest double not above it. The result is exact
/// when `x` is a power of 4 (including the subnormal ones). `rsqrt(+0)` is
/// +inf and `rsqrt(-0)` is -inf (division by zero), `rsqrt(+inf)` is +0, and
/// the reciprocal square root of a negative number (-inf included) is NaN
/// (invalid), in every mode.
#[inline]
pub fn rsqrt_with<R: Rounding>(x: f64) -> f64 {
    let ix = x.to_bits();
    // The C's `int e = ix.u>>52`: the exponent field with the sign bit above it.
    let e = (ix >> 52) as u32;
    let r;
    if e == 0 {
        if ix != 0 {
            // a positive subnormal
            r = x.sqrt() / x;
        } else {
            // x = +0
            return f64::INFINITY;
        }
    } else if e < 0x7fd {
        // common case: 2^-1022 <= x < 2^1022
        r = (1.0 / x) * x.sqrt();
    } else if e < 0x7ff {
        r = (4.0 / x) * (0.25 * x.sqrt());
    } else {
        let ax = ix << 1;
        if ax == 0 {
            // x = -0
            return f64::NEG_INFINITY;
        }
        if ax > 0x7ffu64 << 53 {
            // NaN
            return quieted(x);
        }
        if e >> 11 != 0 {
            // x < 0
            return DEFAULT_NAN;
        }
        // +Inf
        return 0.0;
    }
    // use Newton iteration r' = r - r/2*(r^2*x-1)
    let rx = r * x;
    let drx = fma(r, x, -rx);
    // rx + drx approximates r*x with about 106 bits
    let h = fma(r, rx, -1.0) + r * drx;
    let dr = (r * 0.5) * h;
    // h approximates r^2*x-1
    // dr approximates the correction term r/2*(r^2*x-1)
    let (fast, refine) = fast_sum::<R>(r, dr);
    if let Some(rf) = fast {
        return rf;
    }
    let mut rf = round_sum::<R>(r, -dr);
    if refine {
        rf = as_rsqrt_refine::<R>(rf, x);
    }
    rf
}
