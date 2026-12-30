// Correctly-rounded Euclidean distance function (hypot) for binary32 values.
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
// ExNative translated this file into Rust from src/binary32/hypot/hypotf.c of CORE-MATH at the revision pinned in flake.nix.
// Source map: `hypotf_in` is `cr_hypotf` (without `errno` and the exception flags: they are computed in `status.rs`), with the mode of `fesetround` as the type `R`; `infinity_or_nan` is its first branch (an argument that is an infinity or a NaN). Rounding modes (`hypotf_with`): the C computes in double and in float under `fesetround`, so every operation of it that the mode can change is emulated in the mode (`src/rounding/ops.rs`: the sum `x2 + y2`, the square root, the quotient, the fused multiply-add, the sums of the correction; `fma32` for the C's `fmaf`; `to_f32` for each conversion of a double to a float, which includes the C's `return t.f`); the products `xd*xd`, `yd*yd`, `cd*cd` and `xd*0x1.fffffep-13` are products of two floats, exact in a double (at most 48 significant bits, far inside the exponent range), so they are the plain products in every mode.

//! Correctly rounded Euclidean distance `sqrt(x^2 + y^2)` of two binary32
//! values.

mod status;

pub use status::hypotf_status;

use crate::nan::quieted_of_two32;
use crate::rounding::ops::{add, div, fma, mul, sqrt, sub};
use crate::rounding::{
    Downward, Nearest, Rounding, RoundingMode, TowardZero, Upward, fma32, round_sum, to_f32,
};

/// `hypotf(x, y)` correctly rounded to nearest (`cr_hypotf` of CORE-MATH):
/// [`hypotf_with`] with [`Nearest`](crate::Nearest).
pub fn hypotf(x: f32, y: f32) -> f32 {
    hypotf_in::<Nearest>(x, y)
}

/// `hypotf(x, y)` correctly rounded in the rounding mode `R`: the result of
/// CORE-MATH's `cr_hypotf` run under `fesetround` of that mode, bit for bit,
/// with the mode chosen by the type `R` and never by the hardware.
///
/// The result is the float that mode rounds the exact `sqrt(x^2 + y^2)` to: for
/// [`Upward`] the least float not below it, for [`Downward`] and
/// [`TowardZero`] the greatest float not above it. An infinity gives `+inf`
/// even with a quiet NaN as the other argument; a NaN gives a NaN otherwise (a
/// signaling NaN before a quiet one, else the first, quieted); a result beyond
/// the largest float is `+inf`, or the largest float where the mode does not
/// go to infinity.
pub fn hypotf_with<R: Rounding>(x: f32, y: f32) -> f32 {
    // One function for each mode, each a copy of the body with the mode folded
    // in, so that `hypotf` keeps the code of the C's round-to-nearest function.
    match R::MODE {
        RoundingMode::Nearest => hypotf(x, y),
        RoundingMode::Upward => hypotf_upward(x, y),
        RoundingMode::Downward => hypotf_downward(x, y),
        RoundingMode::TowardZero => hypotf_toward_zero(x, y),
    }
}

#[inline(never)]
fn hypotf_upward(x: f32, y: f32) -> f32 {
    hypotf_in::<Upward>(x, y)
}

#[inline(never)]
fn hypotf_downward(x: f32, y: f32) -> f32 {
    hypotf_in::<Downward>(x, y)
}

#[inline(never)]
fn hypotf_toward_zero(x: f32, y: f32) -> f32 {
    hypotf_in::<TowardZero>(x, y)
}

/// The bits of the exponent field of a float.
const EXPONENT: u32 = 0xff << 23;

/// The branch of the C for an argument that is an infinity or a NaN: a NaN
/// argument gives the NaN of the rule (a signaling NaN before a quiet one,
/// else the first, quieted: src/nan.rs, where the C's `x + y` and `ax + ay`
/// have the chip's bits); an infinity gives `+inf`, beside a quiet NaN too.
#[inline(never)]
#[cold]
fn infinity_or_nan(x: f32, y: f32) -> f32 {
    let (ax, ay) = (x.abs(), y.abs());
    let (tx, ty) = (ax.to_bits(), ay.to_bits());
    let signaling = |bits: u32| bits > EXPONENT && bits & (1 << 22) == 0;
    if signaling(tx) || signaling(ty) {
        return quieted_of_two32(x, y);
    }
    if tx == EXPONENT {
        return ax;
    }
    if ty == EXPONENT {
        return ay;
    }
    quieted_of_two32(x, y)
}

