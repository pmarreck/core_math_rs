// Correctly-rounded sine function for binary64 value.
//
// Copyright (c) 2026 Paul Zimmermann and Alexei Sibidanov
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
// ExNative translated these tables into Rust from src/binary64/sin/sin.c of CORE-MATH at the pinned revision 4531625f19bbc37c122cb3a6d3084c00db98a70a.
// Source map: `U2` is the table `U2` of sin.c (lines 433-560), joined from its parts.

//! `U2[j]` is `sh, sl, ch, cl`: the double-doubles `sh + sl` and `ch + cl` approximate sin(j pi/2^14) and cos(j pi/2^14), for 0 <= j < 128.

use super::tables_u2_1::U2_1;
use super::tables_u2_2::U2_2;
use crate::join;

/// The table, joined from its parts at compile time (a missing or extra row fails the build).
// BEGIN GENERATED U2 from sin/sin.c U2 (tools/tables)
pub(super) const U2: [[f64; 4]; 128] = join(&[&U2_1 as &[_], &U2_2 as &[_]]);
// END GENERATED U2
