// Correctly-rounded atan2 function for two binary64 values.
//
// Copyright (c) 2024-2026 Paul Zimmermann and Alexei Sibidanov
// Copyright (c) 2026 eth100tx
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
// ExNative translated this file into Rust from src/binary64/atan2/atan2.c of CORE-MATH at the pinned revision 441f0ee772d5643ff21b223ebdaf320505302694.
// Source map: `atan2_accurate` is atan2.c lines 205-401.

//! The accurate path of `cr_atan2`, in 192-bit arithmetic.

use super::quotient::quotient;
use super::refine_tables::{P, Q};
use super::signed_pi;
use super::tint::{PI, PI2, add_tint, div_tint, div_tint_d, mul_tint, tint_tod};
use crate::b;
use crate::rounding::{Rounding, round_fma};

/// The C's `fma(t, -0x1p-54, t)` in the mode: the result for an exact quotient `t`
/// of at most 0x1.d12ed0af1a27fp-27 in magnitude (`t` or the double next to it,
/// toward zero or away from it as the mode says).
#[inline(always)]
fn tiny_quotient<R: Rounding>(t: f64) -> f64 {
    round_fma::<R>(t, -b(0x3c90000000000000), t)
}

/// `atan2_accurate` of CORE-MATH: a type [29,29] rational approximation of
/// atan(z) for 0 <= z <= 1.
///
/// The C also keeps the floating-point environment (flags and `errno` for
/// underflow); only the result is kept here, the flags being unobservable.
/// The error is the closest result where the C gives up (see `tint_tod`).
///
/// The mode `R` is the C's rounding mode (the C never reads it). The
/// approximation is computed in integers and does not depend on it, except for
/// the first guess of each 1/a (`div_tint`), whose low bits the give-up
/// reports. The mode is in the answers that are a double operation: the sums
/// of the two parts of pi, the fused multiply-add `t - 2^-54 t` of the tiny
/// exact quotients, the zero a quotient that underflows gives, and the
/// conversion `tint_tod`.
///
/// The C's own `t = y / x` and the fused multiply-adds that test it are
/// rounded in the mode too (`quotient`, `round_fma`), so the branches on `t`
/// are the C's in each mode.
pub(super) fn atan2_accurate<R: Rounding>(y: f64, x: f64) -> Result<f64, f64> {
    // First check when t=y/x is small and exact and x > 0, since for
    // |t| <= 0x1.d12ed0af1a27fp-27, atan(t) rounds to t (to nearest).
    let t = quotient::<R>(y, x);

    // If t is exact and underflows, then atan(y/x) rounds to t for x > 0,
    // to pi for y > 0 and x < 0, and to -pi for x, y < 0.
    if t == 0.0 {
        if x > 0.0 {
            return Ok(t);
        }
        return Ok(signed_pi::<R>(y <= 0.0));
    }
    let corr = round_fma::<R>(t, x, -y);
    if corr == 0.0 && x > 0.0 && t.abs() <= b(0x3e4d12ed0af1a27f) {
        // Warning: if y is in the subnormal range, t might differ from y/x
        // If |y| >= 2^-969, then since t*x has at most 106 significant bits,
        // and t*x ~ y, the lower bit of t*x is >= 2^-1074, thus there is no
        // underflow in t*x-y.
        if y.abs() >= b(0x06c0000000000000) {
            return Ok(tiny_quotient::<R>(t));
        }
        // Now |y| < 2^-969, since x >= 2^-1074, then t <= 2^105, thus we can
        // scale y and t by 2^105, which will ensure t*x-y does not underflow.
        let corr = round_fma::<R>(t * b(0x4680000000000000), x, -y * b(0x4680000000000000));
        if corr == 0.0 {
            return Ok(tiny_quotient::<R>(t));
        }
    }

    // (The C's `#if 0` check for worst cases with tiny y/x is not compiled.)

    let inv = y.abs() > x.abs();
    let mut z = if inv {
        div_tint_d::<R>(x, y)
    } else {
        div_tint_d::<R>(y, x)
    };

    // When |y/x| < 2^-27, x > 0, atan(y/x) rounds to the same value as y/x
    // pertubed by a small amount towards zero (here we subtract 2 to z.l).
    // But since the Taylor expansion of atan(t) is t - t^3/3 + O(t^5),
    // we have a relative error bounded by t^2/2 for t small enough.
    // We thus need |y/x| < 2^-96 so that this error is less than 1 ulp.
    if !inv && x > 0.0 && z.ex <= -96 {
        z.l = z.l.wrapping_sub(2);
        z.m = z.m.wrapping_sub(u64::from(z.l < 2));
        z.h = z.h.wrapping_sub(u64::from(z.m < 1));
        return tint_tod::<R>(&z, 1, y, x);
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
    // The routine errPsplit(e,13) in atan2.sage gives a relative error bound
    // of 2^-184.14 for |p - z*P(z)|, for -11 <= e <= 0, which corresponds
    // to 2^-12 <= z <= 1.
    // The routine errQsplit(e,12) in atan2.sage gives a relative error bound
    // of 2^-184.19 for |q - Q(z)|, for -11 <= e <= 0, which corresponds
    // to 2^-12 <= z <= 1.
    // divide p by q
    z = div_tint::<R>(&p, &q);
    // The relative error of div_tint() is <= 2^-185.53, thus we have:
    // z*P(z)/Q(z) = atan(z) * (1 + eps0) with |eps0| < 3.99613e-59
    // z = y/x * (1 + eps1) with |eps1| < 2^-185.53
    // p = z*P(z) * (1 + eps2) with |eps2| < 2^-184.14
    // q = Q(z) * (1 + eps3)   with |eps3| < 2^-184.19
    // newz = p/q * (1 + eps4) with |eps4| < 2^-185.53
    // The equality z = y/x * (1 + eps1) gives
    // atan(z) = atan(y/x) + eps1*y/x * 1/(1+theta^2) for theta in (z,y/x).
    // Thus |atan(z) - atan(y/x)| <= |eps1*y/x| which yields
    // |atan(z) - atan(y/x)|/|atan(y/x)| <= |eps1*y/x|/|atan(y/x)|
    // Since t/atan(t) is bounded by 1/atan(1) for 0 <= x <= 1, this yields:
    // atan(z) = atan(y/x) * (1 + eps5) with |eps5| <= eps1/atan(1) < 2^-185.18.
    // In summary we have:
    // newz = atan(y/x)*(1+eps0)*(1+eps2)*(1+eps4)*(1+eps5)/(1+eps3)
    // thus:
    // newz = atan(y/x)*(1+eps6) with |eps6| < 2^-182.63.
    // This corresponds to a maximal error of 2^-182.63*2^192 <= 662 ulps.
    let mut err: u64 = 662; // error bound in case inv=0 and x > 0
    z.sgn = sz; // restore sign
    // Now z approximates atan(y/x) for inv=0, and atan(x/y) for inv=1,
    // with -pi/4 < z < pi/4.
    if inv {
        // if x/y > 0 thus atan(x/y) > 0 we apply pi/2 - atan(x/y)
        // if x/y < 0 thus atan(x/y) < 0 we apply -pi/2 - atan(x/y)
        if z.sgn == 0 {
            // 0 < atan(x/y) < pi/4
            z.sgn = 1;
            z = add_tint(&PI2, &z);
            // Now pi/4 < z < pi/2. The absolute error on z was bounded by
            // 2^-182.63*pi/4, the error on PI2 is bounded by 2^-197.96, and
            // the add_tint() error is bounded by 2 ulp(pi/2) = 2^-190,
            // which yields a total error < 2^-182.63*pi/4 + 2^-197.96 + 2^-190
            // < 2^-182.967. Relatively to ulp(pi/4) this is less than 524.
        } else {
            // -pi/4 < atan(x/y) < 0
            z = add_tint(&PI2, &z);
            z.sgn = 1;
            // Now -pi/2 < z < -pi/4. The same error analysis as above applies,
            // thus we get the same bound of 524 ulps.
        }
        err = 524;
    }
    // now -pi/2 < z < pi/2
    // if x is negative we go to the opposite quadrant
    if x < 0.0 {
        if z.sgn == 0 {
            // 1st quadrant -> 3rd quadrant (subtract pi)
            z.sgn = 1;
            z = add_tint(&PI, &z);
            z.sgn = 1;
            // We had 0 < z < pi/2 thus now -pi < z < -pi/2.
            // The absolute error on z was bounded by max(2^-182.63*pi/4,2^-182.967)
            // = 2^-182.967, that on PI is bounded by 2^-196.96, and the add_tint()
            // error is bounded by 2 ulp(pi) = 2^-189, which yields a total error
            // < 2^-182.967 + 2^-196.96 + 2^-189 < 2^-182.945.
            // Relatively to ulp(pi/2) this is less than 266 ulps.
        } else {
            // 4th quadrant -> 2nd quadrant (add pi)
            z = add_tint(&PI, &z);
            // If inv=0 we had -pi/4 < z < 0 thus now 3pi/4 < z < pi.
            // If inv=1 we had -pi/2 < z < -pi/4 thus now pi/2 < z < 3pi/4.
            // The same analysis as above applies, and we get the same bound
            // of 266 ulps.
        }
        err = 266;
    }
    tint_tod::<R>(&z, err, y, x)
}
