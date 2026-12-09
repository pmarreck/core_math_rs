// Correctly-rounded tangent function for binary64 half-revolution arguments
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
// ExNative translated this file into Rust from src/binary64/tanpi/tanpi.c of CORE-MATH at the revision pinned in flake.nix.
// Source map: `tanpi_accurate` is the accurate path of `cr_tanpi`'s moderate branch (tanpi.c lines 308-345) and `tanpi_database` is `as_tanpi_database` (lines 87-121); the tables `ch` and `cl` of the former are here and `db` is in tables.rs. The modes: every operation is that of the mode (the helpers of src/sinpi/mod.rs).

//! The accurate path of the moderate range of tanpi, and its table of hard cases.

use super::tables::DB;
use super::{div, divdd, fasttwosub, signed_t};
use crate::b;
use crate::rounding::{Nearest, Rounding, RoundingMode};
use crate::sinpi::refine::settled;
use crate::sinpi::{add, fasttwosum, fm, mul, muldd_acc, mulddd, polydd};

/// The double-double `th + tl` of the accurate path of the moderate range of
/// `tanpi`, 2^-12 <= |x| < 2^46, before its last sum (the C's second half of
/// `cr_tanpi`'s moderate branch, from `z *= 0x1p-63` on), with the arithmetic of
/// the mode `R`. `z` is the remainder of the reduction, `iq` the index of the
/// table `T` and `ms` its sign selector.
#[inline(always)]
fn accurate_pair<R: Rounding>(z: f64, iq: usize, ms: i64) -> (f64, f64) {
    let z = mul::<R>(z, b(0x3c00000000000000));
    let z2 = mul::<R>(z, z);
    let dz2 = fm::<R>(z, z, -z2);
    let tl = mul::<R>(
        z2,
        add::<R>(CL[0], mul::<R>(z2, add::<R>(CL[1], mul::<R>(z2, CL[2])))),
    );
    let (th, tl) = polydd::<R>(z2, dz2, &CH, tl);
    let (th, tl) = mulddd::<R>(th, tl, z);
    if iq == 32 {
        let ith = div::<R>(-1.0, th);
        let tl = mul::<R>(add::<R>(fm::<R>(ith, th, 1.0), mul::<R>(tl, ith)), ith);
        (ith, tl)
    } else {
        let (nh, nl) = signed_t(iq, ms);
        let (mh, ml) = muldd_acc::<R>(th, tl, nh, nl);
        let (mh, dm) = fasttwosub::<R>(1.0, mh);
        let ml = add::<R>(dm, -ml);
        let (nh, dn) = fasttwosum::<R>(nh, th);
        let nl = add::<R>(nl, add::<R>(dn, tl));
        divdd::<R>(nh, nl, mh, ml)
    }
}

/// Whether the result `res` and the error `tl` of its sum (the pair after the
/// C's `fasttwosum`) are near the patterns that send the C's final test to the
/// table of hard cases: a mantissa of `tl` within 6 units of zero or an
/// exponent 102 or more below that of `res`. Here with a margin of 2^22 units
/// on the first and 2 on the second, for a pair that differs from the C's by a
/// relative 2^-47 or so.
#[inline(always)]
fn near_hard_case(res: f64, tl: f64) -> bool {
    let (ul, uh) = (tl.to_bits(), res.to_bits());
    let er = ul.wrapping_add(6) & (!0u64 >> 12);
    let de = (uh.wrapping_sub(ul) >> 52) & 0x7ff;
    er <= 12 + (1 << 22) || er >= (!0u64 >> 12) - (1 << 22) || de > 100
}

/// The accurate path of the moderate range of `tanpi` in the mode `R`:
/// `(th, tl)` after the last `fasttwosum`, `th` the result before the test of
/// hard cases.
///
/// In round-to-nearest this is the C's code. In a directed mode the C's result
/// is that of its own directed arithmetic, which matters only for the few
/// arguments whose result is within 2^-80 of a double (`settled`, as for
/// sinpi): the pair is first computed in round-to-nearest and only where it
/// does not settle the result is each operation done in the mode.
#[inline(never)]
pub(super) fn tanpi_accurate<R: Rounding>(z: f64, iq: usize, ms: i64) -> (f64, f64) {
    if R::MODE != RoundingMode::Nearest {
        let (th, tl) = accurate_pair::<Nearest>(z, iq, ms);
        if settled(th, tl) {
            let (res, tl2) = fasttwosum::<R>(th, tl);
            if !near_hard_case(res, tl2) {
                return (res, tl2);
            }
        }
    }
    let (th, tl) = accurate_pair::<R>(z, iq, ms);
    fasttwosum::<R>(th, tl)
}

