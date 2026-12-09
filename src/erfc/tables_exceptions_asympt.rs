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
// Source map: `EXCEPTIONS_ASYMPT` is the table `EXCEPTIONS_ASYMPT` of erfc.c (lines 1012-1033).

//! The exceptional cases of `erfc_asympt_accurate`, sorted by ascending argument: the argument and erfc of it as a sum of two doubles.

use crate::b;

// BEGIN GENERATED EXCEPTIONS_ASYMPT from erfc/erfc.c exceptions (tools/tables)
pub(super) const EXCEPTIONS_ASYMPT: [[f64; 3]; 22] = [
    [
        b(0x3ffb8940788b825d),
        b(0x3f8e97eaf1080bff),
        b(0x39438836346525ea),
    ],
    [
        b(0x3ffbb1ef58eda440),
        b(0x3f8d6d259cb81801),
        b(0x38d387cbdb500a5e),
    ],
    [
        b(0x3ffd1e19af184c6e),
        b(0x3f849bf1937979ed),
        b(0x38fc1b55587c1381),
    ],
    [
        b(0x4000ca37ce17afa6),
        b(0x3f688cc1284157f5),
        b(0x3876fd53d489a2c1),
    ],
    [
        b(0x4001cb6b0f91a4cc),
        b(0x3f5b2639c7a46899),
        b(0x38df8111f4b0ab0f),
    ],
    [
        b(0x40037994c710a4d2),
        b(0x3f42df150139d8ea),
        b(0x38dd46afcc145630),
    ],
    [
        b(0x40076957728f1f31),
        b(0x3f0251dea1afe1ad),
        b(0xb88155995aa5bae6),
    ],
    [
        b(0x4007fa5439251a75),
        b(0x3ef7923ec231992d),
        b(0xb8674f633ea13fec),
    ],
    [
        b(0x4008966f65d9a1a1),
        b(0x3eed01a8497b522d),
        b(0x386c935c97d5bfe4),
    ],
    [
        b(0x40116ffd71e2d8c6),
        b(0x3e0834e2899c5506),
        b(0xb78b7516e4549528),
    ],
    [
        b(0x401651c78cec84f6),
        b(0x3ceaf9d1df8b5e80),
        b(0xb66fe39e86292256),
    ],
    [
        b(0x4019f4a466c51bb5),
        b(0x3bea3d059f3770b9),
        b(0x3583f16dde099b74),
    ],
    [
        b(0x401a8fb2b7ef1f80),
        b(0x3bbc1b9f4cda246b),
        b(0x3546fce2e1cae1a5),
    ],
    [
        b(0x401ef72633933d36),
        b(0x3a4aee3861d8657e),
        b(0xb3d00ca47f3ced2a),
    ],
    [
        b(0x402164f857d1749c),
        b(0x38de35102e39e989),
        b(0x32432b4c82bbb9e3),
    ],
    [
        b(0x4024a42b163f7a7d),
        b(0x361183d60a1f7e3c),
        b(0xb2bfffffffffffff),
    ],
    [
        b(0x40277d0f07e113dc),
        b(0x3338b93f18b3cdc6),
        b(0x2cc6ffd370fba52a),
    ],
    [
        b(0x402a631d4bc7f56b),
        b(0x2ff3f07281bb43ae),
        b(0xaca0000000000000),
    ],
    [
        b(0x4031b2588f5d972e),
        b(0x2362923609150ff0),
        b(0xa00ffffffffffffd),
    ],
    [
        b(0x4031d41cb671cad3),
        b(0x22f5c4d8d179be8c),
        b(0x9f9fffffffffffff),
    ],
    [
        b(0x403391f434b53d18),
        b(0x1d144e8c50fa25e9),
        b(0x96915aa7b49bc597),
    ],
    [
        b(0x40348de452fb1a15),
        b(0x1983c2a1264045ad),
        b(0x162fffffffffffff),
    ],
];
// END GENERATED EXCEPTIONS_ASYMPT
