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
// Source map: `tanpi_small` is the branch of `cr_tanpi` for |x| < 0x1p-12 (tanpi.c lines 340-396, up to the final test) and `scaled_tiny` its scaled branch (lines 351-373); the tables `c2`, `ch` and `cl` are here. The modes: the accurate path and the scaled branch do each operation in the mode (the helpers of src/sinpi/mod.rs), the fast path decides with `decide`.

//! The branch of tanpi for |x| below 2^-12.

use super::fastsumddd;
use crate::b;
use crate::rounding::{Nearest, Rounding, RoundingMode};
use crate::sinpi::{
    add, away_from_zero, decide, fasttwosum, fm, mul, muldd_acc, mulddd, polydd, round_to_grid,
};

/// The branch of `cr_tanpi` for |x| < 2^-12 (x not zero): `Ok((res, th, tl))`
/// where the C goes on to its final test of `tl` and its table of hard
/// cases, `Err(result)` where it returns.
#[inline(never)]
pub(super) fn tanpi_small<R: Rounding>(x: f64) -> Result<(f64, f64, f64), f64> {
    let ax = x.to_bits() & (!0u64 >> 1);
    let pi0 = b(0x400921fb54442d18);
    let pi1 = b(0x3ca1a62633145c07);
    if ax < (0x3ca << 52) {
        // |x| < 0x1p-53
        if ax < (0x06b << 52) {
            // |x| < 0x1p-916
            return scaled_tiny::<R>(x, ax, pi0, pi1);
        }
        // 0x1p-916 <= |x| < 0x1p-53
        let (th, tl) = mulddd::<R>(pi0, pi1, x);
        return Ok((th, th, tl));
    }
    let x2 = x * x;
    let x3 = x * x2;
    let f = x3 * (C2[0] + x2 * (C2[1] + x2 * C2[2]));
    let (px0, px1) = mulddd::<Nearest>(pi0, pi1, x);
    let (th, tl) = fastsumddd::<Nearest>(px0, px1, f);
    let eps = x * (x2 * b(0x3d01000000000000) + b(0x39a0000000000000));
    if let Some(r) = decide::<R>(th, tl, eps.abs()) {
        return Err(r);
    }
    // The accurate path, with the arithmetic of the mode.
    let x2 = mul::<R>(x, x);
    let x3 = mul::<R>(x, x2);
    let (px0, px1) = mulddd::<R>(pi0, pi1, x);
    let dx2 = fm::<R>(x, x, -x2);
    let dx3 = add::<R>(fm::<R>(x2, x, -x3), mul::<R>(dx2, x));
    let tl = mul::<R>(x2, add::<R>(CL2[0], mul::<R>(x2, CL2[1])));
    let (th, tl) = polydd::<R>(x2, dx2, &CH2, tl);
    let (th, tl) = muldd_acc::<R>(x3, dx3, th, tl);
    let (th, dv) = fasttwosum::<R>(px0, th);
    let tl = add::<R>(add::<R>(tl, px1), dv);
    let (th, tl) = fasttwosum::<R>(th, tl);
    Ok((th, th, tl))
}

/// The scaled branch of `cr_tanpi` for |x| < 2^-916 (`ax` is the bits of |x|):
/// the C multiplies `x` by `sc` = 2^(1022 - e) so that its products do not
/// underflow, forms `res = th * isc` with `isc` = 2^(e - 1022), and for a
/// result below 2^-1022 (only for a subnormal `x`, e = 0, with `th` below 1)
/// rounds the sum back with the trick of its comment, which returns directly.
///
/// In round-to-nearest the code is the C's. In a directed mode the same
/// operations are done in that mode: the product `th * isc` (a rounding at the
/// subnormal grid: `round_to_grid`, since the helpers' limit of 2^-969 does
/// not hold), and each sum of the trick, whose other operations are exact.
pub(super) fn scaled_tiny<R: Rounding>(
    x: f64,
    ax: u64,
    pi0: f64,
    pi1: f64,
) -> Result<(f64, f64, f64), f64> {
    let e = (ax >> 52) as i64;
    let sc = f64::from_bits(((2045 - e) as u64) << 52);
    let isc = f64::from_bits(((1 + e) as u64) << 52);
    let z = x * sc;
    let (th, tl) = mulddd::<R>(pi0, pi1, z);
    if e > 0 || th.abs() >= 1.0 {
        // The result stays normal: the scaling is exact.
        return Ok((th * isc, th, tl));
    }
    // 0 < |th| < 1 and isc = 2^-1022: the result is below 2^-1022.
    let o = b(0x0010000000000000).copysign(x);
    let negative = x < 0.0;
    let res = if R::MODE == RoundingMode::Nearest {
        th * isc
    } else {
        // th * isc rounded in the mode: |th| 2^52 units of 2^-1074.
        let n = round_to_grid(
            th.abs() * b(0x4330000000000000),
            0.0,
            away_from_zero::<R>(negative),
        );
        f64::from_bits(n | (x.to_bits() & (1 << 63)))
    };
    let v0b = (o + res) * sc;
    let v0h = res * sc;
    let tl = add::<R>(tl, th - v0h);
    let v0b = add::<R>(v0b, tl);
    Err(v0b * isc - o)
}

/// The table `c2` of tanpi/tanpi.c.
// BEGIN GENERATED C2 from tanpi/tanpi.c c2 (tools/tables)
const C2: [f64; 3] = [
    b(0x4024abbce625be53),
    b(0x404466bc6775aa2a),
    b(0x40646000158496c2),
];
// END GENERATED C2

/// The table `ch` of tanpi/tanpi.c.
// BEGIN GENERATED CH2 from tanpi/tanpi.c ch (tools/tables)
const CH2: [[f64; 2]; 3] = [
    [b(0x4024abbce625be53), b(0xbcc05511c68476a8)],
    [b(0x404466bc6775aae2), b(0xbcd6dc0cbddc0e69)],
    [b(0x40645fff9b48e95e), b(0x3cea5047910ae0ef)],
];
// END GENERATED CH2

/// The table `cl` of tanpi/tanpi.c.
// BEGIN GENERATED CL2 from tanpi/tanpi.c cl (tools/tables)
const CL2: [f64; 2] = [b(0x40845f472e3aed7d), b(0x40a45f33be0e9598)];
// END GENERATED CL2
