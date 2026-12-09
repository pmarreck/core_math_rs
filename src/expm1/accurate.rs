// Correctly rounded e^x-1 function for binary64 values.
//
// Copyright (c) 2024 Alexei Sibidanov.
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
// ExNative translated this file into Rust from src/binary64/expm1/expm1.c of CORE-MATH at the pinned revision 4531625f19bbc37c122cb3a6d3084c00db98a70a.
// Source map: `mulddd`, `opolydd` and `opolyddd` are lines 101-105, 107-116 and 118-127; `as_expm1_database` is lines 158-181; `as_expm1_accurate` is lines 288-359, its branch for |x| < 0.25 (lines 290-322) in `small_double_double` and `emulated_small`, and its branch for |x| >= 0.25 (lines 323-358) in `large_double_double` and `emulated_large`.

//! The accurate path of `cr_expm1` (`as_expm1_accurate` of CORE-MATH).

use super::tables::{T0, T1};
use crate::b;
use crate::exp_family::{as_ldexp, fastsum, fasttwosum, muldd};
use crate::fma::fma;
use crate::rounding::{Nearest, Rounding, RoundingMode, round_product, round_sum, round_tail};

/// `mulddd` of CORE-MATH: the product of a double-double and a double.
#[inline(always)]
fn mulddd<R: Rounding>(xh: f64, xl: f64, c: f64) -> (f64, f64) {
    let h = round_product::<R>(c, xh);
    (h, round_sum::<R>(round_product::<R>(c, xl), fma(c, xh, -h)))
}

/// `opolydd` of CORE-MATH: a double-double polynomial in a double-double
/// argument.
#[inline(always)]
fn opolydd<R: Rounding>(xh: f64, xl: f64, c: &[[f64; 2]]) -> (f64, f64) {
    let mut i = c.len() - 1;
    let mut ch = c[i][0];
    let mut cl = c[i][1];
    while i > 0 {
        i -= 1;
        (ch, cl) = muldd::<R>(xh, xl, ch, cl);
        (ch, cl) = fastsum::<R>(c[i][0], c[i][1], ch, cl);
    }
    (ch, cl)
}

/// `opolyddd` of CORE-MATH: a double-double polynomial in a double, whose
/// highest coefficient has the extra low part `l`.
#[inline(always)]
fn opolyddd<R: Rounding>(x: f64, c: &[[f64; 2]], l: f64) -> (f64, f64) {
    let mut i = c.len() - 1;
    let (mut ch, l) = fasttwosum::<R>(c[i][0], l);
    let mut cl = round_sum::<R>(c[i][1], l);
    while i > 0 {
        i -= 1;
        (ch, cl) = mulddd::<R>(ch, cl, x);
        (ch, cl) = fastsum::<R>(c[i][0], c[i][1], ch, cl);
    }
    (ch, cl)
}

/// The arguments whose result the double-double does not round correctly, by their bits.
// BEGIN GENERATED DB from expm1/expm1.c db (tools/tables)
pub(super) const DB: [u64; 38] = [
    0x3fbe923c188ea79b,
    0x3fd1a0408712e00a,
    0x3fd1c38132777b26,
    0x3fd27f4980d511ff,
    0x3fd8172a0e02f90e,
    0x3fd8bbe2fb45c151,
    0x3fdbcab27d05abde,
    0x3fe005ae04256bab,
    0x3feaccfbe46b4ef0,
    0x3fed086543694c5a,
    0x401273c188aa7b14,
    0x40183d4bcdebb3f4,
    0x40308f51434652c3,
    0x4031d5c2daebe367,
    0x403c44ce0d716a1a,
    0x4042ee70220fb1c5,
    0x40489d56a0c38e6f,
    0x4057a60ee15e3e9d,
    0x4061f0da93354198,
    0x40654cd1fea7663a,
    0x406556c678d5e976,
    0x4072da9e5e6af0b0,
    0x4079e7b643238a14,
    0x407d6479eba7c971,
    0x4080bc04af1b09f5,
    0xbfbab86cb1743b75,
    0xbfd119aae6072d39,
    0xbfd175693a03b590,
    0xbfd474d4de7c14bb,
    0xbfd789d025948efa,
    0xbfd82b5dfaf59b4c,
    0xbfd9d871e078ebce,
    0xbfe1397add4538ac,
    0xbfe22e24fa3d5cf9,
    0xbfedc2b5df1f7d3d,
    0xbff0a54d87783d6f,
    0xbff2a9cad9998262,
    0xbffe42a2abb1bf0f,
];
// END GENERATED DB

