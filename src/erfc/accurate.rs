//  Correctly-rounded complementary error function for the binary64 format
//
// Copyright (c) 2022-2026 Alexei Sibidanov, Paul Zimmermann, Tom Hubrecht and
// Claude-Pierre Jeannerod.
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
// ExNative translated this file into Rust from src/binary64/erfc/erfc.c of CORE-MATH at the pinned revision 4531625f19bbc37c122cb3a6d3084c00db98a70a.
// Source map: `cr_erfc_accurate` is lines 1124-1200 of erfc.c. Its three tables of exceptional cases (lines 1126-1145 and 1160-1190) are in `tables_exceptions_negative.rs` and `tables_exceptions_positive.rs`.

//! The accurate path of `cr_erfc`.

use super::asympt_accurate::erfc_asympt_accurate;
use super::erf::cr_erf_accurate;
use super::tables_exceptions_negative::EXCEPTIONS_NEGATIVE;
use super::tables_exceptions_positive::EXCEPTIONS_POSITIVE;
use crate::b;
use crate::rounding::dd::fasttwosum;
use crate::rounding::{Rounding, round_sum};

/// `cr_erfc_accurate`: the accurate path, every operation the C's in the mode `R`.
pub(super) fn cr_erfc_accurate<R: Rounding>(x: f64) -> f64 {
    if x < 0.0 {
        let mut i = 0;
        while i < 17 {
            if x == EXCEPTIONS_NEGATIVE[i][0] {
                return round_sum::<R>(EXCEPTIONS_NEGATIVE[i][1], EXCEPTIONS_NEGATIVE[i][2]);
            }
            i += 1;
        }
        let (h, l) = cr_erf_accurate::<R>(-x);
        let (h, t) = fasttwosum::<R>(1.0, h);
        let l = round_sum::<R>(t, l);
        round_sum::<R>(h, l) // erfc(x) = 1 + erf(-x)
    } else if x <= b(0x3ffb59ffb450828c) {
        // 0x1.b59ffb450828cp+0: erfc(x) >= 2^-6
        let mut i = 0;
        while i < 29 {
            if x == EXCEPTIONS_POSITIVE[i][0] {
                return round_sum::<R>(EXCEPTIONS_POSITIVE[i][1], EXCEPTIONS_POSITIVE[i][2]);
            }
            i += 1;
        }
        let (h, l) = cr_erf_accurate::<R>(x);
        let (h, t) = fasttwosum::<R>(1.0, -h);
        let l = round_sum::<R>(t, -l);
        round_sum::<R>(h, l) // erfc(x) = 1 - erf(x)
    } else {
        // now 0x1.b59ffb450828cp+0 < x < 0x1.b39dc41e48bfdp+4
        erfc_asympt_accurate::<R>(x)
    }
}
