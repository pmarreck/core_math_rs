// Correctly-rounded natural logarithm of the gamma function for binary64 value.
//
// Copyright (c) 2025 Alexei Sibidanov <sibid@uvic.ca>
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
// ExNative translated these tables into Rust from src/binary64/lgamma/lgamma.c of CORE-MATH at the revision pinned in flake.nix.

//! The corrections of the index of as_logd.

use crate::b;

/// The corrections of the index of as_logd.
// BEGIN GENERATED B from lgamma/lgamma.c B (tools/tables)
pub(super) const B: [(u16, i16); 32] = [
    (301, 27565),
    (7189, 24786),
    (13383, 22167),
    (18923, 19696),
    (23845, 17361),
    (28184, 15150),
    (31969, 13054),
    (35231, 11064),
    (37996, 9173),
    (40288, 7372),
    (42129, 5657),
    (43542, 4020),
    (44546, 2457),
    (45160, 962),
    (45399, -468),
    (45281, -1838),
    (44821, -3151),
    (44032, -4412),
    (42929, -5622),
    (41522, -6786),
    (39825, -7905),
    (37848, -8982),
    (35602, -10020),
    (33097, -11020),
    (30341, -11985),
    (27345, -12916),
    (24115, -13816),
    (20661, -14685),
    (16989, -15526),
    (13107, -16339),
    (9022, -17126),
    (4740, -17889),
];
// END GENERATED B

/// The first factors of the reduction of as_logd.
// BEGIN GENERATED R1 from lgamma/lgamma.c r1 (tools/tables)
pub(super) const R1: [f64; 33] = [
    b(0x3ff0000000000000),
    b(0x3fef508000000000),
    b(0x3feea4a000000000),
    b(0x3fedfca000000000),
    b(0x3fed582000000000),
    b(0x3fecb72000000000),
    b(0x3fec19a000000000),
    b(0x3feb7f8000000000),
    b(0x3feae8a000000000),
    b(0x3fea550000000000),
    b(0x3fe9c4a000000000),
    b(0x3fe9374000000000),
    b(0x3fe8ace000000000),
    b(0x3fe8258000000000),
    b(0x3fe7a12000000000),
    b(0x3fe71f8000000000),
    b(0x3fe6a0a000000000),
    b(0x3fe6248000000000),
    b(0x3fe5ab0000000000),
    b(0x3fe5342000000000),
    b(0x3fe4bfe000000000),
    b(0x3fe44e0000000000),
    b(0x3fe3dea000000000),
    b(0x3fe371a000000000),
    b(0x3fe3070000000000),
    b(0x3fe29ea000000000),
    b(0x3fe2388000000000),
    b(0x3fe1d48000000000),
    b(0x3fe172c000000000),
    b(0x3fe1130000000000),
    b(0x3fe0b56000000000),
    b(0x3fe059c000000000),
    b(0x3fe0000000000000),
];
// END GENERATED R1

/// The second factors of the reduction of as_logd.
// BEGIN GENERATED R2 from lgamma/lgamma.c r2 (tools/tables)
pub(super) const R2: [f64; 33] = [
    b(0x3ff0000000000000),
    b(0x3feffa7000000000),
    b(0x3feff4f000000000),
    b(0x3fefef6000000000),
    b(0x3fefe9e000000000),
    b(0x3fefe45000000000),
    b(0x3fefded000000000),
    b(0x3fefd94000000000),
    b(0x3fefd3c000000000),
    b(0x3fefce4000000000),
    b(0x3fefc8c000000000),
    b(0x3fefc34000000000),
    b(0x3fefbdc000000000),
    b(0x3fefb84000000000),
    b(0x3fefb2c000000000),
    b(0x3fefad4000000000),
    b(0x3fefa7c000000000),
    b(0x3fefa24000000000),
    b(0x3fef9cd000000000),
    b(0x3fef975000000000),
    b(0x3fef91e000000000),
    b(0x3fef8c6000000000),
    b(0x3fef86f000000000),
    b(0x3fef817000000000),
    b(0x3fef7c0000000000),
    b(0x3fef769000000000),
    b(0x3fef711000000000),
    b(0x3fef6ba000000000),
    b(0x3fef663000000000),
    b(0x3fef60c000000000),
    b(0x3fef5b5000000000),
    b(0x3fef55e000000000),
    b(0x3fef507000000000),
];
// END GENERATED R2

