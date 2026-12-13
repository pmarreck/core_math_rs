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
// Source map: `fasttwosum` is atan.c lines 43-47; `adddd` is lines 49-53; `muldd_acc` is lines 55-59; `polydd` is lines 61-72; `C64` is `c` (lines 147-155, `C` in tables.rs) rotated so that a mask indexes it; `atan` is cr_atan, lines 231-286. The tables are in tables.rs and the accurate path `as_atan_refine2` (lines 160-229) in refine.rs.

//! Correctly rounded arctangent of a binary64 value: the fast path.

mod refine;
mod tables;

use crate::b;
use crate::fma::fma;
use crate::nan::quieted;
use refine::as_atan_refine2;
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

/// `fasttwosum` of CORE-MATH: the sum and its rounding error, for |x| >= |y|.
pub(super) fn fasttwosum(x: f64, y: f64) -> (f64, f64) {
    let s = x + y;
    let z = s - x;
    (s, y - z)
}

/// `adddd` of CORE-MATH: the sum of two double-doubles.
pub(super) fn adddd(xh: f64, xl: f64, ch: f64, cl: f64) -> (f64, f64) {
    let s = xh + ch;
    let d = s - xh;
    (s, ((ch - d) + (xh + (d - s))) + (xl + cl))
}

/// `muldd_acc` of CORE-MATH: the product of two double-doubles.
pub(super) fn muldd_acc(xh: f64, xl: f64, ch: f64, cl: f64) -> (f64, f64) {
    let ahlh = ch * xl;
    let alhh = cl * xh;
    let ahhh = ch * xh;
    let mut ahhl = fma(ch, xh, -ahhh);
    ahhl += alhh + ahlh;
    fasttwosum(ahhh, ahhl)
}

/// `polydd` of CORE-MATH: a double-double polynomial in a double-double
/// argument, whose last coefficient is added to `l` (the C's `*l`).
pub(super) fn polydd(xh: f64, xl: f64, c: &[[f64; 2]], l: f64) -> (f64, f64) {
    let mut i = c.len() - 1;
    let mut ch = c[i][0] + l;
    let mut cl = ((c[i][0] - ch) + l) + c[i][1];
    while i > 0 {
        i -= 1;
        (ch, cl) = muldd_acc(xh, xl, ch, cl);
        let th = ch + c[i][0];
        let tl = (c[i][0] - th) + ch;
        ch = th;
        cl += tl + c[i][1];
    }
    (ch, cl)
}

/// The correctly rounded arctangent of `x` (`cr_atan` of CORE-MATH).
pub fn atan(x: f64) -> f64 {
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
            return fma(b(0xbc90000000000000), x, x);
        }
        let x2 = x * x;
        let x3 = x * x2;
        let x4 = x2 * x2;
        let f = x3 * ((CH2[0] + x2 * CH2[1]) + x4 * (CH2[2] + x2 * CH2[3]));
        let epsp = f * b(0x3cd6000000000000);
        let epsm = f * b(0x3cc6000000000000);
        let ub = (f + epsp) + x;
        let lb = (f - epsm) + x;
        if ub == lb {
            return ub;
        }
        return as_atan_refine2(x, ub);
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
            return ah + al;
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
    let ub = (al + e) + ah;
    let lb = (al - e) + ah;
    if ub == lb {
        return ub;
    }
    as_atan_refine2(x, ub)
}
