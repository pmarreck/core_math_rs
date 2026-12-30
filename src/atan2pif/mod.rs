// Correctly-rounded half revolution arctangent function of two binary32 values.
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
// ExNative translated this file into Rust from src/binary32/atan2pi/atan2pif.c of CORE-MATH at the revision pinned in flake.nix.
// Source map: `atan2pif_in` is `cr_atan2pif` (without `errno` and the exception flags: they are computed in `status.rs`), with the mode of `fesetround` as the type `R`; `accurate` is the block of `cr_atan2pif` that runs the double-double polynomial when the rounding test fails (its branch for `ax==ay` cannot be reached, since the function returned before for those arguments), `muldd` and `polydd` are the C's of those names, in `src/rounding/dd_pair.rs` (they differ from those of `src/rounding/dd.rs`), `off` is the C's array of that name, written as a function of the index. The tables are in tables.rs. Rounding modes (`atan2pif_with`): the C computes in double and returns a float, so every operation of it is directed under `fesetround`, and the port emulates each one in the mode (`src/rounding/ops.rs`: sums, products, quotients and fused multiply-adds) and converts to float in the mode (`to_f32`); the only plain operations are multiplications by +1 or -1 or by 0 or 1 (`sgn`, `m`), which are exact in every mode, and by a power of two that does not underflow.

//! Correctly rounded `atan2(y, x) / pi` of two binary32 values.

mod status;
mod tables;

pub use status::atan2pif_status;

use crate::nan::quieted_of_two32;
use crate::rounding::dd_pair::{muldd, polydd};
use crate::rounding::ops::{add, div, fma, mul, sub};
use crate::rounding::{Downward, Nearest, Rounding, RoundingMode, TowardZero, Upward, to_f32};
use tables::{C, CD, CN};

/// `atan2pif(y, x)` correctly rounded to nearest (`cr_atan2pif` of CORE-MATH):
/// [`atan2pif_with`] with [`Nearest`](crate::Nearest). The arguments are in the
/// C's order: `y` first.
pub fn atan2pif(y: f32, x: f32) -> f32 {
    atan2pif_in::<Nearest>(y, x)
}

/// `atan2pif(y, x)` correctly rounded in the rounding mode `R`: the result of
/// CORE-MATH's `cr_atan2pif` run under `fesetround` of that mode, bit for bit,
/// with the mode chosen by the type `R` and never by the hardware.
///
/// The result is the float that mode rounds the exact `atan2(y, x) / pi` to: for
/// [`Upward`] the least float not below it, for [`Downward`] the greatest float
/// not above it, for [`TowardZero`] the one of those that is not farther from
/// zero. A NaN argument gives a NaN (a signaling NaN before a quiet one, else
/// the first, quieted); the zeros and infinities, and `|y| = |x|`, give the
/// exact multiples of 1/4 the standard says.
pub fn atan2pif_with<R: Rounding>(y: f32, x: f32) -> f32 {
    // One function for each mode, each a copy of the body with the mode folded
    // in, so that `atan2pif` keeps the code of the C's round-to-nearest function.
    match R::MODE {
        RoundingMode::Nearest => atan2pif(y, x),
        RoundingMode::Upward => atan2pif_upward(y, x),
        RoundingMode::Downward => atan2pif_downward(y, x),
        RoundingMode::TowardZero => atan2pif_toward_zero(y, x),
    }
}

#[inline(never)]
fn atan2pif_upward(y: f32, x: f32) -> f32 {
    atan2pif_in::<Upward>(y, x)
}

#[inline(never)]
fn atan2pif_downward(y: f32, x: f32) -> f32 {
    atan2pif_in::<Downward>(y, x)
}

#[inline(never)]
fn atan2pif_toward_zero(y: f32, x: f32) -> f32 {
    atan2pif_in::<TowardZero>(y, x)
}

/// `off[i]` of the C: the multiple of 1/2 that the quadrant `i` adds, with the sign of a zero for
/// the quadrants of 0 and -0 (`{0.0f, 0.5f, 1.0f, 0.5f, -0.0f, -0.5f, -1.0f, -0.5f}`).
#[inline(always)]
fn off(i: u32) -> f64 {
    match i {
        0 => 0.0,
        1 | 3 => 0.5,
        2 => 1.0,
        4 => -0.0,
        5 | 7 => -0.5,
        _ => -1.0,
    }
}

