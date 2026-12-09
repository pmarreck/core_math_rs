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
// Source map: `EXCEPTIONS_NEGATIVE` is the table `EXCEPTIONS_NEGATIVE` of erfc.c (lines 1131-1147).

//! The exceptional cases of `cr_erfc_accurate` for x < 0.

use crate::b;

// BEGIN GENERATED EXCEPTIONS_NEGATIVE from erfc/erfc.c exceptions (tools/tables)
pub(super) const EXCEPTIONS_NEGATIVE: [[f64; 3]; 17] = [
    [
        b(0xbc9c5bf891b4ef6b),
        b(0x3ff0000000000001),
        b(0xbc9fffffffffffff),
    ],
    [
        b(0xbccfe777a3eb8d58),
        b(0x3ff0000000000005),
        b(0xbc9fffffffffffff),
    ],
    [
        b(0xbced3ed8564296e6),
        b(0x3ff0000000000011),
        b(0xbc9fffffffffffff),
    ],
    [
        b(0xbce29c5b1f9ebd1e),
        b(0x3ff000000000000b),
        b(0xbc9fffffffffffff),
    ],
    [
        b(0xbcfe9327fd17121f),
        b(0x3ff0000000000023),
        b(0xbc9fffffffffffff),
    ],
    [
        b(0xbcf941e961c5253b),
        b(0x3ff000000000001d),
        b(0xbc9fffffffffffff),
    ],
    [
        b(0xbcf3f0aac6733857),
        b(0x3ff0000000000017),
        b(0xbc9fffffffffffff),
    ],
    [
        b(0xbdadc87cb831c792),
        b(0x3ff0000000010cdb),
        b(0xbc9fffffffffffff),
    ],
    [
        b(0xbdab71f3a10691d9),
        b(0x3ff000000000f7bf),
        b(0xbc9fffffffffffff),
    ],
    [
        b(0xbdfcea935ba73f4c),
        b(0x3ff000000020a0e9),
        b(0x3c9fffffffffffff),
    ],
    [
        b(0xbe6abaf3b436049e),
        b(0x3ff000000f14b8e3),
        b(0x3c9fffffffffffff),
    ],
    [
        b(0xbecd4c18d3599cbe),
        b(0x3ff0000421de806f),
        b(0xbc9fffffffffffff),
    ],
    [
        b(0xbf0607b67e03b83b),
        b(0x3ff00031b7780fe5),
        b(0xbc9fffffffffffff),
    ],
    [
        b(0xbf34a943c917ed26),
        b(0x3ff0017504bc67c1),
        b(0x3c9fffffffffffff),
    ],
    [
        b(0xbf6106c2cd5ea6c3),
        b(0x3ff0099b29fab8cf),
        b(0x3c9fffffffffffff),
    ],
    [
        b(0xbfbd4af8adb90116),
        b(0x3ff20e8e5d1e73ff),
        b(0x3c9ffffffffffffe),
    ],
    [
        b(0xbfff9a4a209ca0e4),
        b(0x3fffeaa166e384c9),
        b(0x3c9ffffffffffffe),
    ],
];
// END GENERATED EXCEPTIONS_NEGATIVE
