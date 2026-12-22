// Correctly-rounded sine of binary32 value.
//
// Copyright (c) 2022-2025 Alexei Sibidanov.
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
// ExNative translated this file into Rust from src/binary32/sin/sinf.c of CORE-MATH at the revision pinned in flake.nix.
// Source map: `rbig` and `as_sinf_big` are the C's of those names (the reduction of an argument of at least 2^26 by 2/pi with 128-bit integers, and the evaluation after it). Rounding modes: as in mod.rs.

//! The sine of a binary32 value whose magnitude exceeds 2^26.

use super::polynomials;
use super::tables::{IPI, TB};
use crate::b;
use crate::nan::{DEFAULT_NAN32, quieted32};
use crate::rounding::{Rounding, RoundingMode, int_to_f64, round_product, round_sum, to_f32};

/// The C's `(double) v` for a 64-bit integer, in the mode.
#[inline(always)]
fn to_double<R: Rounding>(v: i64) -> f64 {
    if R::MODE == RoundingMode::Nearest {
        v as f64
    } else {
        int_to_f64::<R>(v).0
    }
}

/// `rbig` of the C: for 155 <= (the biased exponent of `u`) < 255, the
/// reduction of the argument by pi/2 with its quotient, from 128-bit products
/// with the bits of 2/pi.
#[inline(never)]
fn rbig<R: Rounding>(u: u32) -> (f64, i32) {
    let e = ((u >> 23) & 0xff) as i32;
    let m = u64::from(u & (!0u32 >> 9)) | 1 << 23;
    let p0 = u128::from(m) * u128::from(IPI[0]);
    let mut p1 = u128::from(m) * u128::from(IPI[1]);
    p1 += p0 >> 64;
    let mut p2 = u128::from(m) * u128::from(IPI[2]);
    p2 += p1 >> 64;
    let mut p3 = u128::from(m) * u128::from(IPI[3]);
    p3 += p2 >> 64;
    let (p3h, p3l, p2l, p1l) = ((p3 >> 64) as u64, p3 as u64, p2 as u64, p1 as u64);
    let k = e - 124;
    let s = (k - 23) as u32;
    // In the C's only call, 155 <= e <= 254, so 28 <= k <= 127 and 5 <= s <= 104.
    let (i, a): (i32, i64) = if s < 64 {
        (
            (p3h << s | p3l >> (64 - s)) as i32,
            (p3l << s | p2l >> (64 - s)) as i64,
        )
    } else if s == 64 {
        (p3l as i32, p2l as i64)
    } else {
        (
            (p3l << (s - 64) | p2l >> (128 - s)) as i32,
            (p2l << (s - 64) | p1l >> (128 - s)) as i64,
        )
    };
    let sgn = (u as i32) >> 31;
    let sm = a >> 63;
    let i = i.wrapping_sub(sm as i32);
    // The conversion of the 64-bit integer to double rounds in the mode, as the C's does;
    // the product by 2^-64 is exact.
    let z = to_double::<R>(a ^ i64::from(sgn)) * b(0x3bf0000000000000);
    (z, (i ^ sgn).wrapping_sub(sgn))
}

/// `as_sinf_big` of the C: the sine of an argument of magnitude above 2^26, a
/// NaN or an infinity.
#[inline(never)]
pub(super) fn as_sinf_big<R: Rounding>(x: f32) -> f32 {
    let t = x.to_bits();
    let ax = t << 1;
    if ax >= 0xff << 24 {
        // nan or +-inf
        if ax << 8 != 0 {
            return quieted32(x); // nan
        }
        return DEFAULT_NAN32; // an infinity: invalid
    }
    let (z, ia) = rbig::<R>(t);
    let (_, aa, bb) = polynomials::<R>(z);
    let s0 = TB[(ia & 31) as usize];
    let c0 = TB[(ia.wrapping_add(8) & 31) as usize];
    let inner = round_sum::<R>(
        round_product::<R>(aa, c0),
        -round_product::<R>(bb, round_product::<R>(z, s0)),
    );
    to_f32::<R>(round_sum::<R>(s0, round_product::<R>(z, inner)))
}
