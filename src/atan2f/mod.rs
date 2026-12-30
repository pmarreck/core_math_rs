// Correctly-rounded arctangent function of two binary32 values.
//
// Copyright (c) 2022-2026 Alexei Sibidanov <sibid@uvic.ca> and Paul Zimmermann.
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
// ExNative translated this file into Rust from src/binary32/atan2/atan2f.c of CORE-MATH at the revision pinned in flake.nix.
// Source map: `atan2f_in` is `cr_atan2f` (without `errno` and the exception flags: they are computed in `status.rs`), with the mode of `fesetround` as the type `R`; `tiny` is `cr_atan2f_tiny`, `accurate` is the block of `cr_atan2f` that runs the double-double polynomial when the rounding test fails, `polydd` is the C's `polydd` (the double-double helpers `fasttwosum`, `fastsum` and `muldd` are those of `src/rounding/dd.rs`, which are the same operations), `off` and `offl` are the C's arrays of those names, written as a function of the index. The tables are in tables.rs. Rounding modes (`atan2f_with`): the C computes in double and returns a float, so every operation of it is directed under `fesetround`, and the port emulates each one in the mode (`src/rounding/ops.rs`: sums, products, quotients and fused multiply-adds) and converts to float in the mode (`to_f32`); the only plain operations are multiplications by +1 or -1 or by 0 or 1 (`sgn`, `m`), which are exact in every mode, and by a power of two that does not underflow.

//! Correctly rounded arc tangent `atan2(y, x)` of two binary32 values.

mod status;
mod tables;

pub use status::atan2f_status;

use crate::b;
use crate::nan::quieted_of_two32;
use crate::rounding::dd::{fastsum, fasttwosum, muldd};
use crate::rounding::ops::{add, div, fma, mul, sub};
use crate::rounding::{
    Downward, Nearest, Rounding, RoundingMode, TowardZero, Upward, round_sum, to_f32,
};
use tables::{C, CD, CN};

/// `atan2f(y, x)` correctly rounded to nearest (`cr_atan2f` of CORE-MATH):
/// [`atan2f_with`] with [`Nearest`](crate::Nearest). The arguments are in the
/// C's order: `y` first.
pub fn atan2f(y: f32, x: f32) -> f32 {
    atan2f_in::<Nearest>(y, x)
}

/// `atan2f(y, x)` correctly rounded in the rounding mode `R`: the result of
/// CORE-MATH's `cr_atan2f` run under `fesetround` of that mode, bit for bit,
/// with the mode chosen by the type `R` and never by the hardware.
///
/// The result is the float that mode rounds the exact angle to: for
/// [`Upward`] the least float not below it, for [`Downward`] the greatest float
/// not above it, for [`TowardZero`] the one of those that is not farther from
/// zero. A NaN argument gives a NaN (a signaling NaN before a quiet one, else
/// the first, quieted); the zeros and infinities follow IEEE 754's `atan2`.
pub fn atan2f_with<R: Rounding>(y: f32, x: f32) -> f32 {
    // One function for each mode, each a copy of the body with the mode folded
    // in, so that `atan2f` keeps the code of the C's round-to-nearest function.
    match R::MODE {
        RoundingMode::Nearest => atan2f(y, x),
        RoundingMode::Upward => atan2f_upward(y, x),
        RoundingMode::Downward => atan2f_downward(y, x),
        RoundingMode::TowardZero => atan2f_toward_zero(y, x),
    }
}

#[inline(never)]
fn atan2f_upward(y: f32, x: f32) -> f32 {
    atan2f_in::<Upward>(y, x)
}

#[inline(never)]
fn atan2f_downward(y: f32, x: f32) -> f32 {
    atan2f_in::<Downward>(y, x)
}

#[inline(never)]
fn atan2f_toward_zero(y: f32, x: f32) -> f32 {
    atan2f_in::<TowardZero>(y, x)
}

