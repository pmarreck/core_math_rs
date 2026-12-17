// Correctly-rounded atan2pi function for two binary64 values.
//
// Copyright (c) 2023-2025 Paul Zimmermann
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
// ExNative translated this file into Rust from src/binary64/atan2pi/atan2pi.c of CORE-MATH at the revision pinned in flake.nix.
// Source map: `atan2pi_accurate` is lines 211-387, with `atan2pi_begin` and `atan2pi_end` parts for the division by pi. The modes: the constants that the C writes as sums (`0.5 - 0x1p-55`) are the sums of the mode, and `tint_tod` ends in the mode (tint.rs).

//! The accurate path of `cr_atan2pi`, in 192-bit arithmetic.

use super::refine_tables::{P, Q};
use super::tint::{ONE, ONE_HALF, ONE_OVER_PI, add_tint, div_tint, div_tint_d, mul_tint, tint_tod};
use crate::b;
use crate::rounding::{Rounding, round_sum};

/// `atan2pi_accurate` of CORE-MATH: a type [29,29] rational approximation of
/// atan(z) for 0 <= z <= 1, in the mode `R`.
///
/// The C also keeps the floating-point environment (flags and `errno` for
/// underflow); only the result is kept here, the flags being unobservable.
/// The error is the closest result where the C gives up (see `tint_tod`).
#[inline(never)]
pub(super) fn atan2pi_accurate<R: Rounding>(y: f64, x: f64) -> Result<f64, f64> {
    let absy = y.abs();
    let absx = x.abs();
    let inv = absy > absx;
    if absy == absx {
        return Ok(if y > 0.0 {
            if x > 0.0 { 0.25 } else { 0.75 } // 1st and 2nd quadrant
        } else if x < 0.0 {
            -0.75
        } else {
            -0.25 // 3rd and 4th quadrant
        });
    }
    let mut z;
    if inv {
        // case |y| > |x|
        // avoid spurious underflow in div_tint_d() below
        let ex = ((x.to_bits() >> 52) & 0x7ff) as i32;
        let ey = ((y.to_bits() >> 52) & 0x7ff) as i32;
        // For |y/x| large, atan2pi(y,x) is close to 1/2 or -1/2. More precisely,
        // for z > 0x1.45f306dc9c882p+53, atanpi(z) rounds to 1/2 to nearest.
        // When x < 0, since atan2pi(y,x) > 1/2 for y>0, we get 1/2 for even a
        // smaller value of |y/x|.
        if ey - ex > 54 {
            // |y/x| > 2^54
            let half = 0.5;
            return Ok(if x > 0.0 {
                if y > 0.0 {
                    round_sum::<R>(half, -b(0x3c80000000000000))
                } else {
                    round_sum::<R>(-half, b(0x3c80000000000000))
                }
            } else if y > 0.0 {
                round_sum::<R>(half, b(0x3c90000000000000))
            } else {
                round_sum::<R>(-half, -b(0x3c90000000000000))
            });
        }
        z = div_tint_d(x, y);
    } else {
        // |x| >= |y|
        if x < 0.0 {
            // avoid spurious underflow in div_tint_d() below
            let ex = ((x.to_bits() >> 52) & 0x7ff) as i32;
            let ey = ((y.to_bits() >> 52) & 0x7ff) as i32;
            // For |y/x| small and x < 0, atan2pi(y,x) is close to 1 or -1.
            // More precisely, for z <= 0x1.921fb54442d18p-53, 1-atanpi(z)
            // rounds to 1 to nearest.
            if ey - ex < -54 {
                // |y/x| < 2^-54
                return Ok(if y > 0.0 {
                    round_sum::<R>(1.0, -b(0x3c90000000000000))
                } else {
                    round_sum::<R>(-1.0, b(0x3c90000000000000))
                });
            }
        }
        z = div_tint_d(y, x);
    }
    // below when we write y/x it should be read x/y when |x/y| < 1
    // |z - y/x| < 2^-185.53 * |z| (relative error from div_tint_d)
    // the rational approximation is only for z > 0, it is not antisymmetric
    let sz = z.sgn;
    z.sgn = 0;
    let mut p = P[29];
    let mut q = Q[29];
    for i in (0..=28).rev() {
        p = mul_tint(&p, &z);
        q = mul_tint(&q, &z);
        p = add_tint(&p, &P[i]);
        q = add_tint(&q, &Q[i]);
    }
    // multiply p by z
    p = mul_tint(&p, &z);
    // The relative errors of p and q (2^-184.14 and 2^-184.19) and of div_tint
    // (2^-185.53) give the error of 2^-182.63 relatively to atan(y/x).
    // divide p by q
    z = div_tint(&p, &q);
    // multiply by 1/pi
    z = mul_tint(&z, &ONE_OVER_PI);
    // z_out = atan(y/x)/pi * (1+eps9) with |eps9| < 2^-182.586, a maximal error
    // of 683 ulps.
    let mut err: u64 = 683; // error bound in case inv=0 and x > 0
    z.sgn = sz; // restore sign
    // Now z approximates atanpi(y/x) for inv=0, and atanpi(x/y) for inv=1,
    // with -1/4 < z < 1/4.
    if inv {
        // if x/y > 0 thus atan(x/y) > 0 we apply 1/2 - atanpi(x/y)
        // if x/y < 0 thus atan(x/y) < 0 we apply -1/2 - atanpi(x/y)
        if z.sgn == 0 {
            // 0 < atanpi(x/y) < 1/4
            z.sgn = 1;
            z = add_tint(&ONE_HALF, &z);
            // Now 1/4 < z < 1/2: the error is less than 346 ulps of 1/4.
        } else {
            // -1/4 < atanpi(x/y) < 0
            z = add_tint(&ONE_HALF, &z);
            z.sgn = 1;
            // Now -1/2 < z < -1/4: the same bound.
        }
        err = 346;
    }
    // now -1/2 < z < 1/2
    // if x is negative we go to the opposite quadrant
    if x < 0.0 {
        if z.sgn == 0 {
            // 1st quadrant -> 3rd quadrant (subtract 1)
            z.sgn = 1;
            z = add_tint(&ONE, &z);
            z.sgn = 1;
            // We had 0 < z < 1/2 thus now -1 < z < -1/2: less than 177 ulps of 1/2.
        } else {
            // 4th quadrant -> 2nd quadrant (add 1)
            z = add_tint(&ONE, &z);
            // We had -1/2 < z < 0 thus now 1/2 < z < 1: the same bound.
        }
        err = 177;
    }
    tint_tod::<R>(&z, err)
}
