// Correctly-rounded cosine of binary64 value for angles in half-revolutions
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
// ExNative translated this file into Rust from src/binary64/cospi/cospi.c of CORE-MATH at the revision pinned in flake.nix.
// Source map: `as_cospi_zero` is cospi.c lines 80-102 and `as_cospi_refine` lines 103-139; the tables `ch`, `cl`, `sh` and `db` are here, and `sincosn2`'s in tables.rs (the code of `sincosn2` is the one of sinpi.c, in src/sinpi/sincosn.rs). The modes: the last sum of each is `round_sum` of the mode.

//! The accurate paths of cospi.

use super::tables::{CM2, SM2, SN2};
use crate::b;
use crate::rounding::{Rounding, round_sum};
use crate::sinpi::refine::refine;
use crate::sinpi::{add, fasttwosum, fm, mul, muldd_acc, polydd};

/// `as_cospi_zero` of CORE-MATH: the accurate path for |x| <= 2^-12, with the
/// arithmetic of the mode `R`.
#[inline(never)]
pub(super) fn cospi_zero<R: Rounding>(x: f64) -> f64 {
    let x2 = mul::<R>(x, x);
    let dx2 = fm::<R>(x, x, -x2);
    let fl = mul::<R>(x2, add::<R>(ZERO_CL[0], mul::<R>(x2, ZERO_CL[1])));
    let (fh, fl) = polydd::<R>(x2, dx2, &ZERO_CH, fl);
    let (fh, fl) = muldd_acc::<R>(x2, dx2, fh, fl);
    let (y0, y1) = fasttwosum::<R>(1.0, fh);
    let (y1, y2) = fasttwosum::<R>(y1, fl);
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

/// `as_cospi_refine` of CORE-MATH: the accurate path for the other arguments
/// (`iq` is the index of sincosn and `z` the remainder of the reduction),
/// with the arithmetic of the mode `R`. Its code is `as_sinpi_refine`'s (see
/// `refine` in src/sinpi/refine.rs) with the tables of cospi.c.
#[inline(never)]
pub(super) fn cospi_refine<R: Rounding>(iq: i32, z: f64) -> f64 {
    refine::<R>(iq, z, &SH, &CH, (&SN2, &SM2, &CM2), &DB)
}

/// The table `ch` of cospi/cospi.c.
// BEGIN GENERATED ZERO_CH from cospi/cospi.c ch (tools/tables)
const ZERO_CH: [[f64; 2]; 2] = [
    [b(0xc013bd3cc9be45de), b(0xbcb692b71366cc04)],
    [b(0x40103c1f081b5ac4), b(0xbcb32b33fda9113c)],
];
// END GENERATED ZERO_CH

/// The table `cl` of cospi/cospi.c.
// BEGIN GENERATED ZERO_CL from cospi/cospi.c cl (tools/tables)
const ZERO_CL: [f64; 3] = [
    b(0xbff55d3c7e3cbff9),
    b(0x3fce1f50604fa0ff),
    b(0x0000000000000000),
];
// END GENERATED ZERO_CL

/// The table `sh` of cospi/cospi.c.
// BEGIN GENERATED SH from cospi/cospi.c sh (tools/tables)
const SH: [[f64; 2]; 3] = [
    [b(0x400921fb54442d18), b(0x3ca1a62633145c06)],
    [b(0xbe94abbce625be53), b(0x3b305511cbc65743)],
    [b(0x3d0466bc6775aae1), b(0xb8d9c3c168d990a0)],
];
// END GENERATED SH

/// The table `ch` of cospi/cospi.c.
// BEGIN GENERATED CH from cospi/cospi.c ch (tools/tables)
const CH: [[f64; 2]; 2] = [
    [b(0xbe93bd3cc9be45de), b(0xbb3692b71366cc04)],
    [b(0x3d103c1f081b5ac4), b(0xb9b32b33fda9113c)],
];
// END GENERATED CH

/// The table `db` of cospi/cospi.c.
// BEGIN GENERATED DB from cospi/cospi.c db (tools/tables)
const DB: [(i32, f64, f64, f64); 8] = [
    (
        903,
        b(0xbfdbdd02d1ad6000),
        b(0x3fef72c906962631),
        b(0x3c80000000000000),
    ),
    (
        1029,
        b(0xbfca4ad070549d00),
        b(0x3fefffc4d2c6ca51),
        b(0x3c80000000000000),
    ),
    (
        1078,
        b(0x3fcfbdb79ca3da00),
        b(0x3fefe3c8219054c3),
        b(0x3c80000000000000),
    ),
    (
        1217,
        b(0x3fec0ccee4ada200),
        b(0x3fee99fd53791bcf),
        b(0xbc80000000000000),
    ),
    (
        1025,
        b(0x3fdb536647b1fe98),
        b(0x3feffffc5ddd0738),
        b(0x3c80000000000000),
    ),
    (
        1026,
        b(0xbfddc93eaad12a18),
        b(0x3feffff84b21c731),
        b(0x3c80000000000000),
    ),
    (
        1033,
        b(0x3fee78f0e592b360),
        b(0x3fefff2270422604),
        b(0xbc80000000000000),
    ),
    (
        1235,
        b(0x3fdf13412a48d800),
        b(0x3fee55a7fa9a24c4),
        b(0xbc80000000000000),
    ),
];
// END GENERATED DB
