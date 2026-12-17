// Correctly-rounded arctangent of binary64 value.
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
// ExNative translated this file into Rust from src/binary64/atan/atan.c of
// CORE-MATH at the pinned revision 4531625f19bbc37c122cb3a6d3084c00db98a70a.
// Source map: `C64` is `c` (lines 147-155, `C` in tables.rs) rotated so that a mask indexes it; `atan_in` is cr_atan, lines 231-286, with the mode of `fesetround` as the type `R`, and `atan` is `atan_in::<Nearest>`. The tables are in tables.rs and the accurate path `as_atan_refine2` (lines 160-229) in refine.rs. Rounding modes: the operations of the C that the mode decides are the tiny argument (line 244, `fma(-2^-54, x, x)`), the two rounding tests (lines 254-255 and 283-284, the sums `ub` and `lb`), the sum of the pair at the top of the range (line 266) and the last sum of the accurate path (line 228) with its table of exceptions (line 218); everything else the C computes stays in round-to-nearest here (see modes.rs).

//! Correctly rounded arctangent of a binary64 value: the fast path.

mod modes;
mod refine;
mod status;
mod tables;

use crate::b;
use crate::fma::fma;
use crate::nan::quieted;
use crate::rounding::{Nearest, Rounding, RoundingMode, round_fma, round_sum};
pub use modes::atan_with;
use modes::{ends, ends_directed, fast_form};
use refine::as_atan_refine2;
pub use status::atan_status;
use tables::{A, C};

/// `C` rotated into 64 rows: row `(i + 2030) & 63` holds `C[i]`, so that
/// `C64[(at >> 51) & 63]` is the C's `c[(at >> 51) - 2030]` for
/// 1 <= i <= 30. The mask proves the index in bounds, where `C[i]` would be
/// checked on every call; the C indexes without a check.
const C64: [[u16; 3]; 64] = {
    let mut rotated = [[0u16; 3]; 64];
    let mut i = 0;
    while i < C.len() {
        rotated[(i + 2030) & 63] = C[i];
        i += 1;
    }
    rotated
};

/// The correctly rounded arctangent of `x` (`cr_atan` of CORE-MATH, in
/// round-to-nearest).
pub fn atan(x: f64) -> f64 {
    atan_in::<Nearest>(x)
}

/// `cr_atan` of CORE-MATH in the mode `R`.
#[inline(always)]
fn atan_in<R: Rounding>(x: f64) -> f64 {
    // BEGIN GENERATED CH from atan/atan.c ch (tools/tables)
    const CH: [f64; 4] = [
        b(0x3ff0000000000000),
        b(0xbfd555555555552b),
        b(0x3fc9999999069c20),
        b(0xbfc248d2c8444ac6),
    ];
    // END GENERATED CH
    let t = x.to_bits();
    // `at` encodes |x|.
    let at = t & (!0u64 >> 1);
    // The C's i = (at >> 51) - 2030 (-2030 <= i <= 2065) is used only as the
    // index of `c`, taken from `C64` below.
    if at < 0x3f7b21c475e6362a {
        // |x| < 0x1.b21c475e6362ap-8
        if at == 0 {
            // atan(+/-0) = +/-0
            return x;
        }
        // BEGIN GENERATED CH2 from atan/atan.c ch2 (tools/tables)
        const CH2: [f64; 4] = [
            b(0xbfd5555555555555),
            b(0x3fc99999999998c1),
            b(0xbfc249249176aec0),
            b(0x3fbc711fd121ae80),
        ];
        // END GENERATED CH2
        if at < 0x3e40000000000000 {
            // |x| < 0x1p-27
            // The C's fma in the mode: x (1 - 2^-54), exactly, even for a
            // subnormal x (the helper has its own path for such products).
            return round_fma::<R>(b(0xbc90000000000000), x, x);
        }
        let x2 = x * x;
        let x3 = x * x2;
        let x4 = x2 * x2;
        let f = x3 * ((CH2[0] + x2 * CH2[1]) + x4 * (CH2[2] + x2 * CH2[3]));
        let epsp = f * b(0x3cd6000000000000);
        let epsm = f * b(0x3cc6000000000000);
        // The two ends are not symmetric about `f` (`epsp` is twice `epsm`),
        // so the C's own test runs, in every mode.
        let (ub, lb) = ends::<R>(x, f, epsp, -epsm);
        if ub == lb {
            return ub;
        }
        return as_atan_refine2::<R>(x, ub);
    }
    let h;
    let ah;
    let mut al;
    if at > 0x4062ded8e34a9035 {
        // |x| > 0x1.2ded8e34a9035p+7
        ah = b(0x3ff921fb54442d18).copysign(x);
        al = b(0x3c91a62633145c07).copysign(x);
        if at >= 0x434d02967c31cdb5 {
            // |x| >= 0x1.d02967c31cdb5p+53
            if at > (0x7ffu64 << 52) {
                // NaN
                return quieted(x);
            }
            return round_sum::<R>(ah, al);
        }
        h = -1.0 / x;
    } else {
        // now 0x1.b21c475e6362ap-8 <= |x| <= 0x1.2ded8e34a9035p+7 thus 1<=i<=30
        // for the C's i, which indexes c
        let u = t & (!0u64 >> 13);
        let ut = u >> (51 - 16);
        let ut2 = (ut * ut) >> 16;
        let row = &C64[((at >> 51) & 63) as usize];
        let i = ((((row[0] as u64) << 16) + ut * (row[1] as u64) - ut2 * (row[2] as u64))
            >> (16 + 9)) as i64;
        let sign = 1.0f64.copysign(x);
        let ta = sign * A[i as usize][0];
        let id = sign * (i as f64);
        al = sign * A[i as usize][1] + b(0x3c88469898cc5170) * id;
        h = (x - ta) / (1.0 + x * ta);
        ah = b(0x3f8921fb54442d00) * id;
    }
    let h2 = h * h;
    let h4 = h2 * h2;
    let f = (CH[0] + h2 * CH[1]) + h4 * (CH[2] + h2 * CH[3]);
    al = fma(h, f, al);
    let e = h * b(0x3ccf800000000000);
    if let Some(result) = fast_form::<R>(ah, al, e) {
        return result;
    }
    let (ub, lb) = if R::MODE == RoundingMode::Nearest {
        ends::<R>(ah, al, e, -e)
    } else {
        ends_directed::<R>(ah, al, e, -e)
    };
    if ub == lb {
        return ub;
    }
    as_atan_refine2::<R>(x, ub)
}