/// Two bits for each entry of `DB`: the last bits of the corrected result.
// BEGIN GENERATED S2 from expm1/expm1.c s2 (tools/tables)
pub(super) const S2: [u64; 2] = [0x76f58b0d65bd5553, 0x0000000000000c06];
// END GENERATED S2

/// `as_expm1_database` of CORE-MATH: the arguments whose result the
/// double-double of the accurate path does not round correctly, by the bits
/// of the argument, with the correction to the last bits of `f`.
fn as_expm1_database<R: Rounding>(x: f64, f: f64) -> f64 {
    let ix = x.to_bits();
    let (mut a, mut hi) = (0i32, DB.len() as i32 - 1);
    let mut m = (a + hi) / 2;
    while a <= hi {
        if DB[m as usize] < ix {
            a = m + 1;
        } else if DB[m as usize] == ix {
            const S: u64 = 0x300e81651c;
            let jf = f.to_bits();
            let dr =
                f64::from_bits(((S >> m) << 63) | ((((jf >> 52) & 0x7ff).wrapping_sub(54)) << 52));
            let t = (S2[(m >> 5) as usize] >> ((m << 1) & 63)) & 3;
            for k in -1i64..=1 {
                let r = jf.wrapping_add_signed(k);
                if r & 3 == t {
                    return round_sum::<R>(f64::from_bits(r), dr);
                }
            }
            break;
        } else {
            hi = m - 1;
        }
        m = (a + hi) >> 1;
    }
    f
}

/// The accurate path in round-to-nearest.
pub(super) fn as_expm1_accurate(x: f64) -> f64 {
    accurate_in::<Nearest>(x)
}

/// `as_expm1_accurate` for the other rounding modes: a function of its own,
/// so that the round-to-nearest one stays as it was.
#[inline(never)]
pub(super) fn as_expm1_accurate_with<R: Rounding>(x: f64) -> f64 {
    accurate_in::<R>(x)
}

/// The bits of a double without its sign and exponent.
const MANTISSA: u64 = !0u64 >> 12;

/// 0.25, as the bits of |x|.
const QUARTER: u64 = 0x3fd0000000000000;

/// The body of both, with the rounding mode `R`.
///
/// In a directed mode the double-double of the C's accurate path is first
/// computed in round-to-nearest arithmetic, and rounded in the mode when its
/// tail is far enough from zero for the sign (which side of the double the
/// exact value is on) to be certain: [`staged_small`] and [`staged_large`], as
/// `exp`'s. The rest takes the emulation.
#[inline(always)]
fn accurate_in<R: Rounding>(x: f64) -> f64 {
    let small = x.to_bits() & (!0u64 >> 1) < QUARTER;
    if small {
        if R::MODE != RoundingMode::Nearest
            && let Some(r) = staged_small::<R>(x)
        {
            return r;
        }
        emulated_small::<R>(x)
    } else {
        if R::MODE != RoundingMode::Nearest
            && let Some(r) = staged_large::<R>(x)
        {
            return r;
        }
        emulated_large::<R>(x)
    }
}

/// The bound, relative to the rounded sum, under which the tail of the
/// accurate double-double, in round-to-nearest arithmetic, does not tell the
/// side of a double that the exact result is on: 2^-84 (see `exp`).
const TAIL: f64 = b(0x3ab0000000000000);

/// The accurate path of the C for |x| < 0.25 in round-to-nearest arithmetic,
/// rounded in the mode `R` by the sign of the tail, or `None` where the tail
/// is within [`TAIL`] of zero (or a power of two, or zero, the C's cases of
/// a result that may be an exact tie).
#[inline(always)]
fn staged_small<R: Rounding>(x: f64) -> Option<f64> {
    let (v0, v1, _) = small_double_double::<Nearest>(x);
    if v1.to_bits() & MANTISSA == 0 {
        return None;
    }
    let (s, e) = fasttwosum::<Nearest>(v0, v1);
    round_tail::<R>(s, e, TAIL * s.abs())
}

