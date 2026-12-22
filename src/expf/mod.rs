// Correctly-rounded natural exponential function for binary32 value.
//
// Copyright (c) 2023-2025 Alexei Sibidanov.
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
// ExNative translated this file into Rust from src/binary32/exp/expf.c of CORE-MATH at the revision pinned in flake.nix.
// Source map: `expf_in` is `cr_expf` (without `errno` and the exception flags: they are computed in `status.rs`), with the mode of `fesetround` as the type `R`; the tiny branch (`1.0 + z*(1 + z*0.5)`) is `tiny`, the underflow branch (`fmax(y, 0x1p-151)`) is `underflow`, and the accurate path (the recomputation of `h` and `r` after `ub != lb`) is `accurate`. The tables are in tables.rs. Each multiply and add rounds separately in R.

//! Correctly rounded exponential function for binary32 values.

mod status;
mod tables;

pub use status::expf_status;

use crate::b;
use crate::nan::quieted32;
use crate::rounding::{
    Downward, Nearest, Rounding, RoundingMode, TowardZero, Upward, mul32, round_product, round_sum,
    to_f32,
};
use tables::{B, C, TB};

/// `expf(x)` correctly rounded to nearest (`cr_expf` of CORE-MATH): [`expf_with`]
/// with [`Nearest`](crate::Nearest).
pub fn expf(x: f32) -> f32 {
    expf_in::<Nearest>(x)
}

/// `expf(x)` correctly rounded in the rounding mode `R`: the result of
/// CORE-MATH's `cr_expf` run under `fesetround` of that mode, bit for bit,
/// with the mode chosen by the type `R` and never by the hardware.
///
/// The result is the float that mode rounds the exact exp(`x`) to: for
/// [`Upward`] the least float not below it, for [`Downward`] the greatest float
/// not above it, for [`TowardZero`] the one of those that is not farther from
/// zero. Results that overflow are an infinity or the largest finite float, and
/// results that underflow a zero or the least subnormal, as the mode says;
/// `expf(+0.0)` and `expf(-0.0)` are 1 and `expf(-inf)` is +0 in every mode.
/// A NaN argument gives that NaN with its quiet bit set.
pub fn expf_with<R: Rounding>(x: f32) -> f32 {
    // One function for each mode, each a copy of the body with the mode folded
    // in, so that `expf` keeps the code of the C's round-to-nearest function.
    match R::MODE {
        RoundingMode::Nearest => expf(x),
        RoundingMode::Upward => expf_upward(x),
        RoundingMode::Downward => expf_downward(x),
        RoundingMode::TowardZero => expf_toward_zero(x),
    }
}

#[inline(never)]
fn expf_upward(x: f32) -> f32 {
    expf_in::<Upward>(x)
}

#[inline(never)]
fn expf_downward(x: f32) -> f32 {
    expf_in::<Downward>(x)
}

#[inline(never)]
fn expf_toward_zero(x: f32) -> f32 {
    expf_in::<TowardZero>(x)
}

#[inline(always)]
fn reduce<R: Rounding>(z: f64) -> (f64, u64, f64) {
    const ILN2: f64 = b(0x3ff71547652b82fe);
    const BIG: f64 = b(0x42d8000000000000); // 0x1.8p46
    let a = round_product::<R>(ILN2, z);
    let u = round_sum::<R>(a, BIG).to_bits();
    let ia = round_sum::<R>(BIG, -f64::from_bits(u));
    (a, u, ia)
}

#[inline(always)]
fn expf_in<R: Rounding>(x: f32) -> f32 {
    let t = x.to_bits();
    let z = f64::from(x);
    let ux = t << 1;
    if !(0x6f93813e..=0x8562e42e).contains(&ux) {
        // |x| > 0x1.62e42ep+6 or x = nan or |x| < 0x1.93813ep-16
        if ux < 0x6f93813e {
            // |x| < 0x1.93813ep-16
            return tiny::<R>(z);
        }
        if ux >= 0xff << 24 {
            // x is inf or nan
            if ux > 0xff << 24 {
                return quieted32(x);
            }
            return if t >> 31 == 0 { f32::INFINITY } else { 0.0 };
        }
        if t > 0xc2ce8ec0 {
            // x < -0x1.9d1d8p+6
            return underflow::<R>(z);
        }
        if t >> 31 == 0 && t > 0x42b17217 {
            // x > 0x1.62e42ep+6: the C's 0x1p127f * 0x1p127f
            let big = f32::from_bits(0x7f00_0000);
            return mul32::<R>(big, big);
        }
    }
    let add = round_sum::<R>;
    let mul = round_product::<R>;
    let (a, u, ia) = reduce::<R>(z);
    let h = add(a, ia);
    let sv = f64::from_bits(TB[(u & 0x3f) as usize].wrapping_add((u >> 6) << 52));
    let h2 = mul(h, h);
    let lo = add(B[0], mul(h, B[1]));
    let hi = add(B[2], mul(h, B[3]));
    let r = mul(add(lo, mul(h2, hi)), sv);
    let ub = to_f32::<R>(r);
    let lb = to_f32::<R>(add(r, -mul(r, 1.45e-10)));
    if ub != lb {
        return accurate::<R>(z, ia, sv);
    }
    ub
}

