// Correctly-rounded acospi of binary64 value.
//
// Copyright (c) 2021-2023 Paul Zimmermann and Tom Hubrecht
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
// ExNative translated this file into Rust from src/binary64/acospi/acospi.c of CORE-MATH at the revision pinned in flake.nix.
// Source map: `acospi_in` is `cr_acospi` (lines 935-1100, without `errno`); the helpers `a_mul`, `d_mul`, `sqrt_dbl_dbl`, `fast_two_sum` and `mul2_1` (lines 50-154) and `accurate_path` (lines 817-933) are in accurate.rs; the tables `T`, `Err`, `T2`, `exceptions` and `exceptions_rnd` are in the files tables_*.rs. The modes: `decide_pi` of atanpi is the rounding test of the mode (the C's own in round-to-nearest) and the accurate path does its arithmetic in the mode where round-to-nearest does not settle the result.

//! Correctly rounded acos(x)/pi of a binary64 value.

mod accurate;
pub(crate) mod status;
mod tables_err;
mod tables_exceptions;
mod tables_exceptions_1;
mod tables_exceptions_2;
mod tables_exceptions_rnd;
mod tables_t;
mod tables_t2;
mod tables_t2_1;
mod tables_t2_2;
mod tables_t2_3;
mod tables_t2_4;
mod tables_t2_5;
mod tables_t2_6;
mod tables_t2_7;
mod tables_t_1;
mod tables_t_2;
mod tables_t_3;
mod tables_t_4;
mod tables_t_5;
mod tables_t_6;
mod tables_t_7;

use crate::b;
use crate::fma::fma;
use crate::nan::{DEFAULT_NAN, quieted};
use crate::rounding::{
    Downward, Nearest, Rounding, RoundingMode, TowardZero, Upward, decide, round_fma,
};
use accurate::{a_mul, accurate_path, d_mul, fast_two_sum, sqrt_dbl_dbl};
pub use status::acospi_status;
use tables_err::ERR;
use tables_t::T;

/// ONE_OVER_PIH + ONE_OVER_PIL is a double-double approximation of 1/pi, with
/// |ONE_OVER_PIH + ONE_OVER_PIL - 1/pi| < 2^-109.523.
pub(crate) const ONE_OVER_PIH: f64 = b(0x3fd45f306dc9c883);
pub(crate) const ONE_OVER_PIL: f64 = b(0xbc76b01ec5417056);
/// pi_hi + pi_lo approximates pi with error < 2^-108.04.
pub(crate) const PI_HI: f64 = b(0x400921fb54442d18);
pub(crate) const PI_LO: f64 = b(0x3ca1a62633145c07);

/// The rounding test of a directed mode at the end of both fast paths: the
/// result of the mode for a value within `err` of `du + dv`, when certain.
#[inline(always)]
fn directed_test<R: Rounding>(du: f64, dv: f64, err: f64) -> Option<f64> {
    decide::<R>(du, dv, err)
}

