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
// Source map: `fast_div` is lines 477-529 (here `fast_div`), `fast_two_sum`, `dd_sum1`, `a_mul`, `s_mul` and `d_mul` lines 531-575, `atan2pi_fast` lines 577-787 and `cr_atan2pi` lines 790-866 (here `atan2pi_in`, which also returns where the C gives up). The accurate path `atan2pi_accurate` (lines 211-387) is in refine.rs, its helpers (tint.h) in tint.rs, and the tables `P`, `Q` in refine_tables.rs and `Pfast`, `Xfast`, `err_fast` in tables*.rs. The modes: `decide_pi` of atanpi is the rounding test of the mode (the C's own in round-to-nearest) and `tint_tod` ends in the mode.

//! Correctly rounded atan2(y, x)/pi of two binary64 values: the fast path.

mod refine;
mod refine_tables;
pub(crate) mod status;
mod tables;
mod tables_pfast;
mod tables_pfast_1;
mod tables_pfast_2;
mod tables_pfast_3;
mod tint;

use crate::b;
use crate::fma::fma;
use crate::nan::quieted_of_two;
use crate::rounding::{Downward, Nearest, Rounding, RoundingMode, TowardZero, Upward, decide};
use refine::atan2pi_accurate;
pub use status::atan2pi_status;
use tables::{ERR_FAST, XFAST};
use tables_pfast::PFAST;

const MASK: u64 = 0x7fffffffffffffff; // 2^63-1 (mask the sign bit)

// ONE_OVER_PI_H+ONE_OVER_PI_L approximates 1/pi with rel. error < 2^-107.871
const ONE_OVER_PI_H: f64 = b(0x3fd45f306dc9c883);
const ONE_OVER_PI_L: f64 = b(0xbc76b01ec5417056);

/// Whether `u` (the sign bit removed) is a NaN.
fn is_nan(u: u64) -> bool {
    let e = u >> 52;
    e == 0x7ff && u != (e << 52)
}

/// Whether `u` (the sign bit removed) is an infinity.
fn is_inf(u: u64) -> bool {
    u == (0x7ffu64 << 52)
}

/// `fast_div`: `h + l` approximates `bh / ah` (Karp-Markstein's trick),
/// assuming 2^-1024 < |ah| <= 2^1022, 2^-969 <= |bh| and 2^-969 <= |bh/ah| <= 2^1023.
#[inline(always)]
fn fast_div(bh: f64, ah: f64) -> (f64, f64) {
    let y = 1.0 / ah;
    let h = bh * y;
    let eh = fma(ah, -h, bh);
    (h, y * eh)
}

/// `fast_two_sum`: `hi + lo = a + b`, assuming |a| >= |b|.
#[inline(always)]
fn fast_two_sum(a: f64, bb: f64) -> (f64, f64) {
    let hi = a + bb;
    let e = hi - a;
    (hi, bb - e)
}

/// `dd_sum1` (the same as `dd_sum` of atan2.c for al=0), assuming |ah| >= |bh|.
#[inline(always)]
fn dd_sum1(ah: f64, bh: f64, bl: f64) -> (f64, f64) {
    let (h, l) = fast_two_sum(ah, bh);
    (h, l + bl)
}

/// `a_mul`: `hi + lo = a * b` exactly.
#[inline(always)]
fn a_mul(a: f64, bb: f64) -> (f64, f64) {
    let hi = a * bb;
    (hi, fma(a, bb, -hi))
}

/// `s_mul`: `a * (bh + bl)`.
#[inline(always)]
fn s_mul(a: f64, bh: f64, bl: f64) -> (f64, f64) {
    let (hi, lo) = a_mul(a, bh);
    (hi, fma(a, bl, lo))
}

/// `d_mul`: `(ah + al) * (bh + bl) - al * bl`, ignoring `al * bl`.
#[inline(always)]
fn d_mul(ah: f64, al: f64, bh: f64, bl: f64) -> (f64, f64) {
    let (hi, s) = a_mul(ah, bh);
    let t = fma(al, bh, s);
    (hi, fma(ah, bl, t))
}

