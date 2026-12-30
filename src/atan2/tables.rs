// Correctly-rounded atan2 function for two binary64 values.
//
// Copyright (c) 2024-2026 Paul Zimmermann and Alexei Sibidanov
// Copyright (c) 2026 eth100tx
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
// ExNative translated these tables into Rust from src/binary64/atan2/atan2.c of CORE-MATH at the pinned revision 441f0ee772d5643ff21b223ebdaf320505302694.
// Source map: `T2` is `T2` of cr_atan2 (atan2.c lines 469-477), `F2` is `f2` (lines 478-511) and `O` is `O` (lines 512-516).

//! The tables of the fast path of `cr_atan2`.

use crate::b;

/// The 65 abscissas of the table: 0, 2^-6, 2^-5, and the multiples of 2^-3,
/// 2^-4 and so on, up to 1.
// BEGIN GENERATED T2 from atan2/atan2.c T2 (tools/tables)
pub(super) const T2: [f64; 65] = [
    b(0x0000000000000000),
    b(0x3f90000000000000),
    b(0x3fa0000000000000),
    b(0x3fa8000000000000),
    b(0x3fb0000000000000),
    b(0x3fb4000000000000),
    b(0x3fb8000000000000),
    b(0x3fbc000000000000),
    b(0x3fc0000000000000),
    b(0x3fc2000000000000),
    b(0x3fc4000000000000),
    b(0x3fc6000000000000),
    b(0x3fc8000000000000),
    b(0x3fca000000000000),
    b(0x3fcc000000000000),
    b(0x3fce000000000000),
    b(0x3fd0000000000000),
    b(0x3fd1000000000000),
    b(0x3fd2000000000000),
    b(0x3fd3000000000000),
    b(0x3fd4000000000000),
    b(0x3fd5000000000000),
    b(0x3fd6000000000000),
    b(0x3fd7000000000000),
    b(0x3fd8000000000000),
    b(0x3fd9000000000000),
    b(0x3fda000000000000),
    b(0x3fdb000000000000),
    b(0x3fdc000000000000),
    b(0x3fdd000000000000),
    b(0x3fde000000000000),
    b(0x3fdf000000000000),
    b(0x3fe0000000000000),
    b(0x3fe0800000000000),
    b(0x3fe1000000000000),
    b(0x3fe1800000000000),
    b(0x3fe2000000000000),
    b(0x3fe2800000000000),
    b(0x3fe3000000000000),
    b(0x3fe3800000000000),
    b(0x3fe4000000000000),
    b(0x3fe4800000000000),
    b(0x3fe5000000000000),
    b(0x3fe5800000000000),
    b(0x3fe6000000000000),
    b(0x3fe6800000000000),
    b(0x3fe7000000000000),
    b(0x3fe7800000000000),
    b(0x3fe8000000000000),
    b(0x3fe8800000000000),
    b(0x3fe9000000000000),
    b(0x3fe9800000000000),
    b(0x3fea000000000000),
    b(0x3fea800000000000),
    b(0x3feb000000000000),
    b(0x3feb800000000000),
    b(0x3fec000000000000),
    b(0x3fec800000000000),
    b(0x3fed000000000000),
    b(0x3fed800000000000),
    b(0x3fee000000000000),
    b(0x3fee800000000000),
    b(0x3fef000000000000),
    b(0x3fef800000000000),
    b(0x3ff0000000000000),
];
// END GENERATED T2

