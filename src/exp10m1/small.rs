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
// Source map: the arguments with |x| <= 2^-54 of `cr_exp10m1` (exp10m1.c lines 986-1056): `small` is that branch, with its table of exceptional cases (`EXCEPTIONS_SMALL`, lines 1027-1049) and `tiniest` its arguments with |x| <= 2^-104 (lines 997-1022, with the two exceptional subnormal arguments of lines 1002-1015). Rounding modes: every operation rounds in the mode `R`; the fused multiply-adds are `round_fma`, exact for every operand (its integer path takes the products below 2^-969).

//! The arguments of `cr_exp10m1` with |x| <= 2^-54, where 10^x - 1 is about
//! x * log(10).

use super::accurate::exceptional;
use super::fast::{LN10H, LN10L};
use super::helpers::a_mul;
use super::tables_exceptions_small::EXCEPTIONS_SMALL;
use crate::b;
use crate::rounding::{Rounding, RoundingMode, round_fma, round_product, round_sum, scale_pow2};

/// The two arguments in the subnormal range whose result the double-double
/// does not round correctly (the C's exceptional cases at lines 1002-1015):
/// a fused multiply-add of a product below 2^-1074 and a subnormal.
#[inline(always)]
fn subnormal_exception<R: Rounding>(x: f64) -> Option<f64> {
    let negative = x.is_sign_negative();
    let sign = |v: f64| if negative { -v } else { v };
    match x.to_bits() & (!0u64 >> 1) {
        // 0x0.086c73059343cp-1022
        0x000086c73059343c => Some(round_fma::<R>(
            -sign(b(0x1e60010000000000)), // 0x1.001p-537
            b(0x1e50000000000000),        // 0x1p-538
            sign(b(0x000136568740cb56)),  // 0x1.36568740cb56p-1026
        )),
        // 0x0.13a7b70d0248cp-1022
        0x00013a7b70d0248c => Some(round_fma::<R>(
            sign(b(0x1e5ffe0000000000)), // 0x0.fffp-537
            b(0x1e50000000000000),       // 0x1p-538
            sign(b(0x0002d41f3b972fc7)), // 0x1.6a0f9dcb97e38p-1025
        )),
        _ => None,
    }
}

/// The result for 0 < |x| <= 2^-104: x * log(10) in a double-double, whose
/// low part is "truncated" (the C's comment), computed on x * 2^106.
#[inline(always)]
fn tiniest<R: Rounding>(x: f64) -> f64 {
    // exceptional cases in the subnormal range
    if let Some(result) = subnormal_exception::<R>(x) {
        return result;
    }
    // scale x by 2^106
    let sx = x * b(0x4690000000000000);
    let (h, l) = a_mul::<R>(LN10H, sx);
    let l = round_fma::<R>(LN10L, sx, l);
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

/// `cr_exp10m1` for |x| <= 2^-54.
#[inline(always)]
pub(super) fn small<R: Rounding>(x: f64) -> f64 {
    let ax = x.to_bits() & (!0u64 >> 1);
    // we use special code when log(10)*|x| is very small, in which case the
    // double-double approximation h+l has its lower part l "truncated"
    if ax <= 0x3970000000000000 {
        // |x| <= 2^-104
        if x == 0.0 {
            // special case for 0
            return x;
        }
        return tiniest::<R>(x);
    }
    // 2^-104 < |x| <= 2^-54: the following exceptional cases have at least
    // 50 identical bits after the round bit, thus are hard to correctly
    // round with double-double arithmetic. They are sorted by increasing
    // values of the first entry (x).
    if let Some((hi, lo)) = exceptional(&EXCEPTIONS_SMALL, x) {
        return round_sum::<R>(hi, lo);
    }
    // the 2nd term of the Taylor expansion of 10^x-1 at x=0 is
    // log(10)^2/2*x^2
    const C2: f64 = b(0x40053524c73cea69); // log(10)^2/2
    let (h, l) = a_mul::<R>(LN10H, x);
    let l = round_fma::<R>(LN10L, x, l);
    // h+l approximates the first term x*log(10); we add C2*x^2 last, so that
    // in case there is a cancellation in LN10L*x+l, it will contribute more bits
    let l = round_fma::<R>(round_product::<R>(C2, x), x, l);
    round_sum::<R>(h, l)
}
