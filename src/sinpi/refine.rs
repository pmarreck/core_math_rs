// Correctly-rounded sine of binary64 value for angles in half-revolutions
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
// ExNative translated this file into Rust from src/binary64/sinpi/sinpi.c of CORE-MATH at the revision pinned in flake.nix.
// Source map: `as_sinpi_zero` is sinpi.c lines 88-120 and `as_sinpi_refine` lines 121-155; the tables `ch`, `cl`, `sh` and `db` are here, and `sincosn2`'s in tables.rs. The modes: the last sum of each is `round_sum` of the mode.

//! The accurate paths of sinpi.

use super::sincosn::{MTable, SnTable, sincosn2};
use super::tables::{CM2, SM2, SN2};
use super::{add, adddd, fasttwosum, fm, mul, muldd_acc, mulddd, polydd, sub};
use crate::b;
use crate::rounding::{Nearest, Rounding, RoundingMode, round_sum};

/// `as_sinpi_zero` of CORE-MATH: the accurate path for 2^-54 <= |x| <= 0x1.2p-5,
/// the sum `y0 + y1` rounded in the mode `R`, with the arithmetic of the mode.
#[inline(never)]
pub(super) fn sinpi_zero<R: Rounding>(x: f64) -> f64 {
    let x2 = mul::<R>(x, x);
    let dx2 = fm::<R>(x, x, -x2);
    let x3 = mul::<R>(x2, x);
    let dx3 = add::<R>(fm::<R>(x2, x, -x3), mul::<R>(dx2, x));
    let fl = mul::<R>(
        x2,
        add::<R>(
            ZERO_CL[0],
            mul::<R>(x2, add::<R>(ZERO_CL[1], mul::<R>(x2, ZERO_CL[2]))),
        ),
    );
    let (fh, fl) = polydd::<R>(x2, dx2, &ZERO_CH, fl);
    let (fh, fl) = muldd_acc::<R>(fh, fl, x3, dx3);
    let pi0 = b(0x4009200000000000);
    let pi1 = b(0x3f4fb54442d1846a);
    let pi2 = b(0xbbed9cceba3f91f2);
    let y0 = mul::<R>(pi0, x);
    let magic = f64::from_bits((y0.to_bits() & (!0u64 >> 12)).wrapping_add(85 << 51));
    let y0 = sub::<R>(add::<R>(y0, magic), magic);
    let y0l = fm::<R>(pi0, x, -y0);
    let y1 = mul::<R>(pi1, x);
    let y2 = add::<R>(fm::<R>(pi1, x, -y1), mul::<R>(pi2, x));
    let (y1, y2) = adddd::<R>(y1, y2, y0l, 0.0);
    let (y1, y2) = adddd::<R>(y1, y2, fh, fl);
    let (y0, y1) = fasttwosum::<R>(y0, y1);
    let (y1, y2) = fasttwosum::<R>(y1, y2);
    let mut t = y1.to_bits();
    let y1 = if t & (!0u64 >> 12) == 0 {
        if (y2.to_bits() ^ t) >> 63 != 0 {
            t -= 1;
        } else {
            t += 1;
        }
        f64::from_bits(t)
    } else {
        y1
    };
    round_sum::<R>(y0, y1)
}

/// `as_sinpi_refine` of CORE-MATH: the accurate path for the other arguments
/// (`iq` is the index of sincosn and `z` the remainder of the reduction),
/// with the arithmetic of the mode `R`.
#[inline(never)]
pub(super) fn sinpi_refine<R: Rounding>(iq: i32, z: f64) -> f64 {
    refine::<R>(iq, z, &SH, &CH, (&SN2, &SM2, &CM2), &DB)
}

