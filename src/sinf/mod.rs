// Correctly-rounded sine of binary32 value.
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
// ExNative translated this file into Rust from src/binary32/sin/sinf.c of CORE-MATH at the revision pinned in flake.nix.
// Source map: `sinf_in` is `cr_sinf` (without `errno` and the exception flags: they are computed in `status.rs`), with the mode of `fesetround` as the type `R`; `rltl` and `rltl0` are the C's of those names, `add_sign` and `as_sinf_database` are its own, `DATABASE` is the `st` table of the latter; `rbig` and `as_sinf_big` are in big.rs. The tables are in tables.rs. The mode applies to both double and float operations.

//! Correctly rounded sine of binary32 values.

mod big;
mod status;
mod tables;

pub use status::sinf_status;

use crate::rounding::{
    Downward, Nearest, Rounding, RoundingMode, TowardZero, Upward, add32, fma32, mul32,
    round_product, round_sum, to_f32,
};
use crate::{b, round_ties_even};
use big::as_sinf_big;
use tables::{A, B, TB};

/// `sinf(x)` correctly rounded to nearest (`cr_sinf` of CORE-MATH):
/// [`sinf_with`] with [`Nearest`](crate::Nearest).
pub fn sinf(x: f32) -> f32 {
    sinf_in::<Nearest>(x)
}

/// `sinf(x)` correctly rounded in the rounding mode `R`: the result of
/// CORE-MATH's `cr_sinf` run under `fesetround` of that mode, bit for bit, with
/// the mode chosen by the type `R` and never by the hardware.
///
/// The result is the float that mode rounds the exact sine of `x` to: for
/// [`Upward`] the least float not below it, for [`Downward`] the greatest float
/// not above it, for [`TowardZero`] the one of those that is not farther from
/// zero. `sinf(+-0)` is `+-0`; an infinity has no sine and gives the default
/// NaN; a NaN argument gives that NaN with its quiet bit set.
pub fn sinf_with<R: Rounding>(x: f32) -> f32 {
    match R::MODE {
        RoundingMode::Nearest => sinf(x),
        RoundingMode::Upward => sinf_upward(x),
        RoundingMode::Downward => sinf_downward(x),
        RoundingMode::TowardZero => sinf_toward_zero(x),
    }
}

#[inline(never)]
fn sinf_upward(x: f32) -> f32 {
    sinf_in::<Upward>(x)
}

#[inline(never)]
fn sinf_downward(x: f32) -> f32 {
    sinf_in::<Downward>(x)
}

#[inline(never)]
fn sinf_toward_zero(x: f32) -> f32 {
    sinf_in::<TowardZero>(x)
}

/// `roundeven_finite` of the C: the nearest integer, ties to even, in every
/// rounding mode (the C uses an instruction that ignores the mode).
#[inline(always)]
fn roundeven_finite(x: f64) -> f64 {
    round_ties_even(x)
}

/// The integer the C reads from the low bits of `0x1.8p52 + id` for an integral
/// `id`.
#[inline(always)]
fn integer_bits(id: f64) -> i32 {
    (b(0x4338000000000000) + id).to_bits() as i32
}

/// `rltl` of the C: the reduction of a float argument by pi/16, with its quotient.
/// `idh - id` is exact (the difference of a double and the integer nearest to
/// it) and the other operations are in the mode.
#[inline(always)]
fn rltl<R: Rounding>(z: f32) -> (f64, i32) {
    let x = f64::from(z);
    let idl = round_product::<R>(b(0xbe2b1bbead603d8b), x);
    let idh = round_product::<R>(b(0x40145f306e000000), x);
    let id = roundeven_finite(idh);
    (
        round_sum::<R>(round_sum::<R>(idh, -id), idl),
        integer_bits(id),
    )
}

/// `rltl0` of the C: the reduction for the smaller arguments.
#[inline(always)]
fn rltl0<R: Rounding>(x: f64) -> (f64, i32) {
    let idh = round_product::<R>(b(0x40145f306dc9c883), x);
    let id = roundeven_finite(idh);
    (round_sum::<R>(idh, -id), integer_bits(id))
}