#[inline(always)]
fn accurate<R: Rounding>(z: f64, ia: f64, s: f64) -> f32 {
    const ILN2H: f64 = b(0x3ff7154765000000);
    const ILN2L: f64 = b(0x3e05c17f0bbbe880);
    let add = round_sum::<R>;
    let mul = round_product::<R>;
    let h = add(add(mul(ILN2H, z), ia), mul(ILN2L, z));
    let h2 = mul(h, h);
    let w = mul(s, h);
    let lo = add(C[0], mul(h, C[1]));
    let mid = add(C[2], mul(h, C[3]));
    let hi = add(C[4], mul(h, C[5]));
    let p = add(lo, mul(h2, add(mid, mul(h2, hi))));
    to_f32::<R>(add(s, mul(w, p)))
}

/// The branch for |x| < 0x1.93813ep-16: the C's `1.0 + z*(1 + z*0.5)`, every
/// operation in the mode.
#[inline(always)]
fn tiny<R: Rounding>(z: f64) -> f32 {
    let inner = round_sum::<R>(1.0, round_product::<R>(z, 0.5));
    to_f32::<R>(round_sum::<R>(1.0, round_product::<R>(z, inner)))
}

/// The branch for x < -0x1.9d1d8p+6, whose result is a subnormal, the least
/// subnormal or zero: the C's `0x1p-149 + (z + 0x1.9d1d9fccf477p+6) *
/// 0x1.71547652b82edp-150`, then `fmax(y, 0x1p-151)`, every operation in the
/// mode, converted to float.
#[inline(always)]
fn underflow<R: Rounding>(z: f64) -> f32 {
    const OFFSET: f64 = b(0x4059d1d9fccf4770);
    let scaled = round_product::<R>(round_sum::<R>(z, OFFSET), b(0x36971547652b82ed));
    let y = round_sum::<R>(b(0x36a0000000000000), scaled).max(b(0x3680000000000000));
    to_f32::<R>(y)
}

#[cfg(test)]
mod tests {
    use super::{expf, expf_status, expf_with, reduce};
    use crate::rounding::{Downward, Nearest, TowardZero, Upward};
    use crate::status::Status;

    // The C's a + big at x = 1 under fesetround. Both reductions can
    // lead to the same rounded float, but they select different table rows.
    #[test]
    fn reduction_uses_the_requested_mode() {
        assert_eq!(reduce::<Nearest>(1.0).1, 0x42d8_0000_0000_005c);
        assert_eq!(reduce::<Upward>(1.0).1, 0x42d8_0000_0000_005d);
        assert_eq!(reduce::<Downward>(1.0).1, 0x42d8_0000_0000_005c);
        assert_eq!(reduce::<TowardZero>(1.0).1, 0x42d8_0000_0000_005c);
    }

    /// The result bits in the order nearest, upward, downward, toward zero.
    fn in_each_mode(x: u32) -> [u32; 4] {
        let x = f32::from_bits(x);
        [
            expf_with::<Nearest>(x).to_bits(),
            expf_with::<Upward>(x).to_bits(),
            expf_with::<Downward>(x).to_bits(),
            expf_with::<TowardZero>(x).to_bits(),
        ]
    }

    /// The results of MPFR (tests/mpfr/univariate32.c) in each mode: a result next to a float's
    /// boundary, the overflow and the underflow of every mode, and the tiny arguments.
    #[test]
    fn the_results_in_each_mode_are_the_correctly_rounded_ones() {
        let cases: [(u32, [u32; 4]); 6] = [
            (
                0x3f80_0000,
                [0x402d_f854, 0x402d_f855, 0x402d_f854, 0x402d_f854],
            ),
            (
                0x42c8_0000,
                [0x7f80_0000, 0x7f80_0000, 0x7f7f_ffff, 0x7f7f_ffff],
            ),
            (0xc2e0_0000, [0, 1, 0, 0]),
            (0, [0x3f80_0000; 4]),
            (1, [0x3f80_0000, 0x3f80_0001, 0x3f80_0000, 0x3f80_0000]),
            (
                0x3300_0000,
                [0x3f80_0000, 0x3f80_0001, 0x3f80_0000, 0x3f80_0000],
            ),
        ];
        for (x, want) in cases {
            assert_eq!(in_each_mode(x), want, "expf({x:#010x})");
        }
        assert_eq!(expf(1.0).to_bits(), 0x402d_f854);
    }

    #[test]
    fn the_infinities_the_zeros_and_the_nans_are_exact_in_every_mode() {
        for (x, want) in [
            (0x7f80_0000u32, 0x7f80_0000u32),
            (0xff80_0000, 0),
            (0x8000_0000, 0x3f80_0000),
            // A NaN argument comes back with its quiet bit set, sign and payload kept.
            (0x7f80_0001, 0x7fc0_0001),
            (0xffc0_1234, 0xffc0_1234),
        ] {
            assert_eq!(in_each_mode(x), [want; 4], "expf({x:#010x})");
        }
    }

    #[test]
    fn the_flags_are_the_ones_ieee_754_requires() {
        let flags = |x: u32| {
            [
                expf_status::<Nearest>(f32::from_bits(x)).1,
                expf_status::<Upward>(f32::from_bits(x)).1,
                expf_status::<Downward>(f32::from_bits(x)).1,
                expf_status::<TowardZero>(f32::from_bits(x)).1,
            ]
        };
        let inexact = Status::INEXACT;
        assert_eq!(flags(0x3f80_0000), [inexact; 4]);
        assert_eq!(flags(0x42c8_0000), [Status::OVERFLOW | inexact; 4]);
        assert_eq!(flags(0xc2e0_0000), [Status::UNDERFLOW | inexact; 4]);
        assert_eq!(flags(0), [Status::NONE; 4]);
        assert_eq!(flags(0x7f80_0001), [Status::INVALID; 4]);
        assert_eq!(flags(0x7fc0_0000), [Status::NONE; 4]);
    }
}