/// The double-double `tsh + tsl` of `as_sinpi_refine` and `as_cospi_refine`
/// (the same code in both files of the C) before its last sum, with the
/// arithmetic of the mode `R`: `x` is the remainder of the reduction scaled by
/// 2^-63, `sh` and `ch` are the polynomial tables, `tables` those of
/// `sincosn2`.
#[inline(always)]
pub(super) fn refine_pair<R: Rounding>(
    iq: i32,
    x: f64,
    sh: &[[f64; 2]],
    ch: &[[f64; 2]],
    tables: (&SnTable, &MTable, &MTable),
) -> (f64, f64) {
    let x2 = mul::<R>(x, x);
    let dx2 = fm::<R>(x, x, -x2);
    let sll = mul::<R>(b(0xbb632d2cc920dcb4), x2);
    let (slh, sll) = polydd::<R>(x2, dx2, sh, sll);
    let (slh, sll) = mulddd::<R>(slh, sll, mul::<R>(x, b(0x3f30000000000000)));
    let cll = mul::<R>(
        x2,
        add::<R>(b(0xbb755d3c7e3cbff9), mul::<R>(b(0x39ce1f50604fa0ff), x2)),
    );
    let (clh, cll) = polydd::<R>(x2, dx2, ch, cll);
    let (clh, cll) = muldd_acc::<R>(clh, cll, x2, dx2);
    let (sbh, sbl, cbh, cbl) = sincosn2::<R>(iq, tables.0, tables.1, tables.2);
    let (csh, csl) = muldd_acc::<R>(clh, cll, sbh, sbl);
    let (sch, scl) = muldd_acc::<R>(slh, sll, cbh, cbl);
    let (tsh, tsl) = fasttwosum::<R>(sch, csh);
    let tsl = add::<R>(tsl, add::<R>(csl, scl));
    let (tsh, tsl2) = fasttwosum::<R>(sbh, tsh);
    let tsl = add::<R>(add::<R>(sbl, tsl), tsl2);
    (tsh, tsl)
}

/// Whether a double-double `th + tl` computed in round-to-nearest settles the
/// result of every directed mode: its value is farther than 2^-80 (relative)
/// from a double, and the low part does not have the bit pattern that sends the
/// C's accurate paths to their tables of hard cases.
///
/// The accurate paths approximate the result within a relative 2^-95 or so
/// whatever the rounding of their operations (`tests::`
/// `the_arithmetic_of_the_mode_changes_the_pair_by_less_than_2_pow_90`), so
/// the C's pair in a directed mode and the pair in round-to-nearest are on
/// the same side of every double that is farther than 2^-80 from them, and
/// the directed rounding of either is the same. `tl` is the error of `th`
/// (at most half a unit in its last place and a little), so no other double
/// is nearer than that half unit. The mantissa of `tl` is not within 2^20 of all
/// zeros or all ones.
#[inline(always)]
pub(crate) fn settled(th: f64, tl: f64) -> bool {
    let (a, h) = (tl.abs(), th.abs());
    let mantissa = tl.to_bits() << 12;
    a > h * b(0x3af0000000000000) // 2^-80
        && a < h * b(0x3cc0000000000000) // 2^-51
        && mantissa > 1 << 32
        && mantissa < !(1 << 32)
}

/// The body of `as_sinpi_refine` and of `as_cospi_refine` (the same code in
/// both files of the C): `sh` and `ch` are its polynomial tables, `tables` the
/// tables of `sincosn2` and `db` its table of exceptions.
///
/// In round-to-nearest this is the C's code. In a directed mode the C's
/// result is that of its own directed arithmetic, which matters only for the
/// few arguments whose result is within 2^-80 of a double (`settled`): the
/// pair is first computed in round-to-nearest, whose cost is the C's, and only
/// where it does not settle the result is each operation done in the mode.
#[inline(never)]
pub(crate) fn refine<R: Rounding>(
    iq: i32,
    z: f64,
    sh: &[[f64; 2]],
    ch: &[[f64; 2]],
    tables: (&SnTable, &MTable, &MTable),
    db: &[(i32, f64, f64, f64)],
) -> f64 {
    let x = mul::<R>(z, b(0x3c00000000000000));
    if R::MODE != RoundingMode::Nearest {
        let (tsh, tsl) = refine_pair::<Nearest>(iq, x, sh, ch, tables);
        if settled(tsh, tsl) {
            return round_sum::<R>(tsh, tsl);
        }
    }
    let (tsh, tsl) = refine_pair::<R>(iq, x, sh, ch, tables);
    let t = tsl.to_bits();
    if (t | (0xfff << 52)) == !0u64 || (t << 12) == 0 {
        let sgn = if iq > 2048 { -1.0 } else { 1.0 };
        let iq = iq & 0x7ff;
        for &(diq, dx, dr, dd) in db {
            // If c1 is the first condition below and c2 the second one, we cannot have c1 = c2 = 1.
            if (x == dx && iq == diq) || (x == -dx && iq == 2048 - diq) {
                return add::<R>(sgn * dr, sgn * dd);
            }
        }
    }
    add::<R>(tsh, tsl)
}