/// The fast path: `(h, l, err)` such that `|h + l - atan2pi(y,x)| < err*h`.
/// Assumes 2^-969 < |x|, |y| <= 2^1022 and 2^-969 <= |y/x| <= 2^969.
#[inline(always)]
fn atan2pi_fast(mut y: f64, mut x: f64) -> (f64, f64, f64) {
    let vy = y.to_bits();
    let vx = x.to_bits();
    let (ay, ax) = (vy << 1, vx << 1);
    let inv = ay > ax;
    let negx = vx >> 63 != 0;
    let negz = (vy ^ vx) >> 63 != 0;
    if inv {
        std::mem::swap(&mut y, &mut x);
    }
    // now |y| <= |x|
    if ax == ay {
        // avoid spurious inexact
        let h = if y == x {
            if x > 0.0 { 0.25 } else { -0.75 }
        } else if x > 0.0 {
            -0.25
        } else {
            0.75
        };
        return (h, 0.0, 0.0); // exact
    }
    let (mut zh, mut zl) = fast_div(y, x);
    // the rational approximation is only for z > 0, it is not antisymmetric
    let mut sz = 1.0;
    if zh < 0.0 {
        zh = -zh;
        zl = -zl;
        sz = -1.0;
    }
    // now approximate atan(zh+zl) for 0 <= zh+zl < 1
    let i = (64.0 * zh) as usize; // 0 <= i <= 64
    let p = &PFAST[i];
    zh -= XFAST[i];
    const P9: f64 = b(0x3fbc6e5d41706f0d); // degree-9 coefficient for i=0
    let z = zh + zl;
    let mut h = if i == 0 { fma(P9, z * z, p[9]) } else { p[9] };
    for j in (2..=6).rev() {
        h = fma(h, z, p[2 + j]); // degree j
    }
    // degree 1: h + l <- h * (zh + zl) + p[2] + p[3]
    let (h1, mut l) = s_mul(h, zh, zl);
    let (h2, t) = fast_two_sum(p[2], h1);
    l += t + p[3];
    // degree 0: h + l <- (h + l) * (zh + zl) + p[0] + p[1]
    let (h3, l3) = d_mul(h2, l, zh, zl);
    // for i=0 we have p[0]=0, but fast_two_sum works in that case
    let (mut h, t) = fast_two_sum(p[0], h3);
    let mut l = l3 + (t + p[1]);
    // divide by pi
    (h, l) = d_mul(h, l, ONE_OVER_PI_H, ONE_OVER_PI_L);
    // restore sign
    h *= sz;
    l *= sz;
    // now -1/4 < h+l < 1/4
    if inv {
        // if y/x > 0 thus atanpi(y/x) > 0 we apply 1/2 - atanpi(y/x), and the
        // result will be in (1/4, 1/2); else -1/2 - atanpi(y/x), in (-1/2,-1/4)
        (h, l) = dd_sum1(if !negz { 0.5 } else { -0.5 }, -h, -l);
    }
    // now -1/2 <= h+l <= 1/2
    if negx {
        // 1st quadrant -> 3rd quadrant (subtract 1), and the result will be in
        // (-1,-1/2); 4th quadrant -> 2nd quadrant (add 1), in (1/2,1)
        (h, l) = dd_sum1(if !negz { -1.0 } else { 1.0 }, h, l);
    }
    (h, l, ERR_FAST[i])
}

/// `cr_atan2pi` in the mode `R`: the result, or the closest result as the
/// error where the C gives up (prints a request to report the input and exits).
#[inline(always)]
pub(crate) fn atan2pi_in<R: Rounding>(y: f64, x: f64) -> Result<f64, f64> {
    let uy = y.to_bits();
    let ux = x.to_bits();
    let ay = uy & MASK;
    let ax = ux & MASK;
    let ey = (ay >> 52) as i32;
    let ex = (ax >> 52) as i32;

    if ey == 0x7ff || ex == 0x7ff {
        // NaN or Inf
        if is_nan(ay) || is_nan(ax) {
            return Ok(quieted_of_two(y, x)); // an sNaN first, else the first NaN, quieted
        }
        // Now neither y nor x is NaN, but at least one is +Inf or -Inf
        if is_inf(ay) && is_inf(ax) {
            // both y and x are +/-Inf
            if x < 0.0 {
                // atan2pi (+/-Inf,-Inf) = +/-3/4
                return Ok(if y > 0.0 { 0.75 } else { -0.75 });
            }
            // atan2pi (+/-Inf,+Inf) = +/-1/4
            return Ok(if y > 0.0 { 0.25 } else { -0.25 });
        }
        // now only one of y and x is +/-Inf
        if is_inf(ax) {
            if x < 0.0 {
                return Ok(if uy >> 63 != 0 { -1.0 } else { 1.0 });
            }
            // atan2pi(+/-0,x) = +/-0 for x > 0
            // atan2pi(+/-y,+Inf) = +/-0 for finite y>0
            return Ok(0.0f64.copysign(y));
        }
        // now y = +/-Inf
        // atan2pi(+/-Inf,x) = +/-1/2 for finite x
        return Ok(if y > 0.0 { 0.5 } else { -0.5 });
    }

    if ay == 0 || ax == 0 {
        if ay == 0 && ax == 0 {
            if ux == 0 {
                // atan2pi(+/-0, +0) = +/-0
                return Ok(y);
            }
            // atan2pi(+/-0, -0) = +/-1
            return Ok(if uy == 0 { 1.0 } else { -1.0 });
        }
        // only one of y and x is zero
        if ay == 0 {
            // atan2pi(+/-0,x) = +/-0 for x>0
            if x > 0.0 {
                return Ok(y);
            }
            // atan2pi(+/-0,x) = +/-1 for x<0
            return Ok(if uy == 0 { 1.0 } else { -1.0 });
        }
        // now only x is zero
        // atan2pi(y,+/-0) = -1/2 for y<0, +1/2 for y>0
        return Ok(if y > 0.0 { 0.5 } else { -0.5 });
    }

    // now both y and x are neither NaN, nor +/-Inf, nor +/-0

    // atan2pi_fast requires 2^-969 <= |x|, |y| <= 2^1022 and 2^-969 <= |y/x| < 2^969:
    // 2^-969 <= |x| <= 2^1022 translates into 54 <= ex <= 2044. |ey - ex| <= 341
    // avoids spurious underflow in the fast path.
    if (54..=2044).contains(&ex) && (54..=2044).contains(&ey) && (-341..=341).contains(&(ey - ex)) {
        let (h, l, err) = atan2pi_fast(y, x);
        if R::MODE == RoundingMode::Nearest {
            let left = h + fma(h, -err, l);
            let right = h + fma(h, err, l);
            if left == right {
                return Ok(left);
            }
        } else if err == 0.0 {
            return Ok(h); // exact
        } else if let Some(r) = decide::<R>(h, l, (h * err).abs()) {
            return Ok(r);
        }
    }
    atan2pi_accurate::<R>(y, x)
}