/// `sgn[bit]` and `sgnf[bit]` of the C: 1 or -1.
#[inline(always)]
fn sgn(bit: u32) -> f64 {
    if bit == 0 { 1.0 } else { -1.0 }
}

/// The body of `cr_atan2pif` with the rounding mode `R`.
#[inline(always)]
fn atan2pif_in<R: Rounding>(y: f32, x: f32) -> f32 {
    const INFINITY: u32 = 0xff << 23;
    let (ux, uy) = (x.to_bits(), y.to_bits());
    let (ax, ay) = (ux & (!0u32 >> 1), uy & (!0u32 >> 1));
    if ay >= INFINITY || ax >= INFINITY {
        // x or y is a NaN or an infinity.
        return infinity_or_nan(y, x);
    }
    if ay == 0 {
        if ax == 0 {
            // `off[i]` for i = (uy>>31)*4 + (ux>>31)*2: an exact float
            return off((uy >> 31) * 4 + (ux >> 31) * 2) as f32;
        }
        if ux >> 31 == 0 {
            // 0.0f*sgnf[uy>>31]
            return if uy >> 31 == 0 { 0.0 } else { -0.0 };
        }
    }
    if ax == ay {
        // The C's `s`: the angles of the diagonals in units of pi, by the signs of y and x.
        let diagonals = [0.25f32, 0.75, -0.25, -0.75];
        return diagonals[((uy >> 31) * 2 + (ux >> 31)) as usize];
    }
    let gt = u32::from(ay > ax);
    let i = (uy >> 31) * 4 + (ux >> 31) * 2 + gt;
    let (zx, zy) = (f64::from(x), f64::from(y));
    // m[gt]*zx + m[1-gt]*zy and m[gt]*zy + m[1-gt]*zx: the factors are 0 and 1, so the products
    // are exact; the sums are in the mode (the sign of a zero numerator: y = 0, x < 0).
    let (num, den) = if gt == 0 {
        (add::<R>(0.0 * zx, zy), add::<R>(0.0 * zy, zx))
    } else {
        (add::<R>(zx, 0.0 * zy), add::<R>(zy, 0.0 * zx))
    };
    let mut z = div::<R>(num, den);
    let mut r = CN[0];
    let z2 = mul::<R>(z, z);
    z *= sgn(gt); // exact: a sign change
    // avoid spurious underflow in the polynomial evaluation excluding extremely small arguments
    if z2 > f64::from_bits(0x3c90_0000_0000_0000) {
        // z2 > 0x1p-54
        let z4 = mul::<R>(z2, z2);
        let z8 = mul::<R>(z4, z4);
        let poly = |c: &[f64; 7]| {
            let mut c0 = add::<R>(c[0], mul::<R>(z2, c[1]));
            let c2 = add::<R>(c[2], mul::<R>(z2, c[3]));
            let mut c4 = add::<R>(c[4], mul::<R>(z2, c[5]));
            let c6 = c[6];
            c0 = add::<R>(c0, mul::<R>(z4, c2));
            c4 = add::<R>(c4, mul::<R>(z4, c6));
            add::<R>(c0, mul::<R>(z8, c4))
        };
        r = div::<R>(poly(&CN), poly(&CD));
    }
    r = add::<R>(mul::<R>(z, r), off(i));
    let res = r.to_bits();
    if res << 1 > 0x6d40_0000_0000_0000 && (res.wrapping_add(8) & 0xfff_ffff) <= 16 {
        // |res| > 0x1p-149; the C's branch for ax == ay is not reachable here (it returned above)
        r = accurate::<R>(zx, zy, gt, i);
    }
    to_f32::<R>(r)
}

