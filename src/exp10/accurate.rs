// Correctly rounded 10^x exponential function for binary64 values.
//
// Copyright (c) 2023-2026 Alexei Sibidanov <sibid@uvic.ca>.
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
// ExNative translated this file into Rust from src/binary64/exp10/exp10.c of CORE-MATH at the pinned revision 4531625f19bbc37c122cb3a6d3084c00db98a70a.
// Source map: `opolydd` is lines 102-113; `as_exp10_database` is lines 153-190; `as_exp10_accurate` is lines 262-308, with its double-double (up to the branch on the range of `x`) in `double_double`, the normal branch in `emulated_in` and the part of it that the staged path shares in `normal_sum`.

//! The accurate path of `cr_exp10` (`as_exp10_accurate` of CORE-MATH).

use super::tables::{T0, T1};
use crate::b;
use crate::exp_family::{as_ldexp, as_todenormal, fastsum, fasttwosum, muldd};
use crate::fma::fma;
use crate::rounding::{Nearest, Rounding, RoundingMode, round_product, round_sum, round_tail};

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
        let th = round_sum::<R>(ch, c[i][0]);
        let tl = round_sum::<R>(round_sum::<R>(c[i][0], -th), ch);
        ch = th;
        cl = round_sum::<R>(cl, round_sum::<R>(tl, c[i][1]));
    }
    (ch, cl)
}

/// The arguments whose result the double-double does not round correctly, by their bits.
// BEGIN GENERATED DB from exp10/exp10.c db (tools/tables)
pub(super) const DB: [u64; 49] = [
    0x3f4821e0f2afb970,
    0x3f57c3ddd23ac8ca,
    0x3f5a2d7c1699e82d,
    0x3f7ec65645edc394,
    0x3f890d7373b3a546,
    0x3f97e3c84f2cb9b5,
    0x3fa25765968ecd68,
    0x3fa9aa6fd4d21a47,
    0x3fae7b525705edef,
    0x3fd12e02aa997af2,
    0x3fdc414aa8bd83b1,
    0x3fdd7d271ab4eeb4,
    0x3fe1fe5f30572361,
    0x3fe522c9f19cc202,
    0x3ff1daf94cf0bd01,
    0x3ff75f49c6ad3bad,
    0x3ffa3c782d4f54fc,
    0x3ffcc30b915ec8c4,
    0x400ee9674267e65f,
    0x4012d5494eb1dd13,
    0x40389063309f3004,
    0x4052a59b82b6fc5e,
    0x406cde37694f4d10,
    0xbf045ddb10382e3f,
    0xbf0485426a688467,
    0xbf06506061aae6f7,
    0xbf0898a8c3990624,
    0xbf117362e953393b,
    0xbf1e40231e216cad,
    0xbf27a7f33cc3fd0b,
    0xbf363df14c04ab23,
    0xbf3a1b18d3a28957,
    0xbf3e12494018e44c,
    0xbf44c7a2be09b10e,
    0xbf4de686910f4f52,
    0xbf5ebb11d32c9493,
    0xbf7f6f96f005fd47,
    0xbf8b44e17164ce91,
    0xbf93b95082297ea7,
    0xbf95b25114a07a72,
    0xbfba9cf11e5adbc5,
    0xbfcc360cdde773f7,
    0xbfd56ff305822f26,
    0xbfdc03419f51b93e,
    0xbfe1416c72a588a6,
    0xbfed18176754aac7,
    0xc01aa5575135e2d3,
    0xc034cd4af2fca2b4,
    0xc05da5b10d8689fd,
];
// END GENERATED DB

/// Two bits for each entry of `DB`: the last bits of the corrected result.
// BEGIN GENERATED S2 from exp10/exp10.c s2 (tools/tables)
pub(super) const S2: [u64; 2] = [0x7eb37ef5ac3fe7c6, 0x00000003781b19e1];
// END GENERATED S2

