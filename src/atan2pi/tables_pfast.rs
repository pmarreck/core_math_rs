// Correctly-rounded atan2pi function for two binary64 values.
//
// Copyright (c) 2023-2025 Paul Zimmermann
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
// ExNative translated these tables into Rust from src/binary64/atan2pi/atan2pi.c of CORE-MATH at the revision pinned in flake.nix.

//! The tables of the port of atan2pi/atan2pi.c.

use super::tables_pfast_1::PFAST_1;
use super::tables_pfast_2::PFAST_2;
use super::tables_pfast_3::PFAST_3;
use crate::join;

/// The table `Pfast` of atan2pi/atan2pi.c.
// BEGIN GENERATED PFAST from atan2pi/atan2pi.c Pfast (tools/tables)
pub(super) const PFAST: [[f64; 10]; 65] =
    join(&[&PFAST_1 as &[_], &PFAST_2 as &[_], &PFAST_3 as &[_]]);
// END GENERATED PFAST
