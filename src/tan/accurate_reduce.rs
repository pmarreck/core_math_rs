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
// Source map: `normalize` is tan.c lines 1514-1540, `reduce` is lines 1542-1669 and `reduce2` is lines 1671-1682.

//! Correctly rounded tangent of a binary64 value: the argument reduction of the accurate path.

use super::dint::Dint;
use super::tables::T;

/// `normalize` of CORE-MATH: shifts `x` so that `x.hi` has its most
/// significant bit set (if `x` is not 0).
pub(super) fn normalize(x: &mut Dint) {
    if x.hi != 0 {
        let cnt = u64::from(x.hi.leading_zeros());
        if cnt != 0 {
            x.hi = (x.hi << cnt) | (x.lo >> (64 - cnt));
            x.lo <<= cnt;
        }
        x.ex -= cnt as i64;
    } else if x.lo != 0 {
        let cnt = u64::from(x.lo.leading_zeros());
        x.hi = x.lo << cnt;
        x.lo = 0;
        x.ex -= 64 + cnt as i64;
    }
}

/// `reduce` of CORE-MATH: approximates X/(2pi) mod 1. If `x` is the input
/// value and `y` the output, |y - (x/(2pi) mod 1)| < 2^-126.67 |y|. `x` is
/// normalized at input and at output.
#[inline(always)]
pub(super) fn reduce(x: &mut Dint) {
    let mut e = x.ex as i32;

    if e <= 1 {
        // |X| < 2: multiply by T[0]/2^64 + T[1]/2^128, where
        // |T[0]/2^64 + T[1]/2^128 - 1/(2pi)| < 2^-130.22.
        let mut u = u128::from(x.hi) * u128::from(T[1]);
        let tiny = u as u64;
        x.lo = (u >> 64) as u64;
        u = u128::from(x.hi) * u128::from(T[0]);
        x.lo = x.lo.wrapping_add(u as u64);
        x.hi = ((u >> 64) as u64).wrapping_add(u64::from(x.lo < u as u64));
        e = x.ex as i32;
        normalize(x);
        e -= x.ex as i32;
        // Put the upper e bits of tiny into x.lo.
        if e != 0 {
            x.lo |= tiny >> (64 - e);
        }
        return;
    }

    // Now 2 <= e <= 1024. The upper word of X, hi/2^64*2^e, times
    // T[i]/2^((i+1)*64) yields hi*T[i]/2^128 * 2^(e-i*64): only the values of
    // i with -127 <= e-64i <= 127 contribute (4 consecutive values of T[i]).
    let i = if e < 127 {
        0
    } else {
        ((e - 127 + 64 - 1) / 64) as usize // ceil((e-127)/64), 0 <= i <= 15
    };
    let hi = u128::from(x.hi);
    let mut c = [0u64; 5];
    let mut u = hi * u128::from(T[i + 3]); // i+3 <= 18
    c[0] = u as u64;
    c[1] = (u >> 64) as u64;
    u = hi * u128::from(T[i + 2]);
    c[1] = c[1].wrapping_add(u as u64);
    c[2] = ((u >> 64) as u64).wrapping_add(u64::from(c[1] < u as u64));
    u = hi * u128::from(T[i + 1]);
    c[2] = c[2].wrapping_add(u as u64);
    c[3] = ((u >> 64) as u64).wrapping_add(u64::from(c[2] < u as u64));
    u = hi * u128::from(T[i]);
    c[3] = c[3].wrapping_add(u as u64);
    c[4] = ((u >> 64) as u64).wrapping_add(u64::from(c[3] < u as u64));

    // {c, 5} = hi*(T[i]+T[i+1]/2^64+T[i+2]/2^128+T[i+3]/2^192); shift it by f
    // bits to the left (hi*T[i]/2^128 is multiplied by 2^f).
    let f = e - 64 * (i as i32);
    let tiny = if f < 64 {
        x.hi = (c[4] << f) | (c[3] >> (64 - f));
        x.lo = (c[3] << f) | (c[2] >> (64 - f));
        (c[2] << f) | (c[1] >> (64 - f))
    } else if f == 64 {
        x.hi = c[3];
        x.lo = c[2];
        c[1]
    } else {
        // 65 <= f <= 127: this case can only occur when e >= 65.
        let g = f - 64; // 1 <= g <= 63
        // Compute an extra term.
        u = (hi * u128::from(T[i + 4])) >> 64; // i+4 <= 19
        c[0] = c[0].wrapping_add(u as u64);
        let carry = u128::from(c[0]) < u;
        c[1] = c[1].wrapping_add(u64::from(carry));
        c[2] = c[2].wrapping_add(u64::from(carry && c[1] == 0));
        c[3] = c[3].wrapping_add(u64::from(carry && c[1] == 0 && c[2] == 0));
        c[4] = c[4].wrapping_add(u64::from(carry && c[1] == 0 && c[2] == 0 && c[3] == 0));
        x.hi = (c[3] << g) | (c[2] >> (64 - g));
        x.lo = (c[2] << g) | (c[1] >> (64 - g));
        (c[1] << g) | (c[0] >> (64 - g))
    };
    // The approximation error between X/(2pi) mod 1 and
    // hi/2^64 + lo/2^128 + tiny/2^192 is less than 2^-191 (absolute).
    x.ex = 0;
    normalize(x);
    // The worst case (for 2^25 <= x < 2^1024) is x.ex = -61, attained for
    // |x| = 0x1.6ac5b262ca1ffp+851.
    if x.ex < 0 {
        // Put the upper -ex bits of tiny into the low bits of lo.
        x.lo |= tiny >> (64 + x.ex);
    }
    // The relative error is bounded by 2^-126.67.
}

/// `reduce2` of CORE-MATH: given `x` with 0 <= x < 1, returns `i` and
/// modifies `x` such that the input is i/2^11 + the output, with
/// 0 <= output < 2^-11. This operation is exact.
pub(super) fn reduce2(x: &mut Dint) -> usize {
    if x.ex <= -11 {
        return 0;
    }
    let sh = 64 - 11 - x.ex;
    let i = (x.hi >> sh) as usize;
    x.hi &= (1u64 << sh) - 1;
    normalize(x);
    i
}