/// `as_exp10_database` of CORE-MATH: the arguments whose result the
/// double-double of the accurate path does not round correctly, by the bits
/// of the argument, with the correction to the last bits of `f`.
fn as_exp10_database<R: Rounding>(x: f64, f: f64) -> f64 {
    let ix = x.to_bits();
    let (mut a, mut hi) = (0i32, DB.len() as i32 - 1);
    let mut m = (a + hi) / 2;
    while a <= hi {
        let t = DB[m as usize];
        if t < ix {
            a = m + 1;
        } else if t == ix {
            const S: u64 = 371470981966157;
            let d = f64::from_bits(((S >> m) & 1) << 63 | 0x3c90000000000000);
            let p = (S2[(m >> 5) as usize] >> (2 * (m & 31))) & 3;
            let jf = f.to_bits();
            for k in -1i64..=1 {
                let r = jf.wrapping_add_signed(k);
                if r & 3 == p {
                    return round_sum::<R>(f64::from_bits(r), d);
                }
            }
            // The C loops forever here; the table has a candidate for each entry.
            return f;
        } else {
            hi = m - 1;
        }
        m = (a + hi) / 2;
    }
    f
}

/// The accurate path in round-to-nearest.
pub(super) fn as_exp10_accurate(x: f64) -> f64 {
    accurate_in::<Nearest>(x)
}

/// `as_exp10_accurate` for the other rounding modes: a function of its own,
/// so that the round-to-nearest one stays as it was.
#[inline(never)]
pub(super) fn as_exp10_accurate_with<R: Rounding>(x: f64) -> f64 {
    accurate_in::<R>(x)
}

/// The bits of -0x1.33a7146f72a42p+8 (the C's `ix.u < 0xc0733a7146f72a42`
/// is `x` above it, with the positive `x`): where 10^x is a normal double.
const NORMAL: u64 = 0xc0733a7146f72a42;

/// The bits of a double without its sign and exponent.
const MANTISSA: u64 = !0u64 >> 12;

/// The body of both, with the rounding mode `R`.
///
/// In a directed mode the double-double of the C's accurate path is first
/// computed in round-to-nearest arithmetic, and rounded in the mode when its
/// tail is far enough from zero for the sign (which side of the double the
/// exact value is on) to be certain: [`staged`], as `exp`'s. The rest takes
/// the emulation.
#[inline(always)]
fn accurate_in<R: Rounding>(x: f64) -> f64 {
    if R::MODE != RoundingMode::Nearest
        && x.to_bits() < NORMAL
        && let Some(r) = staged::<R>(x)
    {
        return r;
    }
    emulated_in::<R>(x)
}

/// The bound under which the tail of the accurate double-double, in
/// round-to-nearest arithmetic, does not tell the side of a double that
/// 10^x is on: 2^-84 (see `exp`).
const TAIL: f64 = b(0x3ab0000000000000);

/// The accurate path of the C in round-to-nearest arithmetic, rounded in the
/// mode `R` by the sign of the tail (the exact error of `fh + fl`), or `None`
/// where the tail is within [`TAIL`] of zero, or where `jt` is a multiple of
/// 4096 (the C ends that branch with one sum that drops a term, which the
/// sign of a tail does not capture). For a result that is a normal double.
#[inline(always)]
fn staged<R: Rounding>(x: f64) -> Option<f64> {
    let (th, tl, fh, fl, jt) = double_double::<Nearest>(x);
    if jt & 0xfff == 0 {
        return None;
    }
    let (fh, fl) = muldd::<Nearest>(fh, fl, th, tl);
    let (fh, fl) = fastsum::<Nearest>(th, tl, fh, fl);
    let (s, e) = fasttwosum::<Nearest>(fh, fl);
    round_tail::<R>(s, e, TAIL).map(|r| as_ldexp(r, jt >> 12))
}