/// The accurate path of the C for |x| >= 0.25 in round-to-nearest
/// arithmetic, rounded in the mode `R` by the sign of the tail, or `None`
/// where the tail is within [`TAIL`] (relative) of zero.
#[inline(always)]
fn staged_large<R: Rounding>(x: f64) -> Option<f64> {
    let (fh, fl, ie) = large_double_double::<Nearest>(x);
    let (s, e) = fasttwosum::<Nearest>(fh, fl);
    round_tail::<R>(s, e, TAIL * s.abs()).map(|r| as_ldexp(r, ie))
}

/// The C's accurate path for |x| < 0.25 with every operation rounded in the
/// mode `R`, as the C's are under `fesetround`.
#[inline(always)]
fn emulated_small<R: Rounding>(x: f64) -> f64 {
    let (v0, mut v1, v2) = small_double_double::<R>(x);
    let mut ix = v1.to_bits();
    if ix & MANTISSA == 0 {
        if ix << 1 == 0 {
            return as_expm1_database::<R>(x, v0);
        }
        let d = ((((ix as i64) >> 63) ^ ((v2.to_bits() as i64) >> 63)) as u64) << 1;
        ix = ix.wrapping_add(d.wrapping_add(1));
        v1 = f64::from_bits(ix);
    }
    round_sum::<R>(v0, v1)
}

/// The C's accurate path for |x| >= 0.25 with every operation rounded in the
/// mode `R`.
#[inline(always)]
fn emulated_large<R: Rounding>(x: f64) -> f64 {
    let (fh, fl, ie) = large_double_double::<R>(x);
    let (mut fh, fl) = fasttwosum::<R>(fh, fl);
    let d = fl.to_bits().wrapping_add(8) & MANTISSA;
    if d <= 8 {
        fh = as_expm1_database::<R>(x, fh);
    }
    as_ldexp(fh, ie)
}

/// The three-term expansion `v0 + v1 + v2` of e^x - 1 for 2^-53 <= |x| < 0.25
/// that the C's accurate path ends with.
#[inline(always)]
fn small_double_double<R: Rounding>(x: f64) -> (f64, f64, f64) {
    // BEGIN GENERATED CL from expm1/expm1.c cl (tools/tables)
    const CL: [f64; 6] = [
        b(0x3da93974a8ca5354),
        b(0x3d6ae7f3e71e4908),
        b(0x3d2ae7f357341648),
        b(0x3ce952c7f96664cb),
        b(0x3ca686f8ce633aae),
        b(0x3c62f49b2fbfb5b6),
    ];
    // END GENERATED CL
    // BEGIN GENERATED CH_SMALL from expm1/expm1.c ch (tools/tables)
    const CH_SMALL: [[f64; 2]; 11] = [
        [b(0x3fc5555555555555), b(0x3c65555555555554)],
        [b(0x3fa5555555555555), b(0x3c45555555555123)],
        [b(0x3f81111111111111), b(0x3c01111111118167)],
        [b(0x3f56c16c16c16c17), b(0xbbef49f49e220cea)],
        [b(0x3f2a01a01a01a01a), b(0x3b6a019eff6f919c)],
        [b(0x3efa01a01a01a01a), b(0x3b39fcff48a75b41)],
        [b(0x3ec71de3a556c734), b(0xbb6c14f73758cd7f)],
        [b(0x3e927e4fb7789f5c), b(0x3b3dfce97931018f)],
        [b(0x3e5ae64567f544e3), b(0x3afc513da9e4c9c5)],
        [b(0x3e21eed8eff8d831), b(0x3acca00af84f2b60)],
        [b(0x3de6124613a86e8f), b(0x3a8f27ac6000898f)],
    ];
    // END GENERATED CH_SMALL
    let p = |k: usize, rest: f64| round_sum::<R>(CL[k], round_product::<R>(x, rest));
    let inner = p(0, p(1, p(2, p(3, p(4, CL[5])))));
    let fl = round_product::<R>(x, inner);
    let (fh, fl) = opolyddd::<R>(x, &CH_SMALL, fl);
    let (fh, fl) = mulddd::<R>(fh, fl, x);
    let (fh, fl) = mulddd::<R>(fh, fl, x);
    let (fh, fl) = mulddd::<R>(fh, fl, x);
    let hx = 0.5 * x;
    let x2h = round_product::<R>(x, hx);
    let x2l = fma(x, hx, -x2h);
    let (fh, fl) = fastsum::<R>(x2h, x2l, fh, fl);
    let (v0, v2) = fasttwosum::<R>(x, fh);
    let (v1, v2) = fasttwosum::<R>(v2, fl);
    let (v0, v1) = fasttwosum::<R>(v0, v1);
    let (v1, v2) = fasttwosum::<R>(v1, v2);
    (v0, v1, v2)
}