/// pi, pi/2 and the low part of pi/2 (`pi`, `pi2` and `pi2l` of the C).
const PI: f64 = b(0x400921fb54442d18);
const PI2: f64 = b(0x3ff921fb54442d18);
const PI2L: f64 = b(0x3c91a62633145c07);
/// 3 pi/4 and pi/4 as the C writes them (`0x1.2d97c7f3321d2p+1`, `0x1.921fb54442d18p-1`).
const THREE_PI4: f64 = b(0x4002d97c7f3321d2);
const PI4: f64 = b(0x3fe921fb54442d18);

/// `off[i]` of the C: the multiple of pi/2 that the quadrant `i` adds, with the sign of a zero
/// for the quadrants of 0 and -0 (`{0.0f, pi2, pi, pi2, -0.0f, -pi2, -pi, -pi2}`).
#[inline(always)]
fn off(i: u32) -> f64 {
    match i {
        0 => 0.0,
        1 | 3 => PI2,
        2 => PI,
        4 => -0.0,
        5 | 7 => -PI2,
        _ => -PI,
    }
}

/// `offl[i]` of the C: the low part of `off[i]` (`{0.0f, pi2l, 2*pi2l, pi2l, -0.0f, -pi2l,
/// -2*pi2l, -pi2l}`).
#[inline(always)]
fn offl(i: u32) -> f64 {
    match i {
        0 => 0.0,
        1 | 3 => PI2L,
        2 => 2.0 * PI2L,
        4 => -0.0,
        5 | 7 => -PI2L,
        _ => -2.0 * PI2L,
    }
}

/// `sgn[bit]` of the C: 1 or -1.
#[inline(always)]
fn sgn(bit: u32) -> f64 {
    if bit == 0 { 1.0 } else { -1.0 }
}

/// The body of `cr_atan2f` with the rounding mode `R`.
#[inline(always)]
fn atan2f_in<R: Rounding>(y: f32, x: f32) -> f32 {
    const INFINITY: u32 = 0xff << 23;
    let (ux, uy) = (x.to_bits(), y.to_bits());
    let (ax, ay) = (ux & (!0u32 >> 1), uy & (!0u32 >> 1));
    if ay >= INFINITY || ax >= INFINITY {
        // x or y is a NaN or an infinity.
        return infinity_or_nan::<R>(y, x);
    }
    if ay == 0 {
        if ax == 0 {
            let i = (uy >> 31) * 4 + (ux >> 31) * 2;
            return if ux >> 31 != 0 {
                to_f32::<R>(round_sum::<R>(off(i), offl(i)))
            } else {
                to_f32::<R>(off(i))
            };
        }
        if ux >> 31 == 0 {
            // 0.0*sgn[uy>>31]
            return if uy >> 31 == 0 { 0.0 } else { -0.0 };
        }
    }
    let gt = u32::from(ay > ax);
    let i = (uy >> 31) * 4 + (ux >> 31) * 2 + gt;
    let (zx, zy) = (f64::from(x), f64::from(y));
    // m[gt]*zx + m[1-gt]*zy and m[gt]*zy + m[1-gt]*zx: the factors are 0 and 1, so the
    // products are exact (a zero keeps the sign of the other factor); the sums are in
    // the mode, which matters for the sign of a zero numerator (y = 0, x < 0).
    let (num, den) = if gt == 0 {
        (round_sum::<R>(0.0 * zx, zy), round_sum::<R>(0.0 * zy, zx))
    } else {
        (round_sum::<R>(zx, 0.0 * zy), round_sum::<R>(zy, 0.0 * zx))
    };
    let mut z = div::<R>(num, den);
    // z = x/y if |y| > |x|, and z = y/x otherwise
    let d = ax as i32 - ay as i32;
    let mut r;
    if d < 27 << 23 && d > -(27 << 23) {
        let z2 = mul::<R>(z, z);
        let z4 = mul::<R>(z2, z2);
        let z8 = mul::<R>(z4, z4);
        // z2 cannot underflow, since for |y|=0x1p-149 and |x|=0x1.fffffep+127 we get
        // |z| > 2^-277 thus z2 > 2^-554, but z4 and z8 might underflow (in the mode).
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
    } else {
        r = 1.0;
    }
    z *= sgn(gt); // exact: a sign change
    r = add::<R>(mul::<R>(z, r), off(i));
    let res = r.to_bits();
    if (res.wrapping_add(8) & 0xfff_ffff) <= 16 {
        // check tiny y/x
        if ay < ax && ((ax - ay) >> 23) >= 25 {
            return tiny::<R>(y, x);
        }
        r = accurate::<R>(zx, zy, gt, i);
    }
    to_f32::<R>(r)
}

