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
// Source map: `T1_3_2` is rows 56 to 64 of the table `T1_3` of qint.h (lines 1378-1443).

//! The table `T1_3` of `cr_pow` (`qint.h`): `T1_3[i]` approximates 2^(i/64).
//! Part 2: rows 56 to 64.

use super::qint::{Qint, q};

// BEGIN GENERATED T1_3_2 from pow/qint.h T1_3 (tools/tables)
pub(super) const T1_3_2: [Qint; 9] = [
    q(
        0xe8396a503c4bdc68,
        0x791790d0ac70c7dd,
        0xfe312f84fa665204,
        0x3a1c6473409c261d,
        0,
        0x0,
    ),
    q(
        0xeac0c6e7dd24392e,
        0xd02d75b3706e54fa,
        0xc4faace043b7f91c,
        0x17d8d1e8ca31880b,
        0,
        0x0,
    ),
    q(
        0xed4f301ed9942b84,
        0x600d2db6a64bfb12,
        0x3787630a764ae4c9,
        0xc8e7c95b06416e6d,
        0,
        0x0,
    ),
    q(
        0xefe4b99bdcdaf5cb,
        0x46561cf6948db912,
        0xd4a277eaddaa925c,
        0x9392870834f21a53,
        0,
        0x0,
    ),
    q(
        0xf281773c59ffb139,
        0xe8980a9cc8f47a4b,
        0x2cf0b49df0bd70e9,
        0x7c43b0ea5d43228d,
        0,
        0x0,
    ),
    q(
        0xf5257d152486cc2c,
        0x7b9d0c7aed980fc3,
        0x6f510308677709f5,
        0xbdd80329364aa2a0,
        0,
        0x0,
    ),
    q(
        0xf7d0df730ad13bb8,
        0xfe90d496d60fb6ea,
        0xe914ffb4723793f1,
        0xef6797b5a11efb7c,
        0,
        0x0,
    ),
    q(
        0xfa83b2db722a033a,
        0x7c25bb14315d7fcc,
        0x8006fe21a95d14dc,
        0x4844b29bf4af18e8,
        0,
        0x0,
    ),
    q(
        0xfd3e0c0cf486c174,
        0x853f3a5931e0ee03,
        0x61b7bb285a60791,
        0x9d2285b6754edd61,
        0,
        0x0,
    ),
];
// END GENERATED T1_3_2
