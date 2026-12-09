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
// Source map: `EXCEPTIONS_POSITIVE` is the table `EXCEPTIONS_POSITIVE` of erfc.c (lines 1160-1188).

//! The exceptional cases of `cr_erfc_accurate` for 0 < x <= 0x1.b59ffb450828cp+0.

use crate::b;

// BEGIN GENERATED EXCEPTIONS_POSITIVE from erfc/erfc.c exceptions (tools/tables)
pub(super) const EXCEPTIONS_POSITIVE: [[f64; 3]; 29] = [
    [
        b(0x3c8c5bf891b4ef6b),
        b(0x3fefffffffffffff),
        b(0x3c8ffffffffffffe),
    ],
    [
        b(0x3cbfe777a3eb8d58),
        b(0x3feffffffffffffb),
        b(0x3c8ffffffffffffe),
    ],
    [
        b(0x3cd29c5b1f9ebd1e),
        b(0x3feffffffffffff5),
        b(0x3c8ffffffffffffe),
    ],
    [
        b(0x3cdd3ed8564296e6),
        b(0x3fefffffffffffef),
        b(0x3c8ffffffffffffe),
    ],
    [
        b(0x3ce3f0aac6733857),
        b(0x3fefffffffffffe9),
        b(0x3c8fffffffffffff),
    ],
    [
        b(0x3ce941e961c5253b),
        b(0x3fefffffffffffe3),
        b(0x3c8fffffffffffff),
    ],
    [
        b(0x3cee9327fd17121f),
        b(0x3fefffffffffffdd),
        b(0x3c8fffffffffffff),
    ],
    [
        b(0x3d9b71f3a10691d9),
        b(0x3fefffffffff0841),
        b(0xbc8ffffffffffffe),
    ],
    [
        b(0x3d9dc87cb831c792),
        b(0x3feffffffffef325),
        b(0x3c8fffffffffffff),
    ],
    [
        b(0x3db52b18fe8fbad1),
        b(0x3feffffffffd03a7),
        b(0xbc8ffffffffffffe),
    ],
    [
        b(0x3e3cf0ed5959b276),
        b(0x3feffffffbeafd79),
        b(0xbc8fffffffffffff),
    ],
    [
        b(0x3e46af79a30bbf3c),
        b(0x3feffffff999bdd3),
        b(0x3c8fffffffffffff),
    ],
    [
        b(0x3e5dd48360dd7824),
        b(0x3fefffffef2b8f0d),
        b(0x3c8fffffffffffff),
    ],
    [
        b(0x3e740757fba82477),
        b(0x3fefffffd2ccd30d),
        b(0xbc8fffffffffffff),
    ],
    [
        b(0x3f68bc46e0d85524),
        b(0x3fefe416cffa803d),
        b(0xbc8fffffffffffff),
    ],
    [
        b(0x3fbd4af8adb90116),
        b(0x3febe2e345c31801),
        b(0x395ea7fa18173ab8),
    ],
    [
        b(0x3fd3229110bf9d66),
        b(0x3fe5847806aef94b),
        b(0x3c8fffffffffffff),
    ],
    [
        b(0x3fea93059aabe4bc),
        b(0x3fcebfa1229d0dce),
        b(0x39499b4b80fd9415),
    ],
    [
        b(0x3febc466342a2296),
        b(0x3fcc2153a8529156),
        b(0xb94088fb70829f71),
    ],
    [
        b(0x3feeef77c6caae18),
        b(0x3fc5f61e96f60783),
        b(0xbc6ffffffffffffd),
    ],
    [
        b(0x3fefd5d9d8c9ef66),
        b(0x3fc468ba052c2fe0),
        b(0xb9603fa708a553b3),
    ],
    [
        b(0x3ff23c67ff8b8a0a),
        b(0x3fbb640be5efa2e3),
        b(0xb94b9a66b42d9160),
    ],
    [
        b(0x3ff3a013a3c71e92),
        b(0x3fb5329743c2c15c),
        b(0x3927766eb5263404),
    ],
    [
        b(0x3ff589bbd3ae5489),
        b(0x3fad2847b1409248),
        b(0x39457b4a906bc605),
    ],
    [
        b(0x3ff757fe152a87c9),
        b(0x3fa402acce35d833),
        b(0x393d38ccfa0c1d6b),
    ],
    [
        b(0x3ff7749479e598d3),
        b(0x3fa3891521afe3e3),
        b(0x3938b8423c82ad72),
    ],
    [
        b(0x3ff9a3a5f5f28f30),
        b(0x3f980040c25bab90),
        b(0xb93a8686704bdb14),
    ],
    [
        b(0x3ffa44869b34ea46),
        b(0x3f94bb609c105c2d),
        b(0xb929182dae766fc4),
    ],
    [
        b(0x3ffaf08ae30c9364),
        b(0x3f91ac47852096cb),
        b(0xbc3fffffffffffda),
    ],
];
// END GENERATED EXCEPTIONS_POSITIVE