/// The branch of the C for an argument that is a NaN or an infinity: a NaN argument gives the
/// NaN of the rule (a signaling NaN before a quiet one, else the first, quieted: src/nan.rs,
/// where the C's `x + y` has the chip's bits); the infinities give the angles of the
/// diagonals and of the axes, in the mode.
#[inline(never)]
#[cold]
fn infinity_or_nan<R: Rounding>(y: f32, x: f32) -> f32 {
    const INFINITY: u32 = 0xff << 23;
    let (ux, uy) = (x.to_bits(), y.to_bits());
    let (ax, ay) = (ux & (!0u32 >> 1), uy & (!0u32 >> 1));
    if ay > INFINITY || ax > INFINITY {
        return quieted_of_two32(y, x);
    }
    let (yinf, xinf) = (ay == INFINITY, ax == INFINITY);
    // The products by sgn are exact, and each result is a double converted to float in the mode.
    let signed = |value: f64| to_f32::<R>(value * sgn(uy >> 31));
    if yinf && xinf {
        return if ux >> 31 != 0 {
            signed(THREE_PI4)
        } else {
            signed(PI4)
        };
    }
    if xinf {
        return if ux >> 31 != 0 {
            signed(PI)
        } else {
            signed(0.0)
        };
    }
    // yinf
    signed(PI2)
}

/// `cr_atan2f_tiny` of the C: for y/x tiny, the Taylor approximation z - z^3/3 where z = y/x.
#[inline(always)]
fn tiny<R: Rounding>(y: f32, x: f32) -> f32 {
    let (dy, dx) = (f64::from(y), f64::from(x));
    let z = div::<R>(dy, dx);
    let e = fma::<R>(-z, dx, dy);
    // z * x + e = y thus y/x = z + e/x
    const C: f64 = b(0xbfd5555555555555); // -1/3 rounded to nearest
    let zz = mul::<R>(z, z);
    let cz = mul::<R>(C, z);
    let e = add::<R>(div::<R>(e, dx), mul::<R>(cz, zz));
    let mut t = z.to_bits();
    if t & 0xfff_ffff == 0 {
        // boundary case: if z and e are of same sign (resp. of different signs), the significand
        // of t is increased (resp. decreased) by 1 to avoid a double-rounding issue when
        // rounding t.f to binary32.
        if mul::<R>(z, e) > 0.0 {
            t = t.wrapping_add(1);
        } else {
            t = t.wrapping_sub(1);
        }
    }
    to_f32::<R>(f64::from_bits(t))
}

/// `polydd` of the C: the double-double polynomial of `n` terms of `c` at `xh + xl`.
#[inline(always)]
fn polydd<R: Rounding>(xh: f64, xl: f64, c: &[[f64; 2]]) -> (f64, f64) {
    let mut i = c.len() - 1;
    let (mut ch, mut cl) = (c[i][0], c[i][1]);
    while i > 0 {
        i -= 1;
        (ch, cl) = muldd::<R>(xh, xl, ch, cl);
        (ch, cl) = fastsum::<R>(c[i][0], c[i][1], ch, cl);
    }
    (ch, cl)
}

