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
// Source map: `a_mul`, `s_mul`, `d_mul`, `fast_two_sum` and `fast_sum` are exp10m1.c lines 84-88, 90-95, 97-103, 105-114 and 116-124 (copied there from pow.c and the other exp functions); each takes the rounding mode as a type, and in `Nearest` is the plain C operation (the fast paths), while in another mode each operation rounds as the C does under `fesetround` (the accurate paths): products by `round_product`, sums by `round_sum`, fused multiply-adds by `round_fma`.

//! The double-double helpers of `cr_exp10m1`, in the rounding mode `R`.

use crate::fma::fma;
use crate::rounding::{Rounding, round_fma, round_product, round_sum};

/// Multiplies exactly a and b, such that hi + lo = a * b. The fused
/// multiply-add is the error of the rounded product, exact in every mode.
#[inline(always)]
pub(super) fn a_mul<R: Rounding>(a: f64, b: f64) -> (f64, f64) {
    let hi = round_product::<R>(a, b);
    (hi, fma(a, b, -hi))
}

/// Multiplies a double with a double double: a * (bh + bl).
#[inline(always)]
pub(super) fn s_mul<R: Rounding>(a: f64, bh: f64, bl: f64) -> (f64, f64) {
    let (hi, lo) = a_mul::<R>(a, bh); // exact
    (hi, round_fma::<R>(a, bl, lo))
}

/// Returns (ah + al) * (bh + bl) - (al * bl).
#[inline(always)]
pub(super) fn d_mul<R: Rounding>(ah: f64, al: f64, bh: f64, bl: f64) -> (f64, f64) {
    let (hi, lo) = a_mul::<R>(ah, bh);
    let lo = round_fma::<R>(ah, bl, lo);
    (hi, round_fma::<R>(al, bh, lo))
}

/// Adds a + b, assuming |a| >= |b|.
#[inline(always)]
pub(super) fn fast_two_sum<R: Rounding>(a: f64, b: f64) -> (f64, f64) {
    let hi = round_sum::<R>(a, b);
    let e = round_sum::<R>(hi, -a); // exact in round-to-nearest
    (hi, round_sum::<R>(b, -e)) // exact in round-to-nearest
}

/// Adds a + (bh + bl), assuming |a| >= |bh|.
#[inline(always)]
pub(super) fn fast_sum<R: Rounding>(a: f64, bh: f64, bl: f64) -> (f64, f64) {
    let (hi, lo) = fast_two_sum::<R>(a, bh);
    (hi, round_sum::<R>(lo, bl))
}