/// The logarithms of the first factors.
// BEGIN GENERATED L1 from lgamma/lgamma.c l1 (tools/tables)
pub(super) const L1: [[f64; 2]; 33] = [
    [b(0x0000000000000000), b(0x0000000000000000)],
    [b(0x3da9f5e440f128db), b(0x3f962d07ab000000)],
    [b(0xbda527d64b444fa3), b(0x3fa62f483d000000)],
    [b(0x3d83aff57187d0cf), b(0x3fb0a26721400000)],
    [b(0xbd64634c201e2b9c), b(0x3fb62e04bc000000)],
    [b(0xbdbd46364a8017c7), b(0x3fbbb9db70800000)],
    [b(0xbdb882b6acb3f696), b(0x3fc0a29f69c00000)],
    [b(0x3da5a5833aeff542), b(0x3fc368507da00000)],
    [b(0xbdb3876d32b0cbf5), b(0x3fc62e4116c00000)],
    [b(0x3daf5712171380e6), b(0x3fc8f41d56800000)],
    [b(0x3dbfc0b2e87a92c1), b(0x3fcbb98bc4c00000)],
    [b(0x3db44c7ceb2f93f2), b(0x3fce7f71f0800000)],
    [b(0x3daa147c39e44eba), b(0x3fd0a2bfe2c00000)],
    [b(0x3da36d8fc46707d1), b(0x3fd205afe0300000)],
    [b(0xbda0fd8155ea5850), b(0x3fd3685b58900000)],
    [b(0x3da8954f1c1b010f), b(0x3fd4cb42e1900000)],
    [b(0xbdb5d0bcd7fa4afa), b(0x3fd62e3e78c00000)],
    [b(0xbdbb0a96458bf187), b(0x3fd7912364700000)],
    [b(0x3dbc543eab5348b9), b(0x3fd8f42299600000)],
    [b(0xbda15143e5c177e1), b(0x3fda5711c7e00000)],
    [b(0x3d93be09bf52475c), b(0x3fdbb9c3ceb00000)],
    [b(0xbd79b3b32e71e21d), b(0x3fdd1cd255b00000)],
    [b(0xbd98f02175f93786), b(0x3fde7fb067100000)],
    [b(0xbdbc5fb374b7ddcf), b(0x3fdfe2980ec00000)],
    [b(0xbdb8e174c5571bbd), b(0x3fe0a2aef3500000)],
    [b(0x3dbfa33ff819b3ec), b(0x3fe15420d4900000)],
    [b(0x3d923d2634096ca6), b(0x3fe2058ca7900000)],
    [b(0x3d9c8afc264146b2), b(0x3fe2b7156ff00000)],
    [b(0x3dae21780abaa301), b(0x3fe3686c62000000)],
    [b(0x3db3d67aee28cdc4), b(0x3fe419f01cd00000)],
    [b(0x3dbccd8a77731be8), b(0x3fe4cb504d680000)],
    [b(0x3da0cc7dc4dbbcfd), b(0x3fe57cb333b80000)],
    [b(0x3db1cf79abc9e3b4), b(0x3fe62e42fef80000)],
];
// END GENERATED L1

/// The logarithms of the second factors.
// BEGIN GENERATED L2 from lgamma/lgamma.c l2 (tools/tables)
pub(super) const L2: [[f64; 2]; 32] = [
    [b(0x0000000000000000), b(0x0000000000000000)],
    [b(0x3db2ccace5b018a7), b(0x3f4641ef40000000)],
    [b(0xbdb88a5cd275513a), b(0x3f5623d3f0000000)],
    [b(0xbd90006a77b80a2d), b(0x3f60a45310000000)],
    [b(0x3d881a0ebe451dd0), b(0x3f6627a998000000)],
    [b(0x3da4297627f3b4ac), b(0x3f6bbc0150000000)],
    [b(0x3dbafb8521676db1), b(0x3f70a0a0c8000000)],
    [b(0x3db080b4c8bf43ca), b(0x3f736bc4a0000000)],
    [b(0x3dabbcdc4ef244f5), b(0x3f762f5a48000000)],
    [b(0xbdbeb4354215c794), b(0x3f78f36a44000000)],
    [b(0xbdb020c23741371b), b(0x3f7bb7f4b8000000)],
    [b(0xbdbff1289819f095), b(0x3f7e7cf9d4000000)],
    [b(0x3db9b1383de1a3f4), b(0x3f80a13cde000000)],
    [b(0x3d97fa1788e44213), b(0x3f82043a52000000)],
    [b(0x3daf22c04fdaaa38), b(0x3f83677558000000)],
    [b(0xbdbd9828c736de23), b(0x3f84caee08000000)],
    [b(0xbdb41b9d79946440), b(0x3f862ea474000000)],
    [b(0x3dbaced891ec8e07), b(0x3f879298b2000000)],
    [b(0xbdbe4c5365e893ff), b(0x3f88f2be4e000000)],
    [b(0x3dbe8d32fe7dc6f5), b(0x3f8a572dbe000000)],
    [b(0xbdb3bf707f8ee0b7), b(0x3f8bb7cd50000000)],
    [b(0xbdbc60b95a619b91), b(0x3f8d1cb84a000000)],
    [b(0x3da64cbc2b83b45c), b(0x3f8e7dd224000000)],
    [b(0xbda68543f75f32c6), b(0x3f8fe338fc000000)],
    [b(0x3db421a5be17c2ec), b(0x3f90a266bb000000)],
    [b(0xbdaf6b329a1da537), b(0x3f91534f84000000)],
    [b(0xbda9a217f361c264), b(0x3f92065ff9000000)],
    [b(0x3d73856e49eac8dd), b(0x3f92b78651000000)],
    [b(0x3d8c6c3e72a945a1), b(0x3f9368cb54000000)],
    [b(0xbdbdcfdc96d3a1c6), b(0x3f941a2f0d000000)],
    [b(0x3d9a0da4813daf37), b(0x3f94cbb185000000)],
    [b(0x3dbb4d3084ac1ad1), b(0x3f957d52c8000000)],
];
// END GENERATED L2

/// The coefficients of as_logd.
// BEGIN GENERATED LOG_C from lgamma/lgamma.c c (tools/tables)
pub(super) const LOG_C: [f64; 4] = [
    b(0xbfdfffffffffffd3),
    b(0x3fd55555555543d5),
    b(0xbfd000002bb2d74e),
    b(0x3fc999a692c56e4e),
];
// END GENERATED LOG_C