/// `acospi(x)` in the rounding mode `R`.
#[inline(always)]
pub(crate) fn acospi_in<R: Rounding>(x: f64) -> f64 {
    let bits = x.to_bits();
    let abs_bits = bits & (!0u64 >> 1);
    let absx = f64::from_bits(abs_bits);
    // The C's k: the high word of |x|.
    let k = (abs_bits >> 32) as u32;
    if k < 0x3fe80000 {
        // |x| < 0.75
        if k < 0x3c9921fb {
            // avoid spurious underflow: for |x| <= 0x1.921fb54442d18p-54,
            // acospi(x) rounds to 0.5 to nearest; acospi(x) ~ 1/2 - x/pi
            // The C's fma(-2^-55, x, 0.5), a product far below the gap of 0.5, in the mode.
            return round_fma::<R>(-b(0x3c80000000000000), x, 0.5);
        }
        // approximate acos(x) by p(x-xmid), where [0,0.75) is split into 192 sub-intervals
        let v = 1.0 + absx; // 1 <= v < 2
        // The upper 8 bits of the fraction (ignoring the implicit leading bit).
        let mut i = ((v.to_bits() >> 44) & 255) as usize;
        if i == 192 {
            i = 191;
        }
        let p = &T[i];
        let y = absx - p[7]; // p[7] = xmid
        let yy = y * y;
        // evaluate in parallel p[1] + p[2] * y and p[3] + p[4] * y, and
        // p[5] + p[6] * y using Estrin's scheme
        let p56 = fma(p[6], y, p[5]);
        let p34 = fma(p[4], y, p[3]);
        let mut zh = fma(p56, yy, p34);
        zh = fma(zh, y, p[2]);
        let (zh, mut zl) = fast_two_sum::<Nearest>(p[1], y * zh);
        let (mut du, mut dv) = fast_two_sum::<Nearest>(p[0], zh * y);
        dv = fma(zl, y, dv);
        // Special case for i=0, since we are obliged to use xmid=0 (so that
        // x-xmid is exact) thus we can't use Gal's trick.
        if i == 0 {
            dv += b(0x3c91a62792c17e8c); // 0x4.6989e4b05fa3p-56
        }
        // acos(x) ~ du + dv for x > 0, pi - (u + v) for x < 0
        if x < 0.0 {
            // acos(-x) = pi-acos(x)
            (du, zl) = fast_two_sum::<Nearest>(PI_HI, -du);
            dv = PI_LO + zl - dv;
        }
        (du, dv) = d_mul::<Nearest>(du, dv, ONE_OVER_PIH, ONE_OVER_PIL);
        let err = ERR[i];
        if R::MODE == RoundingMode::Nearest {
            let left = du + (dv - err);
            let right = du + (dv + err);
            if left == right {
                return left;
            }
        } else if let Some(r) = directed_test::<R>(du, dv, err) {
            return r;
        }
        return accurate_path::<R>(x); // hard to round case
    }
    // 0.75 <= |x| < 1
    if k < 0x3ff00000 {
        // approximate acos(x) by sqrt(1-x)*p(x-xmid) where p is a polynomial,
        // and [0.75,1) is split into 64 sub-intervals
        let v = 1.0 + absx; // 1 <= v <= 2
        // Warning: v might be 2 for rounding up or nearest.
        let i = if v == 2.0 {
            255
        } else {
            ((v.to_bits() >> 32) as usize & 0xff000) >> 12
        };
        let p = &T[i];
        let y = absx - p[6]; // exact (p[6] = xmid)
        let h1 = 1.0 - absx; // exact since |x| >= 0.5
        let (h1, l1) = sqrt_dbl_dbl::<Nearest>(h1);
        // use Estrin's scheme to evaluate p2 + p3*y + p4*y^2 + p5*y^3
        let yy = y * y;
        let p45 = fma(p[5], y, p[4]);
        let p23 = fma(p[3], y, p[2]);
        let mut zh = fma(p45, yy, p23);
        zh = fma(zh, y, p[1]);
        let (zh, zl) = fast_two_sum::<Nearest>(p[0], zh * y);
        let l1zh = l1 * zh; // compute earlier
        let h1zl = h1 * zl;
        // acos(x) ~ (h1 + l1) * (zh + zl)
        let (mut du, mut dv) = a_mul::<Nearest>(h1, zh);
        dv += l1zh + h1zl;
        if x < 0.0 {
            // acos(x) = pi - (u+v)
            let zl;
            (du, zl) = fast_two_sum::<Nearest>(PI_HI, -du);
            // acos(x) = u + zl + pi_lo - v
            dv = zl + PI_LO - dv;
        }
        (du, dv) = d_mul::<Nearest>(du, dv, ONE_OVER_PIH, ONE_OVER_PIL);
        let err = ERR[i];
        if R::MODE == RoundingMode::Nearest {
            let left = du + (dv - err);
            let right = du + (dv + err);
            if left == right {
                return left;
            }
        } else if let Some(r) = directed_test::<R>(du, dv, err) {
            return r;
        }
        return accurate_path::<R>(x); // hard to round case
    }
    // |x| >= 1
    if k == 0x3ff00000 && abs_bits as u32 == 0 {
        return if x > 0.0 { 0.0 } else { 1.0 };
    }
    if k > 0x7ff00000 || (k == 0x7ff00000 && abs_bits as u32 != 0) {
        return quieted(x); // case x=nan
    }
    // case x=Inf or x > 1: the C divides an infinity by an infinity (invalid)
    DEFAULT_NAN // invalid operation
}

/// The correctly rounded `acospi(x)` = acos(x)/pi (`cr_acospi` of CORE-MATH),
/// with round-to-nearest.
pub fn acospi(x: f64) -> f64 {
    acospi_in::<Nearest>(x)
}

/// The correctly rounded `acospi(x)` in the rounding mode `R`: the result of
/// CORE-MATH's `cr_acospi` run under `fesetround` of that mode, bit for bit,
/// with the mode chosen by the type `R` ([`Nearest`], [`Upward`], [`Downward`]
/// or [`TowardZero`]) and never by the hardware.
///
/// `acospi(1)` is `+0`, `acospi(-1)` is `1` and `acospi(+-0)` is `1/2`, exact
/// in every mode; an argument beyond 1 in magnitude, and an infinity, give a
/// NaN (invalid).
pub fn acospi_with<R: Rounding>(x: f64) -> f64 {
    // One function for each mode, each a copy of the body with the mode
    // folded in.
    match R::MODE {
        RoundingMode::Nearest => acospi(x),
        RoundingMode::Upward => acospi_upward(x),
        RoundingMode::Downward => acospi_downward(x),
        RoundingMode::TowardZero => acospi_toward_zero(x),
    }
}

#[inline(never)]
fn acospi_upward(x: f64) -> f64 {
    acospi_in::<Upward>(x)
}

#[inline(never)]
fn acospi_downward(x: f64) -> f64 {
    acospi_in::<Downward>(x)
}

#[inline(never)]
fn acospi_toward_zero(x: f64) -> f64 {
    acospi_in::<TowardZero>(x)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The NaN rule (src/nan.rs): a NaN argument returns itself, quieted; an argument beyond 1 in
    /// magnitude, an infinity included, is invalid and returns the default NaN.
    #[test]
    fn the_nan_rule() {
        for bits in [
            0x7ff0_0000_0000_0001u64,
            0xfff0_0000_0000_0001,
            0x7ff4_0000_0000_0000,
            0xfff7_ffff_ffff_ffff,
            0xfff8_0000_0000_1234,
        ] {
            let nan = f64::from_bits(bits);
            for result in [
                acospi_with::<Nearest>(nan),
                acospi_with::<Upward>(nan),
                acospi_with::<Downward>(nan),
                acospi_with::<TowardZero>(nan),
            ] {
                assert_eq!(result.to_bits(), bits | 1 << 51);
            }
        }
        for x in [
            1.5,
            -1.5,
            f64::INFINITY,
            f64::NEG_INFINITY,
            1.0 + f64::EPSILON,
        ] {
            assert_eq!(acospi_with::<Upward>(x).to_bits(), DEFAULT_NAN.to_bits());
            assert_eq!(acospi_with::<Nearest>(x).to_bits(), DEFAULT_NAN.to_bits());
        }
    }
}
