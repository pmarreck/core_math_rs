// Correctly rounded exp2 function for binary64 values.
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
// ExNative translated these helpers into Rust from src/binary64/exp2/exp2.c of CORE-MATH at the pinned revision 4531625f19bbc37c122cb3a6d3084c00db98a70a.
// Source map: `fasttwosum` is exp2.c lines 103-107; `fastsum` is lines 109-113; `muldd` is lines 115-119; `as_ldexp` is lines 140-157 (the portable branch); `as_todenormal` is lines 159-180 (its flag handling is in the status of each function). exp10.c and expm1.c have the same text for each (exp10.c lines 84-100, 115-150 and expm1.c lines 83-99, 129-144), except that muldd's two partial products are added in the other order in expm1.c, a sum that commutes.

//! The helpers that `exp2.c`, `exp10.c` and `expm1.c` of CORE-MATH share with
//! `exp.c` (src/exp/mod.rs has the same text, with its own source map), for
//! the three functions of this family.
//!
//! Each is `#[inline(always)]`: a generic function used by several modules is
//! otherwise compiled once for the mode and shared, which changes how the
//! compiler inlines it into each caller. They are copies, not uses, of exp's
//! so that exp's machine code does not depend on its relatives.

use crate::fma::fma;
use crate::rounding::{Rounding, round_product, round_sum};

/// `fasttwosum` of CORE-MATH: the sum and its rounding error, for |x| >= |y|.
///
/// Every operation rounds in the mode `R`, as the C's do under `fesetround`:
/// the sum, the difference `s - x` and the error `y - z`. For |x| >= |y| and
/// most other arguments of the C's calls the last two are exact; where they
/// are not, they are what the C computes in that mode.
#[inline(always)]
pub(crate) fn fasttwosum<R: Rounding>(x: f64, y: f64) -> (f64, f64) {
    let s = round_sum::<R>(x, y);
    let z = round_sum::<R>(s, -x);
    (s, round_sum::<R>(y, -z))
}

/// `fastsum` of CORE-MATH: the sum of two double-doubles.
#[inline(always)]
pub(crate) fn fastsum<R: Rounding>(xh: f64, xl: f64, yh: f64, yl: f64) -> (f64, f64) {
    let (sh, sl) = fasttwosum::<R>(xh, yh);
    (sh, round_sum::<R>(round_sum::<R>(xl, yl), sl))
}

/// `muldd` of CORE-MATH: the product of two double-doubles.
///
/// The fused multiply-add of `ch`, `xh` and `-ahhh` is the error of the
/// product `ahhh`, rounded in the mode, so it is exact in every mode and is
/// the same fused multiply-add.
#[inline(always)]
pub(crate) fn muldd<R: Rounding>(xh: f64, xl: f64, ch: f64, cl: f64) -> (f64, f64) {
    let ahhh = round_product::<R>(ch, xh);
    let cross = round_sum::<R>(round_product::<R>(ch, xl), round_product::<R>(cl, xh));
    (ahhh, round_sum::<R>(cross, fma(ch, xh, -ahhh)))
}

/// `as_ldexp` of CORE-MATH: `x` times 2^`i` by adding `i` to the exponent
/// field, without the checks `ldexp` makes.
#[inline(always)]
pub(crate) fn as_ldexp(x: f64, i: i64) -> f64 {
    f64::from_bits(x.to_bits().wrapping_add((i as u64) << 52))
}

/// `as_todenormal` of CORE-MATH: sets the exponent of a binary64 number to 0
/// (subnormal range) and clears its sign.
#[inline(always)]
pub(crate) fn as_todenormal(x: f64) -> f64 {
    f64::from_bits(x.to_bits() & (!0u64 >> 12))
}