/// The branch of the C for an argument that is a NaN or an infinity: a NaN argument gives the
/// NaN of the rule (a signaling NaN before a quiet one, else the first, quieted: src/nan.rs,
/// where the C's `x + y` has the chip's bits); the infinities give the exact angles, in units of
/// pi, of the diagonals (3/4 and 1/4) and of the axes.
#[inline(never)]
#[cold]
fn infinity_or_nan(y: f32, x: f32) -> f32 {
    const INFINITY: u32 = 0xff << 23;
    let (ux, uy) = (x.to_bits(), y.to_bits());
    let (ax, ay) = (ux & (!0u32 >> 1), uy & (!0u32 >> 1));
    if ay > INFINITY || ax > INFINITY {
        return quieted_of_two32(y, x);
    }
    let (yinf, xinf) = (ay == INFINITY, ax == INFINITY);
    // The products by sgnf are exact.
    let sgnf = if uy >> 31 == 0 { 1.0f32 } else { -1.0 };
    if yinf && xinf {
        return if ux >> 31 != 0 {
            0.75 * sgnf
        } else {
            0.25 * sgnf
        };
    }
    if xinf {
        return if ux >> 31 != 0 { sgnf } else { 0.0 * sgnf };
    }
    // yinf
    0.5 * sgnf
}

/// The double-double evaluation the C runs when the rounding test of the fast path fails:
/// the result as a double, which the caller converts to float in the mode.
#[cold]
#[inline(never)]
fn accurate<R: Rounding>(zx: f64, zy: f64, gt: u32, i: u32) -> f64 {
    let (zh, zl);
    if gt == 0 {
        zh = div::<R>(zy, zx);
        zl = div::<R>(fma::<R>(zh, -zx, zy), zx);
    } else {
        zh = div::<R>(zx, zy);
        zl = div::<R>(fma::<R>(zh, -zy, zx), zy);
    }
    let (z2h, z2l) = muldd::<R>(zh, zl, zh, zl);
    let (ph, pl) = polydd::<R>(z2h, z2l, &C);
    // zh *= sgn[gt] and zl *= sgn[gt]: sign changes, exact
    let (zh, zl) = (zh * sgn(gt), zl * sgn(gt));
    let (ph, pl) = muldd::<R>(zh, zl, ph, pl);
    let sh = add::<R>(ph, off(i));
    let sl = add::<R>(add::<R>(sub::<R>(off(i), sh), ph), pl);
    let rf = to_f32::<R>(sh);
    let th = f64::from(rf);
    let dh = sub::<R>(sh, th);
    let tm = add::<R>(dh, sl);
    let mut r = add::<R>(th, tm);
    let d = sub::<R>(r, th);
    if d.to_bits() << 12 == 0 {
        let (ad, am) = (d.abs(), tm.abs());
        // d*0x1p-10: a power of two on a value far above 2^-1000, exact
        let step = d * f64::from_bits(0x3f50_0000_0000_0000);
        if ad > am {
            r = sub::<R>(r, step);
        }
        if ad < am {
            r = add::<R>(r, step);
        }
    }
    r
}

#[cfg(test)]
mod tests {
    use super::{atan2pif, atan2pif_with};
    use crate::atan2pif_status;
    use crate::rounding::{Downward, Nearest, TowardZero, Upward};
    use crate::status::Status;

    /// The result bits in the order nearest, upward, downward, toward zero.
    fn in_each_mode(y: u32, x: u32) -> [u32; 4] {
        let (y, x) = (f32::from_bits(y), f32::from_bits(x));
        [
            atan2pif_with::<Nearest>(y, x).to_bits(),
            atan2pif_with::<Upward>(y, x).to_bits(),
            atan2pif_with::<Downward>(y, x).to_bits(),
            atan2pif_with::<TowardZero>(y, x).to_bits(),
        ]
    }

