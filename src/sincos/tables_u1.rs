// Correctly-rounded sincos for binary64 value.
//
// Copyright (c) 2026 Alexei Sibidanov <sibid@uvic.ca> and Paul Zimmermann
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
// ExNative translated these tables into Rust from src/binary64/sincos/sincos.c of CORE-MATH at the revision pinned in flake.nix.

//! `U1[j]` is `sh, sl, ch, cl`: the double-doubles `sh + sl` and `ch + cl` approximate sin(j pi/2^7) and cos(j pi/2^7), for 0 <= j < 128.

use super::tables_u1_1::U1_1;
use super::tables_u1_2::U1_2;
use crate::join;

/// The table `U1` of sincos/sincos.c.
// BEGIN GENERATED U1 from sincos/sincos.c U1 (tools/tables)
pub(super) const U1: [[f64; 4]; 128] = join(&[&U1_1 as &[_], &U1_2 as &[_]]);
// END GENERATED U1