/// `z*z`, `z*z*z*z`, and the polynomials `aa` and `bb` of the C, each operation
/// in the mode (the fast path of the C is double arithmetic, which under
/// `fesetround` rounds in the mode: where the exact sine is within a double's
/// half unit of a float, as for the arguments of the exhaustive campaign's
/// differences, only that rounding says on which side of the float the result
/// falls).
#[inline(always)]
pub(super) fn polynomials<R: Rounding>(z: f64) -> (f64, f64, f64) {
    let z2 = round_product::<R>(z, z);
    let z4 = round_product::<R>(z2, z2);
    let poly = |c: &[f64; 4]| {
        let low = round_sum::<R>(c[0], round_product::<R>(z2, c[1]));
        let high = round_sum::<R>(c[2], round_product::<R>(z2, c[3]));
        round_sum::<R>(low, round_product::<R>(z4, high))
    };
    (z2, poly(&A), poly(&B))
}

/// `add_sign` of the C: `sgn*rh + sgn*rl` in float, in the mode.
#[inline(always)]
fn add_sign<R: Rounding>(x: f32, rh: f32, rl: f32) -> f32 {
    let sgn = 1.0f32.copysign(x);
    add32::<R>(mul32::<R>(sgn, rh), mul32::<R>(sgn, rl))
}

/// The hard cases of `as_sinf_database`: the bits of |x| of the C's `st`, with
/// the two floats it adds for the result.
const DATABASE: [(u32, f32, f32); 4] = [
    (
        0x46199998,
        f32::from_bits(0xbeb1fa5d),
        f32::from_bits(0xb2000000),
    ),
    (
        0x3f3adc51,
        f32::from_bits(0x3f2ab445),
        f32::from_bits(0xb2800000),
    ),
    (
        0x3fa7832a,
        f32::from_bits(0x3f7741b6),
        f32::from_bits(0xb2800000),
    ),
    (
        0x4116cbe4,
        f32::from_bits(0xb2ccde2d),
        f32::from_bits(0xa6000000),
    ),
];

/// `as_sinf_database` of the C, called with `r = 0.0`: the result for the
/// four hard cases (for |x| given by `x`), and 0 (the C's `r`) for any other.
#[cold]
#[inline(never)]
fn as_sinf_database<R: Rounding>(x: f32, r: f64) -> f32 {
    let ax = x.to_bits() & (!0u32 >> 1);
    for (arg, rh, rl) in DATABASE {
        if arg == ax {
            return add_sign::<R>(x, rh, rl);
        }
    }
    to_f32::<R>(r)
}

/// The body of `cr_sinf` with the rounding mode `R`.
#[inline(always)]
fn sinf_in<R: Rounding>(x: f32) -> f32 {
    let t = x.to_bits();
    let ax = t << 1;
    let z0 = f64::from(x);
    if !(0x73000000..=0x99000000).contains(&ax) {
        // |x| > 0x1p+26 or |x| < 0x1p-12
        if ax < 0x73000000 {
            // |x| < 0x1p-12
            if ax < 0x66000000 {
                // |x| < 0x1p-25
                if ax == 0 {
                    return x;
                }
                return fma32::<R>(-x, x.abs(), x);
            }
            let a = mul32::<R>(f32::from_bits(0xbe2aaaab), x);
            return add32::<R>(mul32::<R>(a, mul32::<R>(x, x)), x);
        }
        return as_sinf_big::<R>(x);
    }
    let (z, ia);
    if ax < 0x822d97c8 {
        if ax == 0x7e75b8a2 || ax == 0x7f4f0654 {
            return as_sinf_database::<R>(x, 0.0);
        }
        (z, ia) = rltl0::<R>(z0);
    } else {
        if ax == 0x8c333330 {
            return as_sinf_database::<R>(x, 0.0);
        }
        (z, ia) = rltl::<R>(x);
    }
    let (z2, aa, bb) = polynomials::<R>(z);
    let s0 = TB[(ia & 31) as usize];
    let c0 = TB[(ia.wrapping_add(8) & 31) as usize];
    let sum = round_sum::<R>(s0, round_product::<R>(aa, round_product::<R>(z, c0)));
    let r = round_sum::<R>(sum, -round_product::<R>(bb, round_product::<R>(z2, s0)));
    to_f32::<R>(r)
}

#[cfg(test)]
mod tests {
    use super::{sinf, sinf_status, sinf_with};
    use crate::rounding::{Downward, Nearest, TowardZero, Upward};
    use crate::status::Status;

