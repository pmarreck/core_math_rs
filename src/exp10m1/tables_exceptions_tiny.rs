// Correctly-rounded exp10m1 function for binary64 value.
//
// Copyright (c) 2022-2025 Paul Zimmermann, Tom Hubrecht and Claude-Pierre Jeannerod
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
// ExNative translated these tables into Rust from src/binary64/exp10m1/exp10m1.c of CORE-MATH at the revision pinned in flake.nix.

//! The tables of the port of exp10m1/exp10m1.c.

use super::tables_exceptions_tiny_1::EXCEPTIONS_TINY_1;
use super::tables_exceptions_tiny_2::EXCEPTIONS_TINY_2;
use crate::join;

/// The table `exceptions` of exp10m1/exp10m1.c.
// BEGIN GENERATED EXCEPTIONS_TINY from exp10m1/exp10m1.c exceptions (tools/tables)
pub(super) const EXCEPTIONS_TINY: [[f64; 3]; 145] =
    join(&[&EXCEPTIONS_TINY_1 as &[_], &EXCEPTIONS_TINY_2 as &[_]]);
// END GENERATED EXCEPTIONS_TINY
