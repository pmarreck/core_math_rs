// Correctly-rounded acospi of binary64 value.
//
// Copyright (c) 2021-2023 Paul Zimmermann and Tom Hubrecht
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
// ExNative translated these tables into Rust from src/binary64/acospi/acospi.c of CORE-MATH at the revision pinned in flake.nix.

//! The tables of the port of acospi/acospi.c.

use super::tables_t2_1::T2_1;
use super::tables_t2_2::T2_2;
use super::tables_t2_3::T2_3;
use super::tables_t2_4::T2_4;
use super::tables_t2_5::T2_5;
use super::tables_t2_6::T2_6;
use super::tables_t2_7::T2_7;
use crate::join;

/// The table `T2` of acospi/acospi.c.
// BEGIN GENERATED T2 from acospi/acospi.c T2 (tools/tables)
#[allow(clippy::large_const_arrays)]
pub(super) const T2: [[f64; 21]; 128] = join(&[
    &T2_1 as &[_],
    &T2_2 as &[_],
    &T2_3 as &[_],
    &T2_4 as &[_],
    &T2_5 as &[_],
    &T2_6 as &[_],
    &T2_7 as &[_],
]);
// END GENERATED T2