/// For each abscissa, atan of it as a double-double (low part first).
// BEGIN GENERATED F2 from atan2/atan2.c f2 (tools/tables)
pub(super) const F2: [[f64; 2]; 65] = [
    [b(0x0000000000000000), b(0x0000000000000000)],
    [b(0xbca95220c39d4dff), b(0x3f8fff555bbb7300)],
    [b(0x3ca2542779d776de), b(0x3f9ffd55bba97600)],
    [b(0xbca6061bbe3de53c), b(0x3fa7fb818430da40)],
    [b(0xbca639269b0da47e), b(0x3faff55bb72cfe00)],
    [b(0xbc84a7663af440f7), b(0x3fb3f59f0e7c55a0)],
    [b(0x3cad1824d59f9e13), b(0x3fb7ee182602f100)],
    [b(0x3c8bef71e5340b31), b(0x3fbbe39ebe6f07c0)],
    [b(0x3cab8cb225e627d0), b(0x3fbfd5ba9aac2f60)],
    [b(0x3cab92de9bac94c2), b(0x3fc1e1fafb043720)],
    [b(0xbc9d3cb89e62dafd), b(0x3fc3d6eee8c66270)],
    [b(0xbca882a55960087a), b(0x3fc5c9811e3ec270)],
    [b(0x3c91347b0b4f881d), b(0x3fc7b97b4bce5b00)],
    [b(0x3ca873d8079ed0d2), b(0x3fc9a6a8e96c8620)],
    [b(0x3c9022f621a5c1cb), b(0x3fcb90d7529260a0)],
    [b(0x3ca9c648d1534598), b(0x3fcd77d5df205730)],
    [b(0xbc94ea9238610a08), b(0x3fcf5b75f92c80e0)],
    [b(0x3ca2c5c8e721970d), b(0x3fd09dc597d86360)],
    [b(0x3c630ca4748b1bf9), b(0x3fd18bf5a30bf178)],
    [b(0xbca20ef9ba6dbf90), b(0x3fd278372057ef48)],
    [b(0x3cae69c5abb498d2), b(0x3fd362773707ebc8)],
    [b(0x3c9a8a86f0ea9311), b(0x3fd44aa436c2af08)],
    [b(0x3c9db5336feef7f0), b(0x3fd530ad9951cd48)],
    [b(0x3c99636a3aa3b840), b(0x3fd614840309cfe0)],
    [b(0x3c81ce2a8c848b74), b(0x3fd6f61941e4def0)],
    [b(0xbc84b1bbd1ea6db3), b(0x3fd7d5604b63b3f8)],
    [b(0xbca4925e8b916e0b), b(0x3fd8b24d394a1b28)],
    [b(0x3c79e6c988fd0a77), b(0x3fd98cd5454d6b18)],
    [b(0xbcaa49bd836a1700), b(0x3fda64eec3cc2400)],
    [b(0xbcaca3cf09c6b5f8), b(0x3fdb3a911da65c70)],
    [b(0xbc7cc1ce70934c34), b(0x3fdc0db4c94ec9f0)],
    [b(0x3c82e982ddf3872a), b(0x3fdcde53432c1350)],
    [b(0xbc82ea406ee84d0f), b(0x3fddac670561bb50)],
    [b(0xbcade35847c81979), b(0x3fde77eb7f175a38)],
    [b(0xbc6a3992dc382a23), b(0x3fdf40dd0b541418)],
    [b(0xbc8b32c949c9d593), b(0x3fe0039c73c1a40c)],
    [b(0xbc7d5b495f6349e6), b(0x3fe0657e94db30d0)],
    [b(0xbcaf34582f6255fe), b(0x3fe0c6145b5b43dc)],
    [b(0x3c9ed42511e3f11d), b(0x3fe1255d9bfbd2a8)],
    [b(0xbc91cef189ff9e7f), b(0x3fe1835a88be7c14)],
    [b(0xbc5928df287a668f), b(0x3fe1e00babdefeb4)],
    [b(0xbcae3bde360c7ddb), b(0x3fe23b71e2cc9e6c)],
    [b(0x3c9bd86313ce4fde), b(0x3fe2958e59308e30)],
    [b(0xbca8e8a85803cc1d), b(0x3fe2ee628406cbcc)],
    [b(0xbc977ef7641c777f), b(0x3fe345f01cce37bc)],
    [b(0x3cab73ef3389d02f), b(0x3fe39c391cd41718)],
    [b(0x3c7ecf8b492644f0), b(0x3fe3f13fb89e96f4)],
    [b(0x3cac1125fd3810c7), b(0x3fe445065b795b54)],
    [b(0x3ca2483350fe548b), b(0x3fe4978fa3269ee0)],
    [b(0x3c84a33dbeb3796c), b(0x3fe4e8de5bb6ec04)],
    [b(0xbca46edd2af69483), b(0x3fe538f57b890620)],
    [b(0xbca2bcb93b18b52a), b(0x3fe587d81f732fbc)],
    [b(0x3c60028e4bc5e7ca), b(0x3fe5d58987169b18)],
    [b(0x3caed487acaf1174), b(0x3fe6220d115d7b8c)],
    [b(0xbca2dd4dfd7d1777), b(0x3fe66d663923e088)],
    [b(0x3c92bfe3cf3b9d79), b(0x3fe6b798920b3d98)],
    [b(0xbc78c34d25aadef6), b(0x3fe700a7c5784634)],
    [b(0xbc9f426acf4d3bdb), b(0x3fe748978fba8e10)],
    [b(0xbcaafe57dd9ff230), b(0x3fe78f6bbd5d3160)],
    [b(0xbc954fbef0e862ab), b(0x3fe7d528289fa094)],
    [b(0x3c990227758b11ba), b(0x3fe819d0b7158a4c)],
    [b(0x3ca16b66e7fc8b8c), b(0x3fe85d69576cc2c4)],
    [b(0xbc855b9a5e177a1b), b(0x3fe89ff5ff57f1f8)],
    [b(0x3cac27cfaa9f7a14), b(0x3fe8e17aa99cc05c)],
    [b(0x3c81a62633145c07), b(0x3fe921fb54442d18)],
];
// END GENERATED F2

/// The multiples of pi/2 and pi (high and low part), by octant.
// BEGIN GENERATED O from atan2/atan2.c O (tools/tables)
pub(super) const O: [[f64; 2]; 8] = [
    [b(0x0000000000000000), b(0x0000000000000000)],
    [b(0x3ff921fb54442d18), b(0x3c91a62633145c07)],
    [b(0x0000000000000000), b(0x0000000000000000)],
    [b(0xbff921fb54442d18), b(0xbc91a62633145c07)],
    [b(0x400921fb54442d18), b(0x3ca1a62633145c07)],
    [b(0x3ff921fb54442d18), b(0x3c91a62633145c07)],
    [b(0xc00921fb54442d18), b(0xbca1a62633145c07)],
    [b(0xbff921fb54442d18), b(0xbc91a62633145c07)],
];
// END GENERATED O