/// The C's accurate path with every operation rounded in the mode `R`, as the
/// C's are under `fesetround`.
#[inline(always)]
fn emulated_in<R: Rounding>(x: f64) -> f64 {
    let ix = x.to_bits();
    let (th, tl, fh, fl, jt) = double_double::<R>(x);
    let ie = jt >> 12;
    if ix < NORMAL {
        let fh = if jt & 0xfff == 0 {
            // 10^x is within 2^-13 of a power of two (only 1 here, th = 1)
            let (fh, fl) = fasttwosum::<R>(fh, fl);
            let (th, fh) = fasttwosum::<R>(th, fh);
            let (fh, fl) = fasttwosum::<R>(fh, fl);
            let mut ix = fh.to_bits();
            if ix << 12 == 0 {
                let sfh = ((ix as i64) >> 63) ^ ((fl.to_bits() as i64) >> 63);
                ix = ix.wrapping_add(((1i64 << 51) ^ sfh) as u64);
            }
            round_sum::<R>(th, f64::from_bits(ix))
        } else {
            let (fh, fl) = muldd::<R>(fh, fl, th, tl);
            let (fh, fl) = fastsum::<R>(th, tl, fh, fl);
            let (fh, e) = fasttwosum::<R>(fh, fl);
            let ix = e.to_bits();
            // check that ix is near to 0, 1/2 or 1 ulp
            if (ix.wrapping_add(4) & MANTISSA) <= 4 || ((ix >> 52) & 0x7ff) < 918 {
                as_exp10_database::<R>(x, fh)
            } else {
                fh
            }
        };
        as_ldexp(fh, ie)
    } else {
        let (fh, fl) = muldd::<R>(fh, fl, th, tl);
        let (fh, fl) = fastsum::<R>(th, tl, fh, fl);
        let (fh, tl) = fasttwosum::<R>(f64::from_bits(((1 - ie) as u64) << 52), fh);
        let fl = round_sum::<R>(fl, tl);
        as_todenormal(round_sum::<R>(fh, fl))
    }
}

/// The double-double of the C's accurate path before its last branch:
/// `th + tl` is 2^(jt/4096) (a table product) and `fh + fl` is the
/// polynomial of the reduced argument; `jt` is returned for `ie` and the
/// branch.
#[inline(always)]
fn double_double<R: Rounding>(x: f64) -> (f64, f64, f64, f64, i64) {
    // BEGIN GENERATED C from exp10/exp10.c c (tools/tables)
    const C: [[f64; 2]; 6] = [
        [b(0x40026bb1bbb55516), b(0xbcaf48ad494ea102)],
        [b(0x40053524c73cea69), b(0xbcae2bfab318d399)],
        [b(0x4000470591de2ca4), b(0x3ca81f50779e162b)],
        [b(0x3ff2bd7609fd98c4), b(0x3c931a5cc5d3d313)],
        [b(0x3fe1429ffd336aa3), b(0x3c8910de8c68a0c2)],
        [b(0x3fca7ed7086882b4), b(0xbc605e703d496537)],
    ];
    // END GENERATED C
    const S: f64 = b(0x40ca934f0979a371);
    let t = crate::round_ties_even(round_product::<R>(S, x));
    let jt = t as i64;
    let i1 = (jt & 0x3f) as usize;
    let i0 = ((jt >> 6) & 0x3f) as usize;
    let t0h = T0[i0][1];
    let t0l = T0[i0][0];
    let t1h = T1[i1][1];
    let t1l = T1[i1][0];
    let (th, tl) = muldd::<R>(t0h, t0l, t1h, t1l);
    const L0: f64 = b(0x3f13441350800000);
    const L1: f64 = b(0xbd1f79fef311f12b);
    const L2: f64 = b(0xb9aac0b7c917826b);
    // l0*t is exact (|t| < 2^23, l0 has 30 bits)
    let dx = round_sum::<R>(x, -(L0 * t));
    let dxl = round_product::<R>(L1, t);
    // fma(l1, t, -dxl) is the error of the product dxl, exact in every mode.
    let dxll = round_sum::<R>(round_product::<R>(L2, t), fma(L1, t, -dxl));
    let dxh = round_sum::<R>(dx, dxl);
    let dxl = round_sum::<R>(round_sum::<R>(round_sum::<R>(dx, -dxh), dxl), dxll);
    let (fh, fl) = opolydd::<R>(dxh, dxl, &C);
    let (fh, fl) = muldd::<R>(dxh, dxl, fh, fl);
    (th, tl, fh, fl, jt)
}

#[cfg(test)]
mod tests;
