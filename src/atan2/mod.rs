// Correctly-rounded atan2 function for two binary64 values.
//
// Copyright (c) 2024-2025 Paul Zimmermann and Alexei Sibidanov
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
// ExNative translated this file into Rust from src/binary64/atan2/atan2.c of CORE-MATH at the pinned revision b438e5e4d8d3b0b6c2002fdc6230c3bb7a96b502.
// Source map: the constants are atan2.c lines 55-65; `fasttwosum` and `fastsum` are lines 403-415; `as_atan2_special` is lines 417-465 and `atan2_in` is cr_atan2, lines 467-592, with `atan2` and `try_atan2` its two public forms. The accurate path atan2_accurate (lines 205-401) is in refine.rs and its helpers (tint.h) in tint.rs. Rounding modes (`atan2_with`, `atan2_status`): the arithmetic stays in round-to-nearest, as in the C when it runs to nearest, and the operations whose rounding the C leaves to the hardware's mode are the mode's (see modes.rs); `quotient.rs` and `status.rs` are ours.

//! Correctly rounded atan2 of two binary64 values: the fast path.

#[cfg(test)]
mod exact;
#[cfg(test)]
mod known;
mod modes;
mod quotient;
mod refine;
mod refine_tables;
mod status;
mod tables;
mod tint;

use crate::fma::fma;
use crate::nan::quieted_of_two;
use crate::rounding::{Nearest, Rounding, RoundingMode, decide, round_sum};
use crate::{RoundingUnproven, b};
pub use modes::atan2_with;
use refine::atan2_accurate;
pub use status::atan2_status;
use tables::{F2, O, T2};

const MASK: u64 = 0x7fffffffffffffff; // 2^63-1 (mask the sign bit)

// PI_H+PI_L approximates pi with error bounded by 2^-108.041
const PI_H: f64 = b(0x400921fb54442d18);
const PI_L: f64 = b(0x3ca1a62633145c07);
// PI_OVER2_H+PI_OVER2_L approximates pi/2 with error bounded by 2^-109.041
const PI_OVER2_H: f64 = b(0x3ff921fb54442d18);
const PI_OVER2_L: f64 = b(0x3c91a62633145c07);

/// `fasttwosum` of CORE-MATH: the sum and its rounding error, for |x| >= |y|.
fn fasttwosum(x: f64, y: f64) -> (f64, f64) {
    let s = x + y;
    let z = s - x;
    (s, y - z)
}

/// `fastsum` of CORE-MATH.
fn fastsum(xh: f64, xl: f64, yh: f64, yl: f64) -> (f64, f64) {
    let (sh, sl) = fasttwosum(xh, yh);
    (sh, (xl + yl) + sl)
}

/// The C's `PI_H + PI_L` (or `-PI_H - PI_L` for a negative result) in the
/// mode: pi rounded as the mode does.
#[inline(always)]
fn signed_pi<R: Rounding>(negative: bool) -> f64 {
    if negative {
        round_sum::<R>(-PI_H, -PI_L)
    } else {
        round_sum::<R>(PI_H, PI_L)
    }
}

/// The same for pi/2.
#[inline(always)]
fn signed_half_pi<R: Rounding>(negative: bool) -> f64 {
    if negative {
        round_sum::<R>(-PI_OVER2_H, -PI_OVER2_L)
    } else {
        round_sum::<R>(PI_OVER2_H, PI_OVER2_L)
    }
}