/// The body of `cr_hypotf` with the rounding mode `R`.
#[inline(always)]
fn hypotf_in<R: Rounding>(x: f32, y: f32) -> f32 {
    let (ax, ay) = (x.abs(), y.abs());
    let (tx, ty) = (ax.to_bits(), ay.to_bits());
    if tx >= EXPONENT || ty >= EXPONENT {
        return infinity_or_nan(x, y);
    }
    let at = ax.max(ay);
    let ay = ax.min(ay);
    let (xd, yd) = (f64::from(at), f64::from(ay));
    // The products of two floats are exact in a double: at most 48 significant
    // bits, and |x|^2 is at least 2^-298 and below 2^256.
    let x2 = xd * xd;
    let y2 = yd * yd;
    let r2 = add::<R>(x2, y2);
    // `yd < xd*0x1.fffffep-13`: the product of two floats, exact.
    if yd < xd * f64::from_bits(0x3f2f_ffff_e000_0000) {
        // Since xd <= 0x1.fffffep127, we have sqrt(xd^2 + yd^2) < 2^128 here,
        // and for rounding toward zero or downwards overflow cannot happen.
        return fma32::<R>(f32::from_bits(0x3900_0000), ay, at);
    }
    let r = sqrt::<R>(r2);
    let c = to_f32::<R>(r);
    if r.to_bits() > 0x47ef_ffff_e000_0000 {
        // r > 0x1.fffffep+127
        return c;
    }
    if (r.to_bits().wrapping_add(1) & 0xfff_ffff) > 2 {
        return c;
    }
    let cd = f64::from(c);
    // `cd*cd`: the square of a float, exact in a double.
    if round_sum::<R>(round_sum::<R>(cd * cd, -x2), -y2) == 0.0 {
        return c;
    }
    let ir2 = div::<R>(0.5, r2);
    let dr2 = add::<R>(sub::<R>(x2, r2), y2);
    let rs = mul::<R>(r, ir2);
    let dz = sub::<R>(dr2, fma::<R>(r, r, -r2));
    let dr = mul::<R>(rs, dz);
    let rh = add::<R>(r, dr);
    let rl = add::<R>(dr, sub::<R>(r, rh));
    let mut t = rh.to_bits();
    if t & 0xfff_ffff == 0 {
        if rl > 0.0 {
            t = t.wrapping_add(1);
        }
        if rl < 0.0 {
            t = t.wrapping_sub(1);
        }
    }
    to_f32::<R>(f64::from_bits(t))
}

#[cfg(test)]
mod tests {
    use super::{hypotf, hypotf_with};
    use crate::hypotf_status;
    use crate::rounding::{Downward, Nearest, TowardZero, Upward};
    use crate::status::Status;

    /// The result bits in the order nearest, upward, downward, toward zero.
    fn in_each_mode(x: u32, y: u32) -> [u32; 4] {
        let (x, y) = (f32::from_bits(x), f32::from_bits(y));
        [
            hypotf_with::<Nearest>(x, y).to_bits(),
            hypotf_with::<Upward>(x, y).to_bits(),
            hypotf_with::<Downward>(x, y).to_bits(),
            hypotf_with::<TowardZero>(x, y).to_bits(),
        ]
    }

    /// The results of MPFR (tests/mpfr/bivariate32.c) in each mode: the exact and the ordinary
    /// pairs, the three branches of the C (the shortcut for a far smaller argument, the
    /// rounding test that passes, the correction of the cases that are too close to a float),
    /// the overflow and the subnormal results.
    #[test]
    fn the_results_in_each_mode_are_the_correctly_rounded_ones() {
        let cases: [(u32, u32, [u32; 4]); 12] = [
            (0x4040_0000, 0x4080_0000, [0x40a0_0000; 4]),
            (
                0x3f80_0000,
                0x3f80_0000,
                [0x3fb5_04f3, 0x3fb5_04f4, 0x3fb5_04f3, 0x3fb5_04f3],
            ),
            (
                0x2f01_daa6,
                0x2936_535f,
                [0x2f01_daa6, 0x2f01_daa7, 0x2f01_daa6, 0x2f01_daa6],
            ),
            (
                0x505d_0f39,
                0x4b45_3f4b,
                [0x505d_0f3e, 0x505d_0f3f, 0x505d_0f3e, 0x505d_0f3e],
            ),
            (
                0x4f4e_e97f,
                0x4b5a_a001,
                [0x4f4e_e9f3, 0x4f4e_e9f3, 0x4f4e_e9f2, 0x4f4e_e9f2],
            ),
            (
                0x4e9f_4567,
                0x4b7e_d7ff,
                [0x4e9f_4897, 0x4e9f_4897, 0x4e9f_4896, 0x4e9f_4896],
            ),
            (
                0x7f35_04f3,
                0x7f35_04f3,
                [0x7f80_0000, 0x7f80_0000, 0x7f7f_ffff, 0x7f7f_ffff],
            ),
            (
                0x7f7f_ffff,
                0x3f80_0000,
                [0x7f7f_ffff, 0x7f80_0000, 0x7f7f_ffff, 0x7f7f_ffff],
            ),
            (0x0000_0001, 0x0000_0001, [1, 2, 1, 1]),
            (0x0000_0001, 0x0000_0002, [2, 3, 2, 2]),
            (
                0x007f_ffff,
                0x0000_0001,
                [0x007f_ffff, 0x0080_0000, 0x007f_ffff, 0x007f_ffff],
            ),
            (
                0x0080_0000,
                0x0000_0001,
                [0x0080_0000, 0x0080_0001, 0x0080_0000, 0x0080_0000],
            ),
        ];
        for (x, y, want) in cases {
            assert_eq!(in_each_mode(x, y), want, "hypotf({x:#010x}, {y:#010x})");
            assert_eq!(in_each_mode(y, x), want, "hypotf({y:#010x}, {x:#010x})");
        }
        assert_eq!(hypotf(3.0, -4.0), 5.0);
    }