    /// The result bits in the order nearest, upward, downward, toward zero.
    fn in_each_mode(x: u32) -> [u32; 4] {
        let x = f32::from_bits(x);
        [
            sinf_with::<Nearest>(x).to_bits(),
            sinf_with::<Upward>(x).to_bits(),
            sinf_with::<Downward>(x).to_bits(),
            sinf_with::<TowardZero>(x).to_bits(),
        ]
    }

    /// The results of MPFR (tests/mpfr/univariate32.c) in each mode: ordinary arguments, the C's
    /// hard cases, the subnormal and the least normal arguments, whose results are tiny.
    #[test]
    fn the_results_in_each_mode_are_the_correctly_rounded_ones() {
        let cases: [(u32, [u32; 4]); 6] = [
            (
                0x3f80_0000,
                [0x3f57_6aa4, 0x3f57_6aa5, 0x3f57_6aa4, 0x3f57_6aa4],
            ),
            (
                0x4619_9998,
                [0xbeb1_fa5d, 0xbeb1_fa5d, 0xbeb1_fa5e, 0xbeb1_fa5d],
            ),
            (
                0x3f3a_dc51,
                [0x3f2a_b445, 0x3f2a_b445, 0x3f2a_b444, 0x3f2a_b444],
            ),
            (
                0x0080_0000,
                [0x0080_0000, 0x0080_0000, 0x007f_ffff, 0x007f_ffff],
            ),
            (
                0x8080_0000,
                [0x8080_0000, 0x807f_ffff, 0x8080_0000, 0x807f_ffff],
            ),
            (1, [1, 1, 0, 0]),
        ];
        for (x, want) in cases {
            assert_eq!(in_each_mode(x), want, "sinf({x:#010x})");
        }
        assert_eq!(sinf(1.0).to_bits(), 0x3f57_6aa4);
    }

    /// The arguments whose sine is so near a float (or -1) that round-to-nearest double
    /// arithmetic, with only the last conversion in the mode, gets the directed results wrong:
    /// the results of MPFR, which the C's own directed arithmetic gives too.
    #[test]
    fn the_arguments_near_a_float_have_the_directed_results_of_the_c() {
        let (nearest, upward) = (0xbf80_0000u32, 0xbf7f_ffffu32);
        for x in [
            0x53b1_46a6u32,
            0x7758_4625,
            0xc37c_e5f1,
            0xd0a3_e87f,
            0xe589_8498,
            0xea19_76f1,
            0xef79_be45,
        ] {
            assert_eq!(
                in_each_mode(x),
                [nearest, upward, nearest, upward],
                "sinf({x:#010x})"
            );
        }
        assert_eq!(
            in_each_mode(0x4afd_ece4),
            [0xbf7f_b6e1, 0xbf7f_b6e0, 0xbf7f_b6e1, 0xbf7f_b6e0]
        );
    }

    #[test]
    fn the_zeros_the_infinities_and_the_nans_follow_the_rules() {
        for (x, want) in [
            (0u32, 0u32),
            (0x8000_0000, 0x8000_0000),
            // An infinity has no sine: the default NaN.
            (0x7f80_0000, 0x7fc0_0000),
            (0xff80_0000, 0x7fc0_0000),
            // A NaN argument comes back with its quiet bit set, sign and payload kept.
            (0x7f80_0001, 0x7fc0_0001),
            (0xffc0_1234, 0xffc0_1234),
        ] {
            assert_eq!(in_each_mode(x), [want; 4], "sinf({x:#010x})");
        }
    }

    #[test]
    fn the_flags_are_the_ones_ieee_754_requires() {
        let flags = |x: u32| {
            [
                sinf_status::<Nearest>(f32::from_bits(x)).1,
                sinf_status::<Upward>(f32::from_bits(x)).1,
                sinf_status::<Downward>(f32::from_bits(x)).1,
                sinf_status::<TowardZero>(f32::from_bits(x)).1,
            ]
        };
        let (inexact, tiny) = (Status::INEXACT, Status::UNDERFLOW | Status::INEXACT);
        assert_eq!(flags(0x3f80_0000), [inexact; 4]);
        assert_eq!(flags(1), [tiny; 4]);
        // The least normal float: tiny only where the result is the float below it.
        assert_eq!(flags(0x0080_0000), [inexact, inexact, tiny, tiny]);
        assert_eq!(flags(0x8080_0000), [inexact, tiny, inexact, tiny]);
        assert_eq!(flags(0), [Status::NONE; 4]);
        assert_eq!(flags(0x7f80_0000), [Status::INVALID; 4]);
    }
}
