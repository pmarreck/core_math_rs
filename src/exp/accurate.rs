// Correctly rounded exponential function for binary64 values.
//
// Copyright (c) 2022-2026 Alexei Sibidanov <sibid@uvic.ca>.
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
// ExNative translated this file into Rust from src/binary64/exp/exp.c of CORE-MATH at the pinned revision 4531625f19bbc37c122cb3a6d3084c00db98a70a.

//! The accurate path of `cr_exp` (`as_exp_accurate` of CORE-MATH).

use super::tables::{T0, T1};
use super::{as_ldexp, as_todenormal, fastsum, fasttwosum, muldd, opolydd};
use crate::b;
use crate::fma::fma;
use crate::rounding::{Nearest, Rounding, RoundingMode, round_product, round_sum, round_tail};

/// List of exceptional cases for which the accurate path does not yield
/// the correctly-rounded value for at least one rounding mode.
/// This list is sorted by increasing first values.
/// Warning: the values will be multiplied by 2^ie afterwards.
// BEGIN GENERATED DB from exp/exp.c db (tools/tables)
pub(super) const DB: [[f64; 3]; 21] = [
    [
        b(0xc038f80e06f3a04c),
        b(0x3fff80aafa92b498),
        b(0xb95191595b7e88ed),
    ],
    [
        b(0xc01daf3afee51991),
        b(0x3ff39c6240f78d70),
        b(0xb962b74a3833bf10),
    ],
    [
        b(0xbfd07e05e6e03b83),
        b(0x3ff8bb0d03b36f1c),
        b(0x3c9ffffffffffffe),
    ],
    [
        b(0xbfbdaf693d64fada),
        b(0x3ffc7f14af0a08eb),
        b(0xb932aa7e4ef70195),
    ],
    [
        b(0xbfba8f783d749a8f),
        b(0x3ffcd8abd4de5c33),
        b(0x3c9fffffffffffff),
    ],
    [
        b(0xbf940a990279c2c0),
        b(0x3fff613a44b93cdc),
        b(0x3c9ffffffffffffd),
    ],
    [
        b(0xbf2a2fefefd580df),
        b(0x3ffffe5d0bb7eabf),
        b(0x39081905a57d6a44),
    ],
    [
        b(0xbf1664716b68a409),
        b(0x3fffff4cde6a0bfb),
        b(0xbc9fffffffffffff),
    ],
    [
        b(0xbe30401ae48409b5),
        b(0x3feffffffdf7fca3),
        b(0x3c8fffffffffffff),
    ],
    [
        b(0xbe1ff171507f8ba5),
        b(0x3fefffffff007475),
        b(0x3c8fffffffffffff),
    ],
    [
        b(0xbe185e60704a3a9c),
        b(0x3fefffffff3d0cfd),
        b(0xbc8fffffffffffff),
    ],
    [
        b(0xbe04bd46601ae1ef),
        b(0x3fefffffffad0ae7),
        b(0xbc8fffffffffffff),
    ],
    [
        b(0x3ca0000000000000),
        b(0x3ff0000000000001),
        b(0xbc9fffffffffffff),
    ],
    [
        b(0x3dbffff7fffe0001),
        b(0x3ff000000001ffff),
        b(0x3c9fffffffffffff),
    ],
    [
        b(0x3dd8cd99fffb319c),
        b(0x3ff0000000063367),
        b(0xbc9fffffffffffff),
    ],
    [
        b(0x3e0413f33fe6ce07),
        b(0x3ff00000002827e7),
        b(0xbc9fffffffffffff),
    ],
    [
        b(0x3e1f8e165f8388f7),
        b(0x3ff00000007e3859),
        b(0x3c9fffffffffffff),
    ],
    [
        b(0x3eb282aae3169ee7),
        b(0x3ff00001282ab8e7),
        b(0xbc9fffffffffffff),
    ],
    [
        b(0x3ebe5ba92aa9b1ef),
        b(0x3ff00001e5baaf77),
        b(0x3c9ffffffffffffe),
    ],
    [
        b(0x3f76a4d1af9cc989),
        b(0x3ff016b4df3299d7),
        b(0x3c9ffffffffffffe),
    ],
    [
        b(0x3ffaca7ae8da5a7b),
        b(0x3ff557d4acd7e557),
        b(0xbc9fffffffffffff),
    ],
];
// END GENERATED DB

/// `as_exp_database` of CORE-MATH.
fn as_exp_database<R: Rounding>(x: f64, f: f64) -> f64 {
    let mut lo = 0;
    let mut hi = DB.len();
    // binary search with invariant db[a][0] <= x < db[b][0]
    while lo + 1 < hi {
        let m = (lo + hi) / 2;
        if x < DB[m][0] {
            hi = m;
        } else {
            lo = m;
        }
    }
    // we have a+1=b thus db[a][0] <= x < db[a+1][0]
    if x == DB[lo][0] {
        return round_sum::<R>(DB[lo][1], DB[lo][2]);
    }
    f
}

/// Assumes |x| > 2^-54 since the case |x| <= 0x1p-54 is treated directly at
/// the beginning of `exp`.
pub(super) fn as_exp_accurate(x: f64) -> f64 {
    accurate_in::<Nearest>(x)
}

/// `as_exp_accurate` for the other rounding modes: a function of its own, so
/// that the round-to-nearest one stays as it was.
#[inline(never)]
pub(super) fn as_exp_accurate_with<R: Rounding>(x: f64) -> f64 {
    accurate_in::<R>(x)
}

