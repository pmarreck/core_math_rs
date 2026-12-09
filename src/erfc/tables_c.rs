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
// ExNative translated these tables into Rust from src/binary64/erfc/erfc.c of CORE-MATH at the pinned revision 4531625f19bbc37c122cb3a6d3084c00db98a70a.
// Source map: `C` is the table `C` of erfc.c (lines 99-192), joined from its parts.

//! The table `C` of the fast path of `cr_erf_fast` in `cr_erfc`: for 1 <= i < 95, `C[i-1]` is a degree-10 polynomial approximation of erf(i/16+1/32+x) for -1/32 <= x <= 1/32.

use super::tables_c_1::C_1;
use super::tables_c_2::C_2;
use super::tables_c_3::C_3;
use super::tables_c_4::C_4;
use crate::join;

/// The table, joined from its parts at compile time (a missing or extra row fails the build).
// BEGIN GENERATED C from erfc/erfc.c C (tools/tables)
pub(super) const C: [[f64; 13]; 94] =
    join(&[&C_1 as &[_], &C_2 as &[_], &C_3 as &[_], &C_4 as &[_]]);
// END GENERATED C
