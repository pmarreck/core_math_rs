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
// Source map: the arguments with |x| <= 0x1.0527dbd87e24dp-51 of `cr_exp2m1` (exp2m1.c lines 871-1006): `small` is that branch, with its table of exceptional cases (`EXCEPTIONS_SMALL`, lines 918-989) and `tiniest` its arguments with |x| <= 2^-104 (lines 880-910). Rounding modes: every operation rounds in the mode `R`; the fused multiply-adds are `round_fma`, exact for every operand (its integer path takes the products below 2^-969).

//! The arguments of `cr_exp2m1` with |x| <= 0x1.0527dbd87e24dp-51, where
//! 2^x - 1 is about x * log(2).

use super::accurate::exceptional;
use super::fast::{LN2H, LN2L};
use super::helpers::a_mul;
use super::tables_exceptions_small::EXCEPTIONS_SMALL;
use crate::b;
use crate::rounding::{Rounding, RoundingMode, round_fma, round_product, round_sum, scale_pow2};

/// The result for 0 < |x| <= 2^-104: x * log(2) in a double-double, whose
/// low part is "truncated" (the C's comment), computed on x * 2^106.
#[inline(always)]
fn tiniest<R: Rounding>(x: f64) -> f64 {
    // scale x by 2^106
    let x = x * b(0x4690000000000000);
    let (h, l) = a_mul::<R>(LN2H, x);
    let l = round_fma::<R>(LN2L, x, l);
    let h2 = round_sum::<R>(h, l); // round to 53-bit precision
    // scale back, hoping to avoid double rounding
    let h2 = if R::MODE == RoundingMode::Nearest {
        h2 * b(0x3950000000000000)
    } else {
        scale_pow2::<R>(h2, -106).0
    };
    // now subtract back h2 * 2^106 from h to get the correction term
    let h = round_fma::<R>(-h2, b(0x4690000000000000), h);
    // add l
    let h = round_sum::<R>(h, l);
    // add h2 + h * 2^-106
    round_fma::<R>(h, b(0x3950000000000000), h2)
}

/// `cr_exp2m1` for |x| <= 0x1.0527dbd87e24dp-51 (and x not 0 handled here).
#[inline(always)]
pub(super) fn small<R: Rounding>(x: f64) -> f64 {
    let ax = x.to_bits() & (!0u64 >> 1);
    // we use special code when log(2)*|x| is very small, in which case the
    // double-double approximation h+l has its lower part l "truncated"
    if ax <= 0x3970000000000000 {
        // |x| <= 2^-104
        if x == 0.0 {
            // special case for 0
            return x;
        }
        return tiniest::<R>(x);
    }
    // 2^-104 < |x| <= 0x1.0527dbd87e24dp-51: the following exceptional cases
    // have at least 51 identical bits after the round bit, thus are hard to
    // correctly round with double-double arithmetic. They are sorted by
    // increasing values of the first entry (x).
    if let Some((hi, lo)) = exceptional(&EXCEPTIONS_SMALL, x) {
        return round_sum::<R>(hi, lo);
    }
    // the 2nd term of the Taylor expansion of 2^x-1 at x=0 is
    // log(2)^2/2*x^2
    const C2: f64 = b(0x3fcebfbdff82c58f); // log(2)^2/2
    let (h, l) = a_mul::<R>(LN2H, x);
    let l = round_fma::<R>(LN2L, x, l);
    // h+l approximates the first term x*log(2); we add C2*x^2 last, so that in
    // case there is a cancellation in LN2L*x+l, it will contribute more bits
    let l = round_sum::<R>(l, round_product::<R>(round_product::<R>(C2, x), x));
    round_sum::<R>(h, l)
}
