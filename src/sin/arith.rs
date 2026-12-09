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
// Source map: `fasttwosum` is sin.c lines 264-268, `fastsum` lines 270-274 and `muldd` lines 276-288, each operation rounded in the rounding mode.

//! The double-double helpers of the accurate path, in each rounding mode.
//!
//! `fasttwosum` and `muldd` of `super` are those of the C, in round-to-nearest
//! and kept exactly as they were, so that `sin` keeps its machine code. These
//! are the same operations with every one of them rounded in the mode `R`, as
//! the C's are under `fesetround` (`Nearest` gives the plain operations).

use crate::fma::fma;
use crate::rounding::{Rounding, round_product, round_sum};

/// `fasttwosum` of CORE-MATH: the sum and its rounding error, for |x| >= |y|.
#[inline(always)]
pub(super) fn fasttwosum<R: Rounding>(x: f64, y: f64) -> (f64, f64) {
    let s = round_sum::<R>(x, y);
    let z = round_sum::<R>(s, -x);
    (s, round_sum::<R>(y, -z))
}

/// `muldd` of CORE-MATH: the product of two double-doubles.
///
/// The fused multiply-add is the error of the product `ahhh` rounded in the
/// mode, which is exact in every mode, so it is the same fused multiply-add.
#[inline(always)]
pub(super) fn muldd<R: Rounding>(xh: f64, xl: f64, ch: f64, cl: f64) -> (f64, f64) {
    let ahhh = round_product::<R>(xh, ch);
    let cross = round_sum::<R>(round_product::<R>(xh, cl), round_product::<R>(xl, ch));
    (ahhh, round_sum::<R>(cross, fma(xh, ch, -ahhh)))
}

/// `fastsum` of CORE-MATH: the sum of two double-doubles.
#[inline(always)]
pub(super) fn fastsum<R: Rounding>(xh: f64, xl: f64, yh: f64, yl: f64) -> (f64, f64) {
    let (sh, sl) = fasttwosum::<R>(xh, yh);
    (sh, round_sum::<R>(round_sum::<R>(xl, yl), sl))
}