/// The correctly rounded `atan2pi(y, x)` = atan2(y, x)/pi (`cr_atan2pi` of
/// CORE-MATH), with round-to-nearest.
///
/// Where the accurate path of the C gives up (it prints a request to report
/// the input and exits, on an input of the form that CORE-MATH has not found
/// and that no test here reaches), this returns the closest result it
/// reached: the correctly rounded result or a double next to it.
/// [`atan2pi_status`] reports those inputs.
pub fn atan2pi(y: f64, x: f64) -> f64 {
    let (Ok(r) | Err(r)) = atan2pi_in::<Nearest>(y, x);
    r
}

/// The correctly rounded `atan2pi(y, x)` in the rounding mode `R`: the result
/// of CORE-MATH's `cr_atan2pi` run under `fesetround` of that mode, bit for
/// bit, with the mode chosen by the type `R` ([`Nearest`], [`Upward`],
/// [`Downward`] or [`TowardZero`]) and never by the hardware. Like
/// [`atan2pi`] it returns the closest result the accurate path reached where
/// the C gives up.
///
/// The special arguments (zeros, infinities, the points where |y| = |x|) give
/// exact results in every mode, which IEEE 754 lists.
pub fn atan2pi_with<R: Rounding>(y: f64, x: f64) -> f64 {
    // One function for each mode, each a copy of the body with the mode
    // folded in.
    match R::MODE {
        RoundingMode::Nearest => atan2pi(y, x),
        RoundingMode::Upward => atan2pi_upward(y, x),
        RoundingMode::Downward => atan2pi_downward(y, x),
        RoundingMode::TowardZero => atan2pi_toward_zero(y, x),
    }
}

#[inline(never)]
fn atan2pi_upward(y: f64, x: f64) -> f64 {
    let (Ok(r) | Err(r)) = atan2pi_in::<Upward>(y, x);
    r
}

#[inline(never)]
fn atan2pi_downward(y: f64, x: f64) -> f64 {
    let (Ok(r) | Err(r)) = atan2pi_in::<Downward>(y, x);
    r
}

#[inline(never)]
fn atan2pi_toward_zero(y: f64, x: f64) -> f64 {
    let (Ok(r) | Err(r)) = atan2pi_in::<TowardZero>(y, x);
    r
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The NaN rule for two arguments (src/nan.rs): a signaling NaN before a quiet one, else the
    /// first NaN, quieted, with its sign and payload; a NaN with a number is that NaN, quieted.
    #[test]
    fn the_nan_rule() {
        let (signaling, quiet, other) = (
            0xfff0_0000_0000_0007u64,
            0x7ff8_0000_0000_0042u64,
            0x7ff8_0000_0000_0099u64,
        );
        let cases = [
            (signaling, quiet, signaling | 1 << 51),
            (quiet, signaling, signaling | 1 << 51),
            (quiet, other, quiet),
            (other, quiet, other),
            (signaling, 1.0f64.to_bits(), signaling | 1 << 51),
            (1.0f64.to_bits(), quiet, quiet),
            (quiet, f64::INFINITY.to_bits(), quiet),
            (0.0f64.to_bits(), signaling, signaling | 1 << 51),
        ];
        for (y, x, want) in cases {
            let (y, x) = (f64::from_bits(y), f64::from_bits(x));
            assert_eq!(atan2pi_with::<Nearest>(y, x).to_bits(), want);
            assert_eq!(atan2pi_with::<Upward>(y, x).to_bits(), want);
            assert_eq!(atan2pi_with::<Downward>(y, x).to_bits(), want);
            assert_eq!(atan2pi_with::<TowardZero>(y, x).to_bits(), want);
        }
    }
}