/// The double-double evaluation the C runs when the rounding test of the fast path fails
/// (`if(__builtin_expect(((res.u + 8)&0xfffffff) <= 16, 0))`, after its tiny branch): the
/// result as a double, which the caller converts to float in the mode.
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
    let sl = add::<R>(add::<R>(add::<R>(sub::<R>(off(i), sh), ph), pl), offl(i));
    let (sh, sl) = fasttwosum::<R>(sh, sl);
    let mut th = sh.to_bits();
    // sh*0x1p-60: a power of two on a value above 2^-90, exact
    let eps = sh * f64::from_bits(0x3c30_0000_0000_0000);
    if add::<R>(sh, eps) == sub::<R>(sh, eps) {
        let product = mul::<R>(sh, sl);
        if product < 0.0 {
            th = th.wrapping_sub(u64::from(th & 0xfff_ffff == 0));
        }
        if product > 0.0 {
            th |= 1;
        }
    }
    f64::from_bits(th)
}

#[cfg(test)]
mod tests {
    use super::{atan2f, atan2f_with};
    use crate::atan2f_status;
    use crate::rounding::{Downward, Nearest, TowardZero, Upward};
    use crate::status::Status;

    /// The result bits in the order nearest, upward, downward, toward zero.
    fn in_each_mode(y: u32, x: u32) -> [u32; 4] {
        let (y, x) = (f32::from_bits(y), f32::from_bits(x));
        [
            atan2f_with::<Nearest>(y, x).to_bits(),
            atan2f_with::<Upward>(y, x).to_bits(),
            atan2f_with::<Downward>(y, x).to_bits(),
            atan2f_with::<TowardZero>(y, x).to_bits(),
        ]
    }

    /// The results of MPFR (tests/mpfr/bivariate32.c) in each mode: the diagonals, the axes, the
    /// quadrants, a tiny ratio (the C's tiny branch), the least normal and subnormal results.
    #[test]
    fn the_results_in_each_mode_are_the_correctly_rounded_ones() {
        let cases: [(u32, u32, [u32; 4]); 16] = [
            (
                0x3f80_0000,
                0x3f80_0000,
                [0x3f49_0fdb, 0x3f49_0fdb, 0x3f49_0fda, 0x3f49_0fda],
            ),
            (
                0x3f80_0000,
                0xbf80_0000,
                [0x4016_cbe4, 0x4016_cbe4, 0x4016_cbe3, 0x4016_cbe3],
            ),
            (
                0xbf80_0000,
                0x3f80_0000,
                [0xbf49_0fdb, 0xbf49_0fda, 0xbf49_0fdb, 0xbf49_0fda],
            ),
            (
                0x4000_0000,
                0x3f80_0000,
                [0x3f8d_b70d, 0x3f8d_b70d, 0x3f8d_b70c, 0x3f8d_b70c],
            ),
            (
                0x3f80_0000,
                0x4000_0000,
                [0x3eed_6338, 0x3eed_6339, 0x3eed_6338, 0x3eed_6338],
            ),
            (1, 0x3f80_0000, [1, 1, 0, 0]),
            (
                0x0080_0000,
                0x3f80_0000,
                [0x0080_0000, 0x0080_0000, 0x007f_ffff, 0x007f_ffff],
            ),
            (
                0x8080_0000,
                0x3f80_0000,
                [0x8080_0000, 0x807f_ffff, 0x8080_0000, 0x807f_ffff],
            ),
            (
                0,
                0x8000_0000,
                [0x4049_0fdb, 0x4049_0fdb, 0x4049_0fda, 0x4049_0fda],
            ),
            (
                0x8000_0000,
                0x8000_0000,
                [0xc049_0fdb, 0xc049_0fda, 0xc049_0fdb, 0xc049_0fda],
            ),
            (
                0x3f80_0000,
                0,
                [0x3fc9_0fdb, 0x3fc9_0fdb, 0x3fc9_0fda, 0x3fc9_0fda],
            ),
            (
                0x7f80_0000,
                0x7f80_0000,
                [0x3f49_0fdb, 0x3f49_0fdb, 0x3f49_0fda, 0x3f49_0fda],
            ),
            (
                0x7f80_0000,
                0xff80_0000,
                [0x4016_cbe4, 0x4016_cbe4, 0x4016_cbe3, 0x4016_cbe3],
            ),
            (
                0x3f80_0000,
                0xff80_0000,
                [0x4049_0fdb, 0x4049_0fdb, 0x4049_0fda, 0x4049_0fda],
            ),
            (
                0x3400_0000,
                0x3f80_0000,
                [0x3400_0000, 0x3400_0000, 0x33ff_ffff, 0x33ff_ffff],
            ),
            (
                0x3f80_0000,
                0x4b80_0000,
                [0x3380_0000, 0x3380_0000, 0x337f_ffff, 0x337f_ffff],
            ),
        ];
        for (y, x, want) in cases {
            assert_eq!(in_each_mode(y, x), want, "atan2f({y:#010x}, {x:#010x})");
        }
        assert_eq!(atan2f(1.0, 1.0).to_bits(), 0x3f49_0fdb);
    }

