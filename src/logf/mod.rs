// Correctly-rounded logarithm function for binary32 value.
//
// Copyright (c) 2023-2026 Alexei Sibidanov and Paul Zimmermann.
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
// ExNative translated this file into Rust from src/binary32/log/logf.c of CORE-MATH at the revision pinned in flake.nix.
// Source map: `logf_in` is `cr_logf` (without `errno` and the exception flags: they are computed in `status.rs`), with the mode of `fesetround` as the type `R`; `special` is `as_special`. The tables are in tables.rs. Each multiply and add rounds separately in R.

//! Correctly rounded natural logarithm of binary32 values.

mod status;
mod tables;

pub use status::logf_status;

use crate::b;
use crate::nan::{DEFAULT_NAN32, quieted32};
use crate::rounding::{
    Downward, Nearest, Rounding, RoundingMode, TowardZero, Upward, add32, round_product, round_sum,
    to_f32,
};
use tables::{B, C, TL, TR};

/// `logf(x)` correctly rounded to nearest (`cr_logf` of CORE-MATH):
/// [`logf_with`] with [`Nearest`](crate::Nearest).
pub fn logf(x: f32) -> f32 {
    logf_in::<Nearest>(x)
}

/// `logf(x)` correctly rounded in the rounding mode `R`: the result of
/// CORE-MATH's `cr_logf` run under `fesetround` of that mode, bit for bit, with
/// the mode chosen by the type `R` and never by the hardware.
///
/// The result is the float that mode rounds the exact logarithm of `x` to: for
/// [`Upward`] the least float not below it, for [`Downward`] the greatest float
/// not above it, for [`TowardZero`] the one of those that is not farther from
/// zero. `logf(1)` is +0 in every mode, `logf(+-0)` is -infinity, `logf(+inf)`
/// is +infinity, and a negative argument (-infinity included) gives the default
/// NaN. A NaN argument gives that NaN with its quiet bit set.
pub fn logf_with<R: Rounding>(x: f32) -> f32 {
    match R::MODE {
        RoundingMode::Nearest => logf(x),
        RoundingMode::Upward => logf_upward(x),
        RoundingMode::Downward => logf_downward(x),
        RoundingMode::TowardZero => logf_toward_zero(x),
    }
}

#[inline(never)]
fn logf_upward(x: f32) -> f32 {
    logf_in::<Upward>(x)
}

#[inline(never)]
fn logf_downward(x: f32) -> f32 {
    logf_in::<Downward>(x)
}

#[inline(never)]
fn logf_toward_zero(x: f32) -> f32 {
    logf_in::<TowardZero>(x)
}

/// `as_special` of CORE-MATH: the results for a zero, an infinity, a NaN and
/// a negative argument.
#[cold]
#[inline(never)]
fn special(x: f32) -> f32 {
    let ux = x.to_bits();
    let ax = ux << 1;
    if ax == 0 {
        // +-0: the C's -1.0f/0.0f
        return f32::NEG_INFINITY;
    }
    if ux == 0x7f80_0000 {
        return x; // +inf
    }
    if ax > 0xff00_0000 {
        return quieted32(x); // nan
    }
    // A negative argument, -inf included: the C's 0.0f/0.0f
    DEFAULT_NAN32
}

/// The body of `cr_logf` with the rounding mode `R`.
#[inline(always)]
fn logf_in<R: Rounding>(x: f32) -> f32 {
    const LN2_PLAIN: f64 = b(0x3fe62e42fefa3a00); // 0x1.62e42fefa3ap-1
    const BOUND: f64 = b(0x3def060000000000); // 0x1.f06p-33
    const E_CORRECTION: f64 = b(0x3ce0ca86c3898d00); // 0x1.0ca86c3898dp-49
    let mut ux = x.to_bits();
    if !((1 << 23)..0x7f80_0000).contains(&ux) {
        if ux == 0 || ux >= 0x7f80_0000 {
            return special(x); // <= 0, nan, inf
        }
        // subnormal
        let n = ux.leading_zeros() - 8;
        ux <<= n;
        ux = ux.wrapping_sub(n << 23);
    }
    if ux == 127 << 23 {
        return 0.0;
    }
    let m = ux & ((1 << 23) - 1);
    let j = ((m + (1 << (23 - 7))) >> (23 - 6)) as usize;
    let e = f64::from(((ux as i32) >> 23) - 127);
    let tz = f64::from_bits((u64::from(m) | (1023u64 << 23)) << (52 - 23));
    let add = round_sum::<R>;
    let mul = round_product::<R>;
    let z = add(mul(tz, TR[j]), -1.0);
    let z2 = mul(z, z);
    let lo = add(exponent_term::<R>(e, j), mul(z, B[0]));
    let hi = add(B[1], mul(z, B[2]));
    let mut r = add(lo, mul(z2, hi));
    let mut ub = to_f32::<R>(r);
    let lb = to_f32::<R>(add(r, BOUND));
    if ub != lb {
        let lo = add(C[0], mul(z, C[1]));
        let mid = add(C[2], mul(z, C[3]));
        let hi = add(add(C[4], mul(z, C[5])), mul(z2, C[6]));
        let mut f = mul(z2, add(lo, mul(z2, add(mid, mul(z2, hi)))));
        if add32::<R>(x, -1.0).abs() < f32::from_bits(0x3a80_0000) {
            return to_f32::<R>(add(z, f));
        }
        f = add(f, -mul(E_CORRECTION, e));
        f = add(f, z);
        f = add(f, add(TL[j], -TL[0]));
        let el = mul(e, LN2_PLAIN);
        r = add(el, f);
        ub = to_f32::<R>(r);
        if r.to_bits() & ((1 << 28) - 1) == 0 {
            let dr = add(add(el, -r), f);
            r = add(r, mul(dr, 64.0));
            ub = to_f32::<R>(r);
        }
    }
    ub
}