/// `as_tanpi_database` of CORE-MATH: the result for the arguments in its table
/// of hard cases (`f` is the result otherwise); the sum of the table's pair in
/// the mode `R`.
#[inline(never)]
pub(super) fn tanpi_database<R: Rounding>(x: f64, f: f64) -> f64 {
    let ix = x.to_bits();
    let aix = ix & (!0u64 >> 1);
    let mut p = 0u64;
    let mut ax = x.abs();
    let e = (aix >> 52).wrapping_sub(1022) as i32;
    if e >= 0 {
        // |x| >= 0.5, take into account the periodic structure of tan
        let t = f64::from_bits(aix & !(!0u64 >> (12 + e)));
        ax -= t;
        p = ((aix | (1 << 52)) >> (52 - e)) & 1;
        if p != 0 {
            ax = b(0x3fe0000000000000) - ax;
        }
    }
    let sgn = if (p ^ (ix >> 63)) != 0 { -1.0 } else { 1.0 };
    let mut lo = 0isize;
    let mut hi = DB.len() as isize - 1;
    let mut m = (lo + hi) / 2;
    while lo <= hi {
        let row = &DB[m as usize];
        if row[0] < ax {
            lo = m + 1;
        } else if row[0] == ax {
            return add::<R>(sgn * row[1], sgn * row[2]);
        } else {
            hi = m - 1;
        }
        m = (lo + hi) / 2;
    }
    f
}

/// The table `ch` of tanpi/tanpi.c.
// BEGIN GENERATED CH from tanpi/tanpi.c ch (tools/tables)
const CH: [[f64; 2]; 5] = [
    [b(0x3f9921fb54442d18), b(0x3c31a62633145c07)],
    [b(0x3ed4abbce625be53), b(0xbb705511c6842515)],
    [b(0x3e1466bc6775aae2), b(0xbaa6dc0d93fb2ece)],
    [b(0x3d545fff9b48e95e), b(0x39db226b250d2cc3)],
    [b(0x3c945f472e3af011), b(0x39190612a0755449)],
];
// END GENERATED CH

/// The table `cl` of tanpi/tanpi.c.
// BEGIN GENERATED CL from tanpi/tanpi.c cl (tools/tables)
const CL: [f64; 3] = [
    b(0x3bd45f32f25dab7f),
    b(0x3b145f3030c82af4),
    b(0x3a5464490600a978),
];
// END GENERATED CL

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rounding::{Downward, TowardZero, Upward};

    /// The bound `settled` relies on, for the accurate path of tanpi as for that of sinpi: the
    /// pair in round-to-nearest and the pair with the arithmetic of a directed mode differ by a
    /// relative 2^-90 at most, over the remainders, indices and signs of the moderate branch.
    #[test]
    fn the_arithmetic_of_the_mode_changes_the_pair_by_less_than_2_pow_90() {
        let mut state = 0x7461_6e70_6900_0003_u64;
        let mut next = || {
            state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
            let mut z = state;
            z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
            z ^ (z >> 31)
        };
        let mut worst = 0.0f64;
        for _ in 0..200_000 {
            let iq = (next() % 33) as usize;
            let ms = -((next() & 1) as i64);
            let z = (next() as i64 >> (next() % 30)) as f64;
            let (h0, l0) = accurate_pair::<Nearest>(z, iq, ms);
            for (h1, l1) in [
                accurate_pair::<Upward>(z, iq, ms),
                accurate_pair::<Downward>(z, iq, ms),
                accurate_pair::<TowardZero>(z, iq, ms),
            ] {
                let difference = ((h0 - h1) + (l0 - l1)) / h0;
                if difference.is_finite() {
                    worst = worst.max(difference.abs());
                }
            }
        }
        eprintln!("largest relative change of the pair: 2^{:.1}", worst.log2());
        assert!(worst < b(0x3a50000000000000), "2^{:.1}", worst.log2()); // 2^-90
    }
}