    #[test]
    fn the_infinities_the_zeros_and_the_nans_follow_the_rules() {
        let nan = |bits: u32| f32::from_bits(bits);
        for (x, y, want) in [
            // An infinity gives +inf, beside a quiet NaN too.
            (0x7f80_0000u32, 0x7fc0_0001u32, 0x7f80_0000u32),
            (0xff80_0000, 0x7fc0_0001, 0x7f80_0000),
            (0x7fc0_0001, 0xff80_0000, 0x7f80_0000),
            (0xff80_0000, 0x3f80_0000, 0x7f80_0000),
            // A zero gives the absolute value of the other.
            (0x8000_0000, 0xc040_0000, 0x4040_0000),
            (0, 0x8000_0000, 0),
            // A NaN comes back quieted, a signaling NaN before a quiet one, else the first.
            (0x7f80_0001, 0x3f80_0000, 0x7fc0_0001),
            (0x3f80_0000, 0xff80_0002, 0xffc0_0002),
            (0x7fc0_0003, 0x7f80_0004, 0x7fc0_0004),
            (0x7f80_0004, 0xffc0_0003, 0x7fc0_0004),
            (0x7fc0_0003, 0xffc0_0004, 0x7fc0_0003),
            (0xff80_0005, 0x7f80_0006, 0xffc0_0005),
            // A signaling NaN beside an infinity is still a NaN.
            (0x7f80_0007, 0x7f80_0000, 0x7fc0_0007),
        ] {
            assert_eq!(
                hypotf(nan(x), nan(y)).to_bits(),
                want,
                "hypotf({x:#010x}, {y:#010x})"
            );
        }
    }

    #[test]
    fn the_flags_are_the_ones_ieee_754_requires() {
        let flags = |x: u32, y: u32| {
            let (x, y) = (f32::from_bits(x), f32::from_bits(y));
            [
                hypotf_status::<Nearest>(x, y).1,
                hypotf_status::<Upward>(x, y).1,
                hypotf_status::<Downward>(x, y).1,
                hypotf_status::<TowardZero>(x, y).1,
            ]
        };
        let (inexact, tiny) = (Status::INEXACT, Status::UNDERFLOW | Status::INEXACT);
        let over = Status::OVERFLOW | Status::INEXACT;
        assert_eq!(flags(0x4040_0000, 0x4080_0000), [Status::NONE; 4]);
        assert_eq!(flags(0x3f80_0000, 0x3f80_0000), [inexact; 4]);
        assert_eq!(
            flags(0x7f7f_ffff, 0x3f80_0000),
            [inexact, over, inexact, inexact]
        );
        assert_eq!(flags(0x7f7f_ffff, 0x7f7f_ffff), [over; 4]);
        // Overflow where the unbounded rounding reaches 2^128: to nearest from half a unit below.
        assert_eq!(
            flags(0x7f35_04f3, 0x7f35_04f3),
            [over, over, inexact, inexact]
        );
        assert_eq!(flags(0x7f35_04f2, 0x7f35_04f2), [inexact; 4]);
        assert_eq!(flags(1, 1), [tiny; 4]);
        assert_eq!(flags(0x007f_ffff, 1), [tiny; 4]);
        assert_eq!(flags(0x0080_0000, 1), [inexact; 4]);
        assert_eq!(flags(0, 0x0080_0000), [Status::NONE; 4]);
        assert_eq!(flags(0x7f80_0001, 0x7f80_0000), [Status::INVALID; 4]);
        assert_eq!(flags(0x7fc0_0000, 0x7f80_0000), [Status::NONE; 4]);
    }
}