#[inline(always)]
fn exponent_term<R: Rounding>(e: f64, j: usize) -> f64 {
    const LN2: f64 = b(0x3fe62e42fefa39ef);
    round_sum::<R>(round_product::<R>(e, LN2), TL[j])
}

#[cfg(test)]
mod tests {
    use super::{exponent_term, logf, logf_status, logf_with};
    use crate::rounding::{Downward, Nearest, TowardZero, Upward};
    use crate::status::Status;

    // The C's e * ln2 + tl[j] at x = 8 under fesetround. Rounding
    // only the final conversion to float would hide both operations.
    #[test]
    fn exponent_term_uses_the_requested_mode() {
        let lower = 0x4000_a2b2_3f3b_ab24;
        assert_eq!(exponent_term::<Nearest>(3.0, 0).to_bits(), lower);
        assert_eq!(exponent_term::<Upward>(3.0, 0).to_bits(), lower + 2);
        assert_eq!(exponent_term::<Downward>(3.0, 0).to_bits(), lower);
        assert_eq!(exponent_term::<TowardZero>(3.0, 0).to_bits(), lower);
    }

    /// The result bits in the order nearest, upward, downward, toward zero.
    fn in_each_mode(x: u32) -> [u32; 4] {
        let x = f32::from_bits(x);
        [
            logf_with::<Nearest>(x).to_bits(),
            logf_with::<Upward>(x).to_bits(),
            logf_with::<Downward>(x).to_bits(),
            logf_with::<TowardZero>(x).to_bits(),
        ]
    }

    /// The results of MPFR (tests/mpfr/univariate32.c) in each mode.
    #[test]
    fn the_results_in_each_mode_are_the_correctly_rounded_ones() {
        let cases: [(u32, [u32; 4]); 6] = [
            (
                0x4000_0000,
                [0x3f31_7218, 0x3f31_7218, 0x3f31_7217, 0x3f31_7217],
            ),
            (0x3f80_0000, [0; 4]),
            (1, [0xc2ce_8ed0, 0xc2ce_8ecf, 0xc2ce_8ed0, 0xc2ce_8ecf]),
            (
                0x7f7f_ffff,
                [0x42b1_7218, 0x42b1_7218, 0x42b1_7217, 0x42b1_7217],
            ),
            (
                0x3f80_0001,
                [0x33ff_ffff, 0x3400_0000, 0x33ff_ffff, 0x33ff_ffff],
            ),
            (
                0x3f7f_ffff,
                [0xb380_0000, 0xb380_0000, 0xb380_0001, 0xb380_0000],
            ),
        ];
        for (x, want) in cases {
            assert_eq!(in_each_mode(x), want, "logf({x:#010x})");
        }
        assert_eq!(logf(2.0).to_bits(), 0x3f31_7218);
    }

    #[test]
    fn the_special_arguments_have_the_nan_rule_and_the_infinities_in_every_mode() {
        for (x, want) in [
            (0u32, 0xff80_0000u32),
            (0x8000_0000, 0xff80_0000),
            (0x7f80_0000, 0x7f80_0000),
            // A negative argument, -inf included, is invalid: the default NaN.
            (0xbf80_0000, 0x7fc0_0000),
            (0xff80_0000, 0x7fc0_0000),
            // A NaN argument comes back with its quiet bit set, sign and payload kept.
            (0x7f80_0001, 0x7fc0_0001),
            (0xffc0_1234, 0xffc0_1234),
        ] {
            assert_eq!(in_each_mode(x), [want; 4], "logf({x:#010x})");
        }
    }

    #[test]
    fn the_flags_are_the_ones_ieee_754_requires() {
        let flags = |x: u32| {
            [
                logf_status::<Nearest>(f32::from_bits(x)).1,
                logf_status::<Upward>(f32::from_bits(x)).1,
                logf_status::<Downward>(f32::from_bits(x)).1,
                logf_status::<TowardZero>(f32::from_bits(x)).1,
            ]
        };
        assert_eq!(flags(0), [Status::DIVIDE_BY_ZERO; 4]);
        assert_eq!(flags(0xbf80_0000), [Status::INVALID; 4]);
        assert_eq!(flags(0x3f80_0000), [Status::NONE; 4]);
        assert_eq!(flags(0x4000_0000), [Status::INEXACT; 4]);
        assert_eq!(flags(0x7f80_0000), [Status::NONE; 4]);
    }
}