/// The body of both, with the rounding mode `R`.
///
/// In a directed mode the double-double of the C's accurate path is first
/// computed in round-to-nearest arithmetic, 30 times faster than the C's
/// operations emulated one by one, and rounded in the mode when its tail is
/// far enough from zero for the sign (which side of the double the exact
/// value is on) to be certain: [`staged`]. The rest, which is where `exp(x)`
/// is within 2^-84 of a double (about 2^-31 of the arguments, among them the
/// hardest cases of CORE-MATH's list), takes the emulation.
#[inline(always)]
fn accurate_in<R: Rounding>(x: f64) -> f64 {
    if R::MODE != RoundingMode::Nearest
        && x.to_bits() <= 0xc086232bdd7abcd2
        && let Some(r) = staged::<R>(x)
    {
        return r;
    }
    emulated_in::<R>(x)
}

/// The bound under which the tail of the accurate double-double, in
/// round-to-nearest arithmetic, does not tell the side of a double that
/// `exp(x)` is on: 2^-84. The double-double's error is about 2^-100 in
/// relative terms, which the check of this bound (`staged_equals_emulated`,
/// and the oracle's inputs) never came near.
const TAIL: f64 = b(0x3ab0000000000000);

/// The accurate path of the C in round-to-nearest arithmetic, rounded in the
/// mode `R` by the sign of the tail (the exact error of `fh + fl`), or `None`
/// where the tail is within [`TAIL`] of zero. For a result that is a normal
/// double (|x| below the subnormal results' range).
#[inline(always)]
fn staged<R: Rounding>(x: f64) -> Option<f64> {
    let (fh, fl, ie) = double_double::<Nearest>(x);
    let (s, e) = fasttwosum::<Nearest>(fh, fl);
    round_tail::<R>(s, e, TAIL).map(|r| as_ldexp(r, ie))
}

/// The C's accurate path with every operation rounded in the mode `R`, as the
/// C's are under `fesetround`.
#[inline(always)]
fn emulated_in<R: Rounding>(x: f64) -> f64 {
    let mut ix = x.to_bits();
    let (fh, fl, ie) = double_double::<R>(x);
    if ix > 0xc086232bdd7abcd2 {
        // x < -0x1.6232bdd7abcd2p+9
        // ix=2^-1022-ie with -1075 <= ie <= -1022
        ix = ((1 - ie) as u64) << 52;
        let (fh, e) = fasttwosum::<R>(f64::from_bits(ix), fh);
        let fl = round_sum::<R>(fl, e);
        as_todenormal(round_sum::<R>(fh, fl))
    } else {
        let (mut fh, fl) = fasttwosum::<R>(fh, fl);
        ix = fl.to_bits();
        // d<=4 due to the single argument x=-0x1.07e05e6e03b83p-2
        let d = ix.wrapping_add(4) & (!0u64 >> 12);
        if d <= 4 {
            fh = as_exp_database::<R>(x, fh);
        }
        as_ldexp(fh, ie)
    }
}

/// The double-double `fh + fl` of the C's accurate path, approximating
/// `exp(x) / 2^ie`, and `ie`.
#[inline(always)]
fn double_double<R: Rounding>(x: f64) -> (f64, f64, i64) {
    // Q = ch[0]*x + ch[1]*x^2 + ... + ch[7]*x^7 approximates exp(x)-1 for |x| < 2^-13.528
    // (degrees 1 to 7)
    // BEGIN GENERATED CH from exp/exp.c ch (tools/tables)
    const CH: [[f64; 2]; 7] = [
        [b(0x3ff0000000000000), b(0x0000000000000000)], // degree 1
        [b(0x3fe0000000000000), b(0x39c712f72ecec2cf)], // degree 2
        [b(0x3fc5555555555555), b(0x3c65555555554d07)], // degree 3
        [b(0x3fa5555555555555), b(0x3c455194d28275da)], // degree 4
        [b(0x3f81111111111111), b(0x3c012faa0e1c0f7b)], // degree 5
        [b(0x3f56c16c16da6973), b(0xbbf4ba45ab25d2a3)], // degree 6
        [b(0x3f2a01a019eb7f31), b(0xbbc9091d845ecd36)],
    ];
    // END GENERATED CH
    const S: f64 = b(0x40b71547652b82fe);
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

    // Cody-Waite argument reduction: since |x| < 745, we have |t| < 2^23,
    // thus since l2h is exactly representable on 29 bits, l2h*t is exact.
    const L2H: f64 = b(0x3f262e42ff000000);
    const L2L: f64 = b(0x3d0718432a1b0e26);
    const L2LL: f64 = b(0x3999ff0342542fc3);
    let dx = round_sum::<R>(x, -(L2H * t));
    let dxl = round_product::<R>(L2L, t);
    // fma(L2L, t, -dxl) is the error of the product dxl, exact in every mode.
    let dxll = round_sum::<R>(round_product::<R>(L2LL, t), fma(L2L, t, -dxl));
    let (dxh, dxl) = fasttwosum::<R>(dx, dxl);
    let dxl = round_sum::<R>(dxl, dxll);
    let (fh, fl) = opolydd::<R>(dxh, dxl, &CH);
    let (fh, fl) = muldd::<R>(dxh, dxl, fh, fl);
    let (fh, fl) = muldd::<R>(fh, fl, th, tl);
    let (fh, fl) = fastsum::<R>(th, tl, fh, fl);
    (fh, fl, ie)
}

#[cfg(test)]
mod tests;
