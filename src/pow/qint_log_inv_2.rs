// Correctly-rounded power function for two binary64 values.
//
// Copyright (c) 2022, 2023 CERN and Inria
// Authors: Tom Hubrecht and Paul Zimmermann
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
// ExNative translated this table into Rust from src/binary64/pow/qint.h of CORE-MATH at the pinned revision 4531625f19bbc37c122cb3a6d3084c00db98a70a.
// Source map: `LOG_INV_3_2` is the table `LOG_INV_3_2` of qint.h (lines 1244-1374), joined from its parts.

//! The table `_LOG_INV_3_2` of `cr_pow` (`qint.h`): `LOG_INV_3_2[j-8128]` approximates -log(INVERSE_3_2[j-8128]).

use super::qint::Qint;
use super::qint_log_inv_2_1::LOG_INV_3_2_1;
use super::qint_log_inv_2_2::LOG_INV_3_2_2;
use super::qint_log_inv_2_3::LOG_INV_3_2_3;
use crate::join;

/// The table, joined from its parts at compile time (a missing or extra row fails the build).
// BEGIN GENERATED LOG_INV_3_2 from pow/qint.h _LOG_INV_3_2 (tools/tables)
pub(super) const LOG_INV_3_2: [Qint; 129] = join(&[
    &LOG_INV_3_2_1 as &[_],
    &LOG_INV_3_2_2 as &[_],
    &LOG_INV_3_2_3 as &[_],
]);
// END GENERATED LOG_INV_3_2
