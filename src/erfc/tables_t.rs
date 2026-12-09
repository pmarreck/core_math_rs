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
// Source map: `T` is the table `T` of erfc.c (lines 689-694).

//! The table `T` of `erfc_asympt_fast`: polynomials for erfc(1/x)*exp(1/x^2).

use crate::b;

// BEGIN GENERATED T from erfc/erfc.c T (tools/tables)
pub(super) const T: [[f64; 13]; 6] = [
    [
        b(0x3fe20dd750429b6d),
        b(0x3c61a1feb75a48a8),
        b(0xbfd20dd750429b6c),
        b(0x3fdb14c2f863e403),
        b(0xbff0ecf9db3af35d),
        b(0x400d9eb53ca6eeed),
        b(0xc030a945830d95c8),
        b(0x4056e8a963e2f1f5),
        b(0xc0829b7ccc8f396f),
        b(0x40b15e716e83c27e),
        b(0xc0e1cfdcfbcaf22a),
        b(0x4111986cc7a7e8fe),
        b(0xc1371f7540590a91),
    ], // asympt0.sollya, [0x1.2ce37fb080c7dp-5,0x1.d5p-4], 2^-74.788, |p'/p| < 27.2
    [
        b(0x3fe20dd750429ae7),
        b(0x3c863da89e801fd4),
        b(0xbfd20dd750400795),
        b(0x3fdb14c2f57c490c),
        b(0xbff0ecf95c8c9014),
        b(0x400d9e981f2321ef),
        b(0xc030a81482de1506),
        b(0x4056d662420a604b),
        b(0xc08233c96fff7772),
        b(0x40af5d62018d3e37),
        b(0xc0d9ae55e9554450),
        b(0x410052901e10d139),
        b(0xc1166465df1385f0),
    ], // asympt1.sollya, [0x1.d5p-4,0x1.59da6ca291ba6p-3], 2^-72.938, |p'/p| < 8.63
    [
        b(0x3fe20dd75041e3fc),
        b(0xbc7c9b491c4920fc),
        b(0xbfd20dd74e5f1526),
        b(0x3fdb14c1d35a40e0),
        b(0xbff0ecdecd30e86b),
        b(0x400d9b4e7f725263),
        b(0xc030958b5ca8fb39),
        b(0x40563e3179bf609c),
        b(0xc0806bbd1cd2d0fd),
        b(0x40a7b66eb6d1d2f2),
        b(0xc0cce5a4b1afab75),
        b(0x40e8b5c6ae6f773c),
        b(0xc0f5475860326f86),
    ], // asympt2.sollya, [0x1.59da6ca291ba6p-3,0x1.bcp-3], 2^-72.15, |p'/p| < 5.77
    [
        b(0x3fe20dd75025cfe9),
        b(0x3c55a92eef32fb20),
        b(0xbfd20dd71eb9d4e7),
        b(0x3fdb14af4c25db28),
        b(0xbff0ebc78a22b3d8),
        b(0x400d85287a0b3399),
        b(0xc03045f751e5ca1d),
        b(0x4054a0d87ddea589),
        b(0xc07ac6a0981d1eee),
        b(0x409f44822f567956),
        b(0xc0bcba372de71349),
        b(0x40d1a4a19f550ca4),
        b(0xc0d52a580455ed79),
    ], // asympt3.sollya, [0x1.bcp-3,0x1.0cp-2], 2^-71.804, |p'/p| < 4.42
    [
        b(0x3fe20dd74eb31d84),
        b(0xbc439c4054b7c090),
        b(0xbfd20dd561af98c4),
        b(0x3fdb1435165d9df1),
        b(0xbff0e6b60308e940),
        b(0x400d3ce30c140882),
        b(0xc02f2083e404c299),
        b(0x40520f113d89b42a),
        b(0xc0741433ebd89f19),
        b(0x4092f35b6a3154f6),
        b(0xc0ab020a4313cf3b),
        b(0x40b90f07e92da7ee),
        b(0xc0b6565e1d7665c3),
    ], // asympt4.sollya, [0x1.0cp-2,0x1.38p-2], 2^-71.811, |p'/p| < 3.60
    [
        b(0x3fe20dd744b3517b),
        b(0xbc6f77ab25e01ab4),
        b(0xbfd20dcc62ec4024),
        b(0x3fdb125bfa4f66c1),
        b(0xbff0d80e65381970),
        b(0x400ca11fbcfa65b2),
        b(0xc02cd9eaffb88315),
        b(0x404e010db42e0da7),
        b(0xc06c5c85250ef6a3),
        b(0x4085e118d9c1eeaf),
        b(0xc098d74be13d3d30),
        b(0x40a211b1b2b5ac83),
        b(0xc09900be759fc663),
    ], // asympt5.sollya, [0x1.38p-2,0x1.63p-2], 2^-71.841, |p'/p| < 3.04
];
// END GENERATED T