/// `as_atan2_special` of CORE-MATH: the zeros, the infinities and the NaNs. Its
/// sums of the two parts of a multiple of pi (an inexact result) are the
/// mode's; every other result is exact.
fn as_atan2_special<R: Rounding>(y0: f64, x0: f64) -> f64 {
    let iy = y0.to_bits();
    let ix = x0.to_bits();
    let aiy = iy << 1;
    let aix = ix << 1;

    if aiy >= 0x7ff_u64 << 53 || aix >= 0x7ff_u64 << 53 {
        // NaN or Inf
        if aiy > 0x7ff_u64 << 53 || aix > 0x7ff_u64 << 53 {
            // the C's `y0 + x0`, whose NaN the chip picks: a signaling NaN
            // before a quiet one, else y0, quieted (nan.rs)
            return quieted_of_two(y0, x0);
        }
        // Now neither y nor x is NaN, but at least one is +Inf or -Inf
        if aiy == 0x7ff_u64 << 53 && aix == 0x7ff_u64 << 53 {
            // both y and x are +/-Inf
            // BEGIN GENERATED FINF from atan2/atan2.c finf (tools/tables)
            const FINF: [[f64; 2]; 2] = [
                [b(0x3c80000000000000), b(0x3fe921fb54442d18)],
                [b(0x3c90000000000000), b(0x4002d97c7f3321d2)],
            ];
            // END GENERATED FINF
            // atan2 (+/-Inf,-Inf) = +/-3pi/4
            // atan2 (+/-Inf,+Inf) = +/-pi/4
            let [low, high] = FINF[(ix >> 63) as usize];
            return round_sum::<R>(high.copysign(y0), low.copysign(y0));
        }
        // now only one of y and x is +/-Inf
        if aix == 0x7ff_u64 << 53 {
            if x0 < 0.0 {
                return signed_pi::<R>(y0.is_sign_negative());
            }
            // atan2(+/-0,x) = +/-0 for x > 0
            // atan2(+/-y,+Inf) = +/-0 for finite y>0
            return 0.0f64.copysign(y0);
        }
        // now y = +/-Inf
        // atan2(+/-Inf,x) = +/-pi/2 for finite x
        return signed_half_pi::<R>(y0.is_sign_negative());
    }

    if aiy == 0 || aix == 0 {
        if aiy == 0 && aix == 0 {
            if ix == 0 {
                // atan2(+/-0, +0) = +/-0
                return y0;
            }
            // atan2(+/-0, -0) = +/-pi
            return signed_pi::<R>(iy != 0);
        }
        // only one of y and x is zero
        if aiy == 0 {
            // atan2(+/-0,x) = +/-0 for x>0
            if x0 > 0.0 {
                return y0 / x0;
            }
            // atan2(+/-0,x) = +/-pi for x<0
            return signed_pi::<R>(iy >> 63 != 0);
        }
        // now only x is zero
        // atan2(y,+/-0) = -pi/2 for y<0
        // atan2(y,+/-0) = +pi/2 for y>0
        return signed_half_pi::<R>(y0 <= 0.0);
    }
    0.0
}

/// The correctly rounded `atan2(y0, x0)` (`cr_atan2` of CORE-MATH).
///
/// Where the accurate path cannot settle the rounding, the C's exceptional
/// cases (`tint.h`'s `exceptions`: 76 pairs and the pairs with the same
/// significands and both exponents shifted alike, either sign) give y/x, which
/// for the 25 pairs of its own worst-case file is MPFR's correctly rounded
/// result (a unit test checks them, with `y` negated). Where the accurate path
/// gives up, this is the closest result it reached: the correctly rounded
/// result or a double next to it. [`try_atan2`] reports those inputs.
pub fn atan2(y0: f64, x0: f64) -> f64 {
    let (Ok(r) | Err(r)) = atan2_in::<Nearest>(y0, x0);
    r
}

/// The correctly rounded `atan2(y0, x0)`, or [`RoundingUnproven`] with the
/// closest result the accurate path reached where CORE-MATH cannot establish
/// the rounding (where its C prints a request to report the input and exits).
/// The known inputs that are an error are 32 scalings of the C's exceptional
/// cases with a subnormal `y`, which its match of encodings misses; on each
/// the closest result is the correctly rounded one.
pub fn try_atan2(y0: f64, x0: f64) -> Result<f64, RoundingUnproven> {
    atan2_in::<Nearest>(y0, x0).map_err(RoundingUnproven::new)
}

/// The two ends of the rounding test of the fast path, which agree when it
/// decides, and then are the result. To nearest they are the C's own,
/// `h + (l - eps)` and `h + (l + eps)`, so that the control flow of `atan2` is
/// the C's; in a directed mode the result of [`decide`] (the exact test of the
/// sums, or the tail of `h + l` against `eps`: the value is never a double) is
/// both, and where it does not decide they are two numbers that differ.
#[inline(always)]
fn bounds<R: Rounding>(h: f64, l: f64, eps: f64) -> (f64, f64) {
    if R::MODE == RoundingMode::Nearest {
        let lb = h + (l - eps);
        let ub = h + (l + eps);
        (lb, ub)
    } else {
        match decide::<R>(h, l, eps) {
            Some(r) => (r, r),
            None => (0.0, 1.0),
        }
    }
}

