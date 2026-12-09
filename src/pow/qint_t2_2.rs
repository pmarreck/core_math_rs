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
// Source map: `T2_3_2` is rows 56 to 64 of the table `T2_3` of qint.h (lines 1447-1512).

//! The table `T2_3` of `cr_pow` (`qint.h`): `T2_3[i]` approximates 2^(i/2^12).
//! Part 2: rows 56 to 64.

use super::qint::{Qint, q};

// BEGIN GENERATED T2_3_2 from pow/qint.h T2_3 (tools/tables)
pub(super) const T2_3_2: [Qint; 9] = [
    q(
        0x813268922638ca8b,
        0x6846ad73a8d9027f,
        0x1163a8bcf6bffce3,
        0x2e1b37721d94b76,
        0,
        0x0,
    ),
    q(
        0x813801881d886f7b,
        0xe885724f14131286,
        0x9cea3c3530355654,
        0xf9c7f1fa9145fa7f,
        0,
        0x0,
    ),
    q(
        0x813d9abc2a3b9090,
        0x83768490519df895,
        0x605362ea89eb07d4,
        0x4794c4e3bcb98244,
        0,
        0x0,
    ),
    q(
        0x8143342e4f02c405,
        0x661b22b45e25de17,
        0xa82b3121936ae61d,
        0x91fe35aa6124aefb,
        0,
        0x0,
    ),
    q(
        0x8148cdde8e8ebdec,
        0xf11430fef78c6ee,
        0x932801def6b0fb,
        0x8aa35adbcc33b28e,
        0,
        0x0,
    ),
    q(
        0x814e67cceb90502c,
        0x99775205944eadc4,
        0x2555ab2151b96f7c,
        0x1ab6ca4ae6eda941,
        0,
        0x0,
    ),
    q(
        0x815401f968b86a87,
        0x7de463a40d18260,
        0xdc941f1fd7a051c0,
        0xdddfd0f8f59dec56,
        0,
        0x0,
    ),
    q(
        0x81599c6408b81a94,
        0x8f4a0b6748df795f,
        0x988da3f28bde163d,
        0x951855dd23786b9c,
        0,
        0x0,
    ),
    q(
        0x815f370cce408bc8,
        0xe2404468cfe5ab9f,
        0x4db5f07dc6319207,
        0x221ce2379e877086,
        0,
        0x0,
    ),
];
// END GENERATED T2_3_2
