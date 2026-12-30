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
// Source map: `cospi_in` is `cr_cospi` (lines 141-205, without `feraiseexcept` and `errno`); the tables `sn`, `cn` and `c` are here, `sincosn` is the one of sinpi.c (src/sinpi/sincosn.rs, which cospi.c repeats) and the accurate paths are in refine.rs. The modes: `decide` is the rounding test of the mode (the C's own in round-to-nearest) and every last sum is `round_sum`.

//! Correctly rounded cos(pi x) of a binary64 value.

use crate::b;
use crate::nan::{DEFAULT_NAN, quieted};

mod refine;
mod status;
mod tables;

use crate::rounding::{Downward, Nearest, Rounding, RoundingMode, TowardZero, Upward, round_sum};
use crate::sinpi::decide;
use crate::sinpi::sincosn::sincosn;
use refine::{cospi_refine, cospi_zero};
pub use status::cospi_status;
use tables::{CM, SM, SN};

/// `cospi(x)` in the rounding mode `R`.
#[inline(always)]
pub(crate) fn cospi_in<R: Rounding>(x: f64) -> f64 {
    let ix = x.to_bits();
    let ax = ix & (!0u64 >> 1);
    if ax == 0 {
        return 1.0;
    }
    let e = (ax >> 52) as i32;
    // e is the biased exponent, we have 2^(e-1023) <= |x| < 2^(e-1022)
    // Replace e by 1, as for m0 in sinpi_in. The result is 2^52 + fraction.
    let m = ax.wrapping_sub(((e - 1) as u64) << 52);
    let mut s = 1063 - e; // 2^(40-s) <= |x| < 2^(41-s)
    if s < 0 {
        // |x| >= 2^41
        if e == 0x7ff {
            // NaN or Inf
            if ax == f64::INFINITY.to_bits() {
                // x is an infinity (the C raises the invalid exception).
                return DEFAULT_NAN;
            }
            return quieted(x); // NaN
        }
        s = -s - 1; // now 2^(41+s) <= |x| < 2^(42+s)
        if s > 11 {
            return 1.0; // |x| >= 2^53
        }
        let iq = (m << s) + 1024;
        if iq & 2047 == 0 {
            return 0.0;
        }
        let (sh, sl, _, _) = sincosn(iq as i32, &SN, &SM, &CM);
        return round_sum::<R>(sh, sl);
    }
    if ax <= 0x3f30000000000000 {
        // |x| <= 2^-12
        if ax <= 0x3e2ccf6429be6621 {
            return round_sum::<R>(1.0, -b(0x3c80000000000000)); // 1 - 2^-55
        }
        let x2 = x * x;
        let x4 = x2 * x2;
        let eps = x2 * b(0x3cfa000000000000);
        let c = &SMALL_C;
        let p = x2 * ((c[0] + x2 * c[1]) + x4 * (c[2] + x2 * c[3]));
        if let Some(r) = decide::<R>(1.0, p, eps) {
            return r;
        }
        return cospi_zero::<R>(x);
    }

    let si = e - 1011;
    // we always have si >= 0 here
    if m << (si + 1) == 0 {
        // x is an integer or a half-integer
        if m << si == 0 {
            // x is an integer
            let t = (m << (si - 1)) >> 63;
            // t = 0 if |x| = 1/2 mod 2, t = 1 if |x| = 3/2 mod 2
            return if t != 0 { -1.0 } else { 1.0 };
        }
        return 0.0;
    }

    let iq = ((m >> s) + 2048) & 8191;
    let iq = (iq + 1) >> 1;
    let k = (m << (e - 1000)) as i64;
    let z = k as f64;
    let z2 = z * z;
    let fs = SN_C[0] + z2 * (SN_C[1] + z2 * SN_C[2]);
    let fc = CN_C[0] + z2 * CN_C[1];
    let (sh, sl, ch, _cl) = sincosn(iq as i32, &SN, &SM, &CM);
    let er = z.abs() * b(0x3840000000000000) + b(0x3b10000000000000);
    let r = sl + sh * (z2 * fc) + ch * (z * fs);
    if let Some(r) = decide::<R>(sh, r, er) {
        return r;
    }
    cospi_refine::<R>(iq as i32, z)
}

/// The correctly rounded `cospi(x)` = cos(pi x) (`cr_cospi` of CORE-MATH), with
/// round-to-nearest.
pub fn cospi(x: f64) -> f64 {
    cospi_in::<Nearest>(x)
}

/// The correctly rounded `cospi(x)` in the rounding mode `R`: the result of
/// CORE-MATH's `cr_cospi` run under `fesetround` of that mode, bit for bit,
/// with the mode chosen by the type `R` ([`Nearest`], [`Upward`], [`Downward`]
/// or [`TowardZero`]) and never by the hardware.
///
/// `cospi` of an integer is +-1 (positive for an even one) and `cospi` of
/// n + 1/2 is +0 (IEEE 754-2019, 9.2.1: cosPi of a half-integer is +0), exact,
/// in every mode. An infinity gives a NaN, and a NaN gives a NaN.
pub fn cospi_with<R: Rounding>(x: f64) -> f64 {
    // One function for each mode, each a copy of the body with the mode
    // folded in.
    match R::MODE {
        RoundingMode::Nearest => cospi(x),
        RoundingMode::Upward => cospi_upward(x),
        RoundingMode::Downward => cospi_downward(x),
        RoundingMode::TowardZero => cospi_toward_zero(x),
    }
}

#[inline(never)]
fn cospi_upward(x: f64) -> f64 {
    cospi_in::<Upward>(x)
}

#[inline(never)]
fn cospi_downward(x: f64) -> f64 {
    cospi_in::<Downward>(x)
}

#[inline(never)]
fn cospi_toward_zero(x: f64) -> f64 {
    cospi_in::<TowardZero>(x)
}

/// The table `sn` of cospi/cospi.c.
// BEGIN GENERATED SN_C from cospi/cospi.c sn (tools/tables)
const SN_C: [f64; 3] = [
    b(0x3b5921fb54442d18),
    b(0xb204abbce625be51),
    b(0x289466bc6044ba16),
];
// END GENERATED SN_C

/// The table `cn` of cospi/cospi.c.
// BEGIN GENERATED CN_C from cospi/cospi.c cn (tools/tables)
const CN_C: [f64; 2] = [b(0xb6b3bd3cc9be45db), b(0x2d503c1f00186416)];
// END GENERATED CN_C

/// The table `c` of cospi/cospi.c.
// BEGIN GENERATED SMALL_C from cospi/cospi.c c (tools/tables)
const SMALL_C: [f64; 4] = [
    b(0xc013bd3cc9be45dc),
    b(0x40103c1f081b0833),
    b(0xbff55d3c6fc9af15),
    b(0x3fce1d3ff2ae3f9a),
];
// END GENERATED SMALL_C
