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
// Source map: `sincosn` is sinpi.c lines 242-318 and `sincosn2` lines 321-402. The tables `Sn`, `Sm` and `Cm` of each are in tables.rs, and `sgn` here.

//! `sincosn` and `sincosn2` of CORE-MATH's sinpi: sin and cos of the multiples of pi/2048 as double-doubles.

use super::{add, fasttwosum, muldd_acc, sub};
use crate::b;
use crate::rounding::Rounding;

/// The tables of `sincosn` and `sincosn2`: the sines of the multiples of
/// pi/64 (`sn`), and of the multiples of pi/2048 below pi/64 (`sm`) with the
/// corresponding cosines (`cm`).
pub(crate) type SnTable = [[f64; 2]; 33];
pub(crate) type MTable = [[f64; 2]; 32];

/// The index arithmetic common to `sincosn` and `sincosn2`: the index of the
/// coarse table `is` and of its cosine `ic`, the index of the fine tables
/// `jm`, and the sign selectors `ss` and `sc`.
#[inline(always)]
fn indices(s: i32) -> (usize, usize, usize, usize, usize) {
    let j = s & 0x3ff;
    let it = -((s >> 10) & 1);
    // `(uint32_t)it<<10` of the C: unsigned arithmetic.
    let j = (!it & j)
        .wrapping_sub(((it as u32) << 10) as i32)
        .wrapping_sub(it & j);
    let is = j >> 5;
    let ic = 0x20 - is;
    let jm = j & 0x1f;
    let ss = (s >> 11) & 1;
    let sc = (s.wrapping_add(1024) >> 11) & 1;
    (
        is as usize,
        ic as usize,
        jm as usize,
        ss as usize,
        sc as usize,
    )
}

/// `sincosn` of CORE-MATH: `(sh, sl, ch, cl)`, the double-doubles that approximate
/// sin(pi s/2048) and cos(pi s/2048).
#[inline(always)]
pub(crate) fn sincosn(s: i32, sn: &SnTable, sm: &MTable, cm: &MTable) -> (f64, f64, f64, f64) {
    let (is, ic, jm, ss, sc) = indices(s);
    let (sbh, sbl) = (sn[is][0], sn[is][1]);
    let (cbh, cbl) = (sn[ic][0], sn[ic][1]);
    let (slh, sll) = (sm[jm][0], sm[jm][1]);
    let (clh, cll) = (cm[jm][0], cm[jm][1]);

    let sb = sbh + sbl;
    let cb = cbh + cbl;
    let big_ch = cbh * clh - sbh * slh;
    let big_cl = clh * cbl - slh * sbl + cb * cll - sb * sll;
    let big_sh = sbh * clh + cbh * slh;
    let big_sl = slh * cbl + clh * sbl + cb * sll + sb * cll;

    let tch = big_ch + big_cl;
    let tcl = (big_ch - tch) + big_cl;
    let tsh = big_sh + big_sl;
    let tsl = (big_sh - tsh) + big_sl;

    let cs = 1.0f64.copysign(SGN[sc]);
    let ss_ = 1.0f64.copysign(SGN[ss]);
    (ss_ * tsh, ss_ * tsl, cs * tch, cs * tcl)
}

/// `sincosn2` of CORE-MATH: the same with more accuracy, for the refinement,
/// with the arithmetic of the mode `R`.
#[inline(always)]
pub(crate) fn sincosn2<R: Rounding>(
    s: i32,
    sn: &SnTable,
    sm: &MTable,
    cm: &MTable,
) -> (f64, f64, f64, f64) {
    let (is, ic, jm, ss, sc) = indices(s);
    let (sbh, sbl) = (sn[is][0], sn[is][1]);
    let (cbh, cbl) = (sn[ic][0], sn[ic][1]);
    let (slh, sll) = (sm[jm][0], sm[jm][1]);
    let (clh, cll) = (cm[jm][0], cm[jm][1]);

    let (cch, ccl) = muldd_acc::<R>(clh, cll, cbh, cbl);
    let (ssh, ssl) = muldd_acc::<R>(slh, sll, sbh, sbl);
    let (csh, csl) = muldd_acc::<R>(clh, cll, sbh, sbl);
    let (sch, scl) = muldd_acc::<R>(slh, sll, cbh, cbl);

    let (tch, tcl) = fasttwosum::<R>(ssh, cch);
    let tcl = add::<R>(tcl, add::<R>(ccl, ssl));
    let (tsh, tsl) = fasttwosum::<R>(-sch, csh);
    let tsl = add::<R>(tsl, sub::<R>(csl, scl));

    let (tch, tcl2) = fasttwosum::<R>(cbh, -tch);
    let tcl = add::<R>(sub::<R>(cbl, tcl), tcl2);
    let (tsh, tsl2) = fasttwosum::<R>(sbh, -tsh);
    let tsl = add::<R>(sub::<R>(sbl, tsl), tsl2);

    let cs = 1.0f64.copysign(SGN[sc]);
    let ss_ = 1.0f64.copysign(SGN[ss]);
    (ss_ * tsh, ss_ * tsl, cs * tch, cs * tcl)
}

/// The table `sgn` of sinpi/sinpi.c.
// BEGIN GENERATED SGN from sinpi/sinpi.c sgn (tools/tables)
const SGN: [f64; 2] = [b(0x0000000000000000), b(0x8000000000000000)];
// END GENERATED SGN