    /// The results of MPFR (tests/mpfr/bivariate32.c) in each mode: the exact multiples of 1/4,
    /// ordinary ratios, tiny ratios and subnormal results.
    #[test]
    fn the_results_in_each_mode_are_the_correctly_rounded_ones() {
        let cases: [(u32, u32, [u32; 4]); 16] = [
            (0x3f80_0000, 0x3f80_0000, [0x3e80_0000; 4]),
            (0x3f80_0000, 0xbf80_0000, [0x3f40_0000; 4]),
            (0xbf80_0000, 0x3f80_0000, [0xbe80_0000; 4]),
            (
                0x4000_0000,
                0x3f80_0000,
                [0x3eb4_6fec, 0x3eb4_6fec, 0x3eb4_6feb, 0x3eb4_6feb],
            ),
            (
                0x3f80_0000,
                0x4000_0000,
                [0x3e17_2029, 0x3e17_2029, 0x3e17_2028, 0x3e17_2028],
            ),
            (1, 0x3f80_0000, [0, 1, 0, 0]),
            (
                0x0080_0000,
                0x3f80_0000,
                [0x0028_be61, 0x0028_be61, 0x0028_be60, 0x0028_be60],
            ),
            (
                0x8080_0000,
                0x3f80_0000,
                [0x8028_be61, 0x8028_be60, 0x8028_be61, 0x8028_be60],
            ),
            (0, 0x8000_0000, [0x3f80_0000; 4]),
            (0x8000_0000, 0x8000_0000, [0xbf80_0000; 4]),
            (0x3f80_0000, 0, [0x3f00_0000; 4]),
            (0x7f80_0000, 0x7f80_0000, [0x3e80_0000; 4]),
            (0x7f80_0000, 0xff80_0000, [0x3f40_0000; 4]),
            (0x3f80_0000, 0xff80_0000, [0x3f80_0000; 4]),
            (
                0x3400_0000,
                0x3f80_0000,
                [0x3322_f983, 0x3322_f984, 0x3322_f983, 0x3322_f983],
            ),
            (
                0x3f80_0000,
                0x4b80_0000,
                [0x32a2_f983, 0x32a2_f984, 0x32a2_f983, 0x32a2_f983],
            ),
        ];
        for (y, x, want) in cases {
            assert_eq!(in_each_mode(y, x), want, "atan2pif({y:#010x}, {x:#010x})");
        }
        assert_eq!(atan2pif(1.0, 1.0), 0.25);
    }

    #[test]
    fn the_zeros_the_infinities_and_the_nans_follow_the_rules() {
        for (y, x, want) in [
            (0u32, 0u32, 0u32),
            (0x8000_0000, 0, 0x8000_0000),
            (0, 0x4040_0000, 0),
            (0x8000_0000, 0x4040_0000, 0x8000_0000),
            (0x4040_0000, 0x7f80_0000, 0),
            (0xc040_0000, 0x7f80_0000, 0x8000_0000),
            (0x4040_0000, 0xff80_0000, 0x3f80_0000),
            (0xc040_0000, 0xff80_0000, 0xbf80_0000),
            (0x7f80_0000, 0x4040_0000, 0x3f00_0000),
            (0xff80_0000, 0x4040_0000, 0xbf00_0000),
            (0x7f80_0001, 0x3f80_0000, 0x7fc0_0001),
            (0x3f80_0000, 0xff80_0002, 0xffc0_0002),
            (0x7fc0_0003, 0x7f80_0004, 0x7fc0_0004),
            (0x7fc0_0003, 0xffc0_0004, 0x7fc0_0003),
        ] {
            assert_eq!(
                atan2pif(f32::from_bits(y), f32::from_bits(x)).to_bits(),
                want,
                "atan2pif({y:#010x}, {x:#010x})"
            );
        }
    }

    #[test]
    fn the_flags_are_the_ones_ieee_754_requires() {
        let flags = |y: u32, x: u32| {
            let (y, x) = (f32::from_bits(y), f32::from_bits(x));
            [
                atan2pif_status::<Nearest>(y, x).1,
                atan2pif_status::<Upward>(y, x).1,
                atan2pif_status::<Downward>(y, x).1,
                atan2pif_status::<TowardZero>(y, x).1,
            ]
        };
        let (inexact, tiny) = (Status::INEXACT, Status::UNDERFLOW | Status::INEXACT);
        assert_eq!(flags(0x3f80_0000, 0x3f80_0000), [Status::NONE; 4]);
        assert_eq!(flags(0, 0x8000_0000), [Status::NONE; 4]);
        assert_eq!(flags(0x3f80_0000, 0x4000_0000), [inexact; 4]);
        assert_eq!(flags(1, 0x3f80_0000), [tiny; 4]);
        assert_eq!(flags(0x0080_0000, 0x3f80_0000), [tiny; 4]);
        assert_eq!(flags(0x7f80_0001, 0x3f80_0000), [Status::INVALID; 4]);
        assert_eq!(flags(0x7fc0_0000, 0x3f80_0000), [Status::NONE; 4]);
    }
}