    #[test]
    fn the_zeros_the_infinities_and_the_nans_follow_the_rules() {
        // Exact zeros of either sign, and a finite y over +inf.
        for (y, x, want) in [
            (0u32, 0u32, 0u32),
            (0x8000_0000, 0, 0x8000_0000),
            (0, 0x4040_0000, 0),
            (0x8000_0000, 0x4040_0000, 0x8000_0000),
            (0x4040_0000, 0x7f80_0000, 0),
            (0xc040_0000, 0x7f80_0000, 0x8000_0000),
            // A NaN comes back quieted, a signaling NaN before a quiet one, else the first (y).
            (0x7f80_0001, 0x3f80_0000, 0x7fc0_0001),
            (0x3f80_0000, 0xff80_0002, 0xffc0_0002),
            (0x7fc0_0003, 0x7f80_0004, 0x7fc0_0004),
            (0x7fc0_0003, 0xffc0_0004, 0x7fc0_0003),
            (0xffc0_0005, 0x7fc0_0006, 0xffc0_0005),
        ] {
            assert_eq!(
                atan2f(f32::from_bits(y), f32::from_bits(x)).to_bits(),
                want,
                "atan2f({y:#010x}, {x:#010x})"
            );
        }
    }

    #[test]
    fn the_flags_are_the_ones_ieee_754_requires() {
        let flags = |y: u32, x: u32| {
            let (y, x) = (f32::from_bits(y), f32::from_bits(x));
            [
                atan2f_status::<Nearest>(y, x).1,
                atan2f_status::<Upward>(y, x).1,
                atan2f_status::<Downward>(y, x).1,
                atan2f_status::<TowardZero>(y, x).1,
            ]
        };
        let (inexact, tiny) = (Status::INEXACT, Status::UNDERFLOW | Status::INEXACT);
        assert_eq!(flags(0, 0), [Status::NONE; 4]);
        assert_eq!(flags(0x3f80_0000, 0x7f80_0000), [Status::NONE; 4]);
        assert_eq!(flags(0, 0x8000_0000), [inexact; 4]);
        assert_eq!(flags(0x3f80_0000, 0x3f80_0000), [inexact; 4]);
        assert_eq!(flags(1, 0x3f80_0000), [tiny; 4]);
        // The least normal: tiny only where the result is the float below it.
        assert_eq!(
            flags(0x0080_0000, 0x3f80_0000),
            [inexact, inexact, tiny, tiny]
        );
        assert_eq!(
            flags(0x8080_0000, 0x3f80_0000),
            [inexact, tiny, inexact, tiny]
        );
        assert_eq!(flags(0x7f80_0001, 0x3f80_0000), [Status::INVALID; 4]);
        assert_eq!(flags(0x7fc0_0000, 0x3f80_0000), [Status::NONE; 4]);
    }
}
