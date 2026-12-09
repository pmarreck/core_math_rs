// Correctly-rounded tangent function for binary64 value.
//
// Copyright (c) 2022-2025 Paul Zimmermann and Tom Hubrecht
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
// ExNative translated these tables into Rust from src/binary64/tan/tan.c of CORE-MATH at the pinned revision 4531625f19bbc37c122cb3a6d3084c00db98a70a.
// Source map: `SC` is the table `SC` of tan.c (lines 1144-1399), joined from its parts.

//! The table `SC[i]` of `cr_tan`: for each i, 0 <= i < 256, xi = i/2^11 + SC[i][0], and SC[i][1] and SC[i][2] approximate sin2pi(xi) and cos2pi(xi) with 53+15 bits of accuracy.

use super::tables_sc_1::SC_1;
use super::tables_sc_2::SC_2;
use super::tables_sc_3::SC_3;
use super::tables_sc_4::SC_4;
use crate::join;

/// The table, joined from its parts at compile time (a missing or extra row fails the build).
// BEGIN GENERATED SC from tan/tan.c SC (tools/tables)
pub(super) const SC: [[f64; 3]; 256] =
    join(&[&SC_1 as &[_], &SC_2 as &[_], &SC_3 as &[_], &SC_4 as &[_]]);
// END GENERATED SC
