// Correctly-rounded tangent function for binary64 value.
//
// Copyright (c) 2022-2025 Paul Zimmermann and Tom Hubrecht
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
// ExNative translated this file into Rust from src/binary64/tan/tan.c of CORE-MATH at the pinned revision 4531625f19bbc37c122cb3a6d3084c00db98a70a.
// Source map: `set_dd` is tan.c lines 1683-1745 and `reduce_fast` is lines 1747-1886.

//! Correctly rounded tangent of a binary64 value: the argument reduction of the fast path.

use super::a_mul;
use super::tables::T;
use crate::fma::fma;
use crate::{b, nearest_i64};

/// `set_dd` of CORE-MATH: `h + l` is `c1/2^64 + c0/2^128` rounded towards zero.
fn set_dd(mut c1: u64, mut c0: u64) -> (f64, f64) {
    let h;
    let l;
    if c1 != 0 {
        let e = u64::from(c1.leading_zeros());
        if e != 0 {
            c1 = (c1 << e) | (c0 >> (64 - e));
            c0 <<= e;
        }
        let f = 0x3fe - e;
        h = f64::from_bits((f << 52) | ((c1 << 1) >> 12));
        c0 = (c1 << 53) | (c0 >> 11);
        if c0 != 0 {
            let g = u64::from(c0.leading_zeros());
            if g != 0 {
                c0 <<= g;
            }
            l = f64::from_bits(((f - 53 - g) << 52) | ((c0 << 1) >> 12));
        } else {
            l = 0.0;
        }
    } else if c0 != 0 {
        let e = u64::from(c0.leading_zeros());
        let f = 0x3fe - 64 - e;
        // The most significant bit is shifted out; avoid a shift by 64 when c0 == 1.
        c0 = if e == 63 { 0 } else { c0 << (e + 1) };
        // Put the upper 52 bits of c0 into h.
        h = f64::from_bits((f << 52) | (c0 >> 12));
        // Put the lower 12 bits of c0 into l.
        c0 <<= 52;
        if c0 != 0 {
            let g = u64::from(c0.leading_zeros());
            c0 <<= g + 1;
            l = f64::from_bits(((f - 53 - g) << 52) | (c0 >> 12));
        } else {
            l = 0.0;
        }
    } else {
        h = 0.0;
        l = 0.0;
    }
    // Truncating two 64-bit words to a double-double adds an error of less than
    // 2^-106: |h + l - frac(x/(2pi))| < 2^-75.999 + 2^-106 < 2^-75.998.
    (h, l)
}

/// `reduce_fast` of CORE-MATH, for 0x1.7137449123ef6p-26 < x < +Inf: returns
/// `(h, l, i)` such that `i/2^11 + h + l` approximates frac(x/(2pi)) with
/// absolute error < 2^-104.815, |h| < 2^-11 and |l| < 2^-52.36.
#[inline(always)]
pub(super) fn reduce_fast(x: f64) -> (f64, f64, usize) {
    let mut h;
    let mut l;
    if x <= b(0x401921fb54442d17) {
        // x < 2*pi: |CH+CL - 1/(2pi)| < 2^-110.523
        const CH: f64 = b(0x3fc45f306dc9c883); // 0x1.45f306dc9c883p-3
        const CL: f64 = b(0xbc66b01ec5417056); // -0x1.6b01ec5417056p-57
        (h, l) = a_mul(CH, x); // exact
        l = fma(CL, x, l);
        // |h + l - x/(2pi)| < 2^-104.815 (see the analysis in the C).
    } else {
        let t = x.to_bits();
        let mut e = ((t >> 52) & 0x7ff) as i32; // 1025 <= e <= 2046
        // 2^(e-1023) <= x < 2^(e-1022); ulp(x) is a multiple of 2^(e-1075).
        let m = (1u64 << 52) | (t & 0xfffffffffffff);
        let mut c = [0u64; 3];
        // x = m/2^53 * 2^(e-1022)
        if e <= 1074 {
            // 1025 <= e <= 1074: 2^2 <= x < 2^52
            let v = u128::from(m) * u128::from(T[2]);
            let mut u = u128::from(m) * u128::from(T[1]);
            c[0] = (u as u64).wrapping_add((v >> 64) as u64);
            c[1] = ((u >> 64) as u64).wrapping_add(u64::from(c[0] < u as u64));
            u = u128::from(m) * u128::from(T[0]);
            c[1] = c[1].wrapping_add(u as u64);
            c[2] = ((u >> 64) as u64).wrapping_add(u64::from(c[1] < u as u64));
            // The number of low bits of c[2] contributing to frac(x/(2pi)).
            e = 1075 - e; // 1 <= e <= 50
        } else {
            // 1075 <= e <= 2046, 2^52 <= x < 2^1024
            let i = ((e - 1138 + 63) / 64) as usize; // ceil((e-1138)/64), 0 <= i <= 15
            let v = u128::from(m) * u128::from(T[i + 3]);
            let mut u = u128::from(m) * u128::from(T[i + 2]);
            c[0] = (u as u64).wrapping_add((v >> 64) as u64);
            c[1] = ((u >> 64) as u64).wrapping_add(u64::from(c[0] < u as u64));
            u = u128::from(m) * u128::from(T[i + 1]);
            c[1] = c[1].wrapping_add(u as u64);
            c[2] = ((u >> 64) as u64).wrapping_add(u64::from(c[1] < u as u64));
            u = u128::from(m) * u128::from(T[i]);
            c[2] = c[2].wrapping_add(u as u64);
            e = 1139 + ((i as i32) << 6) - e; // 1 <= e <= 64
        }
        // e is the number of bits of c[2] to ignore.
        if e == 64 {
            c[0] = c[1];
            c[1] = c[2];
        } else {
            c[0] = (c[1] << (64 - e)) | (c[0] >> e);
            c[1] = (c[2] << (64 - e)) | (c[1] >> e);
        }
        (h, l) = set_dd(c[1], c[0]);
        // |h + l - frac(x/(2pi))| < 2^-105.999.
    }

    // In both cases |h + l - frac(x/(2pi))| < 2^-104.815.
    let i = (h * b(0x40a0000000000000)).floor(); // 0x1p11
    h = fma(i, b(0xbf40000000000000), h); // -0x1p-11
    // i is an integer below 2^11: the `(int) i` of the C.
    (h, l, nearest_i64(i) as usize)
}