/// The double-double of the C's accurate path for |x| >= 0.25 before its
/// final sum: `fh + fl` approximates (e^x - 1) / 2^`ie`; `ie` is returned.
#[inline(always)]
fn large_double_double<R: Rounding>(x: f64) -> (f64, f64, i64) {
    // BEGIN GENERATED CH_LARGE from expm1/expm1.c ch (tools/tables)
    const CH_LARGE: [[f64; 2]; 7] = [
        [b(0x3ff0000000000000), b(0x0000000000000000)],
        [b(0x3fe0000000000000), b(0x39c712f72ecec2cf)],
        [b(0x3fc5555555555555), b(0x3c65555555554d07)],
        [b(0x3fa5555555555555), b(0x3c455194d28275da)],
        [b(0x3f81111111111111), b(0x3c012faa0e1c0f7b)],
        [b(0x3f56c16c16da6973), b(0xbbf4ba45ab25d2a3)],
        [b(0x3f2a01a019eb7f31), b(0xbbc9091d845ecd36)],
    ];
    // END GENERATED CH_LARGE
    const S: f64 = b(0x40b71547652b82fe); // 2^12 / ln(2)
    let t = crate::round_ties_even(round_product::<R>(x, S));
    let jt = t as i64;
    let i0 = ((jt >> 6) & 0x3f) as usize;
    let i1 = (jt & 0x3f) as usize;
    let ie = jt >> 12;
    let t0h = T0[i0][1];
    let t0l = T0[i0][0];
    let t1h = T1[i1][1];
    let t1l = T1[i1][0];
    let (th, tl) = muldd::<R>(t0h, t0l, t1h, t1l);
    const L2H: f64 = b(0x3f262e42ff000000);
    const L2L: f64 = b(0x3d0718432a1b0e26);
    const L2LL: f64 = b(0x3999ff0342542fc3);
    // l2h*t is exact (|t| < 2^23, l2h has 29 bits)
    let dx = round_sum::<R>(x, -(L2H * t));
    let dxl = round_product::<R>(L2L, t);
    // fma(l2l, t, -dxl) is the error of the product dxl, exact in every mode.
    let dxll = round_sum::<R>(round_product::<R>(L2LL, t), fma(L2L, t, -dxl));
    let dxh = round_sum::<R>(dx, dxl);
    let dxl = round_sum::<R>(round_sum::<R>(round_sum::<R>(dx, -dxh), dxl), dxll);
    let (fh, fl) = opolydd::<R>(dxh, dxl, &CH_LARGE);
    let (fh, fl) = muldd::<R>(dxh, dxl, fh, fl);
    let (fh, fl) = muldd::<R>(fh, fl, th, tl);
    let (fh, fl) = fastsum::<R>(th, tl, fh, fl);
    // off = -2^-ie, so that fh + off is 2^-ie (e^x - 1)
    let off = f64::from_bits(((2048 + 1023 - ie) as u64) << 52);
    let (fh, e) = if ie < 53 {
        fasttwosum::<R>(off, fh)
    } else if ie < 104 {
        fasttwosum::<R>(fh, off)
    } else {
        (fh, 0.0)
    };
    (fh, round_sum::<R>(fl, e), ie)
}

#[cfg(test)]
mod tests;