/// The table `ch` of sinpi/sinpi.c.
// BEGIN GENERATED ZERO_CH from sinpi/sinpi.c ch (tools/tables)
const ZERO_CH: [[f64; 2]; 4] = [
    [b(0xc014abbce625be53), b(0x3cb05511c68477be)],
    [b(0x400466bc6775aae2), b(0xbc96dc0cbefae1da)],
    [b(0xbfe32d2cce62bd86), b(0x3c8066bd54973829)],
    [b(0x3fb50783487ee781), b(0x3c5832989f39a743)],
];
// END GENERATED ZERO_CH

/// The table `cl` of sinpi/sinpi.c.
// BEGIN GENERATED ZERO_CL from sinpi/sinpi.c cl (tools/tables)
const ZERO_CL: [f64; 3] = [
    b(0xbf7e3074fde861f0),
    b(0x3f3e8f4344534da6),
    b(0xbef6f9cd7b8cb9db),
];
// END GENERATED ZERO_CL

/// The table `sh` of sinpi/sinpi.c.
// BEGIN GENERATED SH from sinpi/sinpi.c sh (tools/tables)
const SH: [[f64; 2]; 3] = [
    [b(0x400921fb54442d18), b(0x3ca1a62633145c06)],
    [b(0xbe94abbce625be53), b(0x3b305511cbc65743)],
    [b(0x3d0466bc6775aae1), b(0xb8d9c3c168d990a0)],
];
// END GENERATED SH

/// The table `ch` of sinpi/sinpi.c.
// BEGIN GENERATED CH from sinpi/sinpi.c ch (tools/tables)
const CH: [[f64; 2]; 2] = [
    [b(0xbe93bd3cc9be45de), b(0xbb3692b71366cc04)],
    [b(0x3d103c1f081b5ac4), b(0xb9b32b33fda9113c)],
];
// END GENERATED CH

/// The table `db` of sinpi/sinpi.c.
// BEGIN GENERATED DB from sinpi/sinpi.c db (tools/tables)
const DB: [(i32, f64, f64, f64); 4] = [
    (
        76,
        b(0xbfd276b3fef46600),
        b(0x3fbdb8a79a80c3a0),
        b(0x3910000000000000),
    ),
    (
        108,
        b(0xbfd33caea0f24c00),
        b(0x3fc5146c0bc45bce),
        b(0x3920000000000000),
    ),
    (
        490,
        b(0xbfe8a1e8a3e82c00),
        b(0x3fe5d6561936b699),
        b(0xbc80000000000000),
    ),
    (
        903,
        b(0xbfdbdd02d1ad6000),
        b(0x3fef72c906962631),
        b(0x3c80000000000000),
    ),
];
// END GENERATED DB

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rounding::{Downward, TowardZero, Upward};

    /// The bound `settled` relies on: the pair of the accurate path in round-to-nearest and
    /// the pair with the arithmetic of a directed mode differ by a relative 2^-90 at most
    /// (the least margin against its threshold, 2^-80, is then 2^10), for the remainders and
    /// the indices of sincosn2 that the accurate path sees.
    #[test]
    fn the_arithmetic_of_the_mode_changes_the_pair_by_less_than_2_pow_90() {
        let mut state = 0x7369_6e70_6900_0003_u64;
        let mut next = || {
            state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
            let mut z = state;
            z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
            z ^ (z >> 31)
        };
        let tables = (&SN2, &SM2, &CM2);
        let mut worst = 0.0f64;
        for _ in 0..200_000 {
            let iq = (next() % 4096) as i32;
            // A remainder z as the moderate path forms it: any 64-bit integer as a double.
            let x = (next() as i64 >> (next() % 30)) as f64 * b(0x3c00000000000000);
            let (h0, l0) = refine_pair::<Nearest>(iq, x, &SH, &CH, tables);
            for (h1, l1) in [
                refine_pair::<Upward>(iq, x, &SH, &CH, tables),
                refine_pair::<Downward>(iq, x, &SH, &CH, tables),
                refine_pair::<TowardZero>(iq, x, &SH, &CH, tables),
            ] {
                // (h0 + l0) - (h1 + l1), relative to h0 (their difference is far below their ulp).
                let difference = ((h0 - h1) + (l0 - l1)) / h0;
                worst = worst.max(difference.abs());
            }
        }
        eprintln!("largest relative change of the pair: 2^{:.1}", worst.log2());
        assert!(worst < b(0x3a50000000000000), "2^{:.1}", worst.log2()); // 2^-90
    }
}