/// `cr_atan2` in the mode `R`: the result, or the closest result as the error
/// where the C gives up. Every public form inlines it into a function of its
/// own, so none pays for another.
#[inline(always)]
fn atan2_in<R: Rounding>(y0: f64, x0: f64) -> Result<f64, f64> {
    // BEGIN GENERATED ASGN from atan2/atan2.c asgn (tools/tables)
    const ASGN: [f64; 2] = [b(0x0000000000000000), b(0x8000000000000000)];
    // END GENERATED ASGN

    let iy = y0.to_bits();
    let ix = x0.to_bits();
    let aiy = iy & MASK;
    if aiy == 0 || aiy >= 0x7ff_u64 << 52 {
        return Ok(as_atan2_special::<R>(y0, x0));
    }
    let aix = ix & MASK;
    if aix == 0 || aix >= 0x7ff_u64 << 52 {
        return Ok(as_atan2_special::<R>(y0, x0));
    }
    let ax = x0.abs();
    let ay = y0.abs();
    let mut x = ax.max(ay);
    let mut y = ax.min(ay);
    let sy = iy >> 63;
    let sx = ix >> 63;
    let gt = u64::from(aix < aiy);
    let dxy = aix.wrapping_sub(aiy) ^ gt.wrapping_neg();
    if dxy >= 53_u64 << 52 {
        return atan2_accurate::<R>(y0, x0);
    }
    let sgn = ASGN[(gt ^ sx ^ sy) as usize];
    let kw = (sx << 2 | sy << 1 | gt) as usize;
    let jj = y / x + (2.0 + 1.0 / 128.0);
    let jt = ((jj.to_bits() >> (52 - 7)) & 127) as usize;
    let mut fh = F2[jt][1] * 1.0f64.copysign(sgn);
    let mut fl = F2[jt][0] * 1.0f64.copysign(sgn);
    fh += O[kw][0];
    fl += O[kw][1];
    if x < b(0x0670000000000000) {
        x *= b(0x7970000000000000);
        y *= b(0x7970000000000000);
    }
    if x > b(0x7fd0000000000000) && jt != 0 {
        x *= b(0x3fe0000000000000);
        y *= b(0x3fe0000000000000);
    }
    let t0 = T2[jt];
    let zn = fma(-t0, x, y);
    let zd = fma(t0, y, x);
    let mut z = zn / zd;
    // BEGIN GENERATED B from atan2/atan2.c b (tools/tables)
    const B: [f64; 3] = [
        b(0xbfd55555555554d2),
        b(0x3fc999999860e1ca),
        b(0xbfc248ad469844a1),
    ];
    // END GENERATED B
    let mut z2 = z * z;
    z *= 1.0f64.copysign(sgn);
    let dz = (z * z2) * (B[0] + z2 * (B[1] + z2 * B[2]));
    // this bound is obtained with 1.1e10 random argument pairs in the roundup mode;
    // the obtained maximal difference is increased by 2.5% for safety
    let mut eps = z.abs() * b(0x3cc0510000000000) + b(0x3a50000000000000);
    let rh;
    (rh, z) = fasttwosum(fh, z);
    let rl = (fl + dz) + z;
    let (mut lb, mut ub) = bounds::<R>(rh, rl, eps);
    if lb != ub {
        let mut dh = y * t0;
        let mut dl = fma(y, t0, -dh);
        let e;
        (dh, e) = fasttwosum(x, dh);
        // avoid spurious underflow in 1/dh: the C's two branches compute the
        // same 1/dh (the second only saves and restores the underflow flag)
        let rdh = 1.0 / dh;
        dl += e;
        let mut nh = x * t0;
        let mut nl = fma(x, t0, -nh);
        let dt = y - nh;
        let y1 = dt + nh;
        if y1 == y {
            (nh, nl) = fasttwosum(dt, -nl);
        } else {
            (nh, nl) = fasttwosum(dt, (y - y1) - nl);
        }
        let mut zh = nh * rdh;
        z2 = zh * zh;
        let mut zl = rdh * (fma(dh, -zh, nh) + (nl - (nh * rdh) * dl));
        // BEGIN GENERATED B2 from atan2/atan2.c b2 (tools/tables)
        const B2: [f64; 4] = [
            b(0xbfd5555555555555),
            b(0x3fc999999999755e),
            b(0xbfc24924883596f8),
            b(0x3fbc6f7d73531bc2),
        ];
        // END GENERATED B2
        zl += zh * z2 * ((B2[0] + z2 * B2[1]) + (z2 * z2) * (B2[2] + z2 * B2[3]));
        zh *= 1.0f64.copysign(sgn);
        zl *= 1.0f64.copysign(sgn);
        eps = b(0x3cd4000000000000) * (zh.abs() * z2 + b(0x3cc0000000000000));
        (fh, fl) = fastsum(fh, fl, zh, zl);
        (lb, ub) = bounds::<R>(fh, fl, eps);
        if lb != ub {
            return atan2_accurate::<R>(y0, x0);
        }
    }
    Ok(ub)
}
