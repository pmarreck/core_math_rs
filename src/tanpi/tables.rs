// Correctly-rounded tangent function for binary64 half-revolution arguments
//
// Copyright (c) 2023-2025 Alexei Sibidanov.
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
// ExNative translated these tables into Rust from src/binary64/tanpi/tanpi.c of CORE-MATH at the revision pinned in flake.nix.

//! The tables of the port of tanpi/tanpi.c.

use crate::b;

/// The table `db` of tanpi/tanpi.c.
// BEGIN GENERATED DB from tanpi/tanpi.c db (tools/tables)
pub(super) const DB: [[f64; 3]; 49] = [
    [
        b(0x3c8b44453e2404e7),
        b(0x3ca56a4aa740a5a7),
        b(0x3940000000000000),
    ],
    [
        b(0x3c945435c15060dc),
        b(0x3cafeec101084f24),
        b(0xb940000000000000),
    ],
    [
        b(0x3c9ac84c88f979a2),
        b(0x3cb508ecb38f52f9),
        b(0x3950000000000000),
    ],
    [
        b(0x3c9b44453e2404e7),
        b(0x3cb56a4aa740a5a7),
        b(0x3950000000000000),
    ],
    [
        b(0x3cb5f095755008f0),
        b(0x3cd13b412ea2182d),
        b(0x3970000000000000),
    ],
    [
        b(0x3cf736d8818a1ef3),
        b(0x3d123b8007cd2448),
        b(0xb9b0000000000000),
    ],
    [
        b(0x3cfc7c00d31634a6),
        b(0x3d165f203d6bb18e),
        b(0x39b0000000000000),
    ],
    [
        b(0x3d2df6d9f7748fae),
        b(0x3d4788ac313fc061),
        b(0x39e0000000000000),
    ],
    [
        b(0x3d3292b56d105932),
        b(0x3d4d2cadcfe9f85f),
        b(0xb9e0000000000000),
    ],
    [
        b(0x3d345a65501d94d3),
        b(0x3d4ff878736a1bcd),
        b(0x39e0000000000000),
    ],
    [
        b(0x3d4e4a84b3095d13),
        b(0x3d67ca626cfcf410),
        b(0xba00000000000000),
    ],
    [
        b(0x3d59eb0b7b0519da),
        b(0x3d745b26ebd51c87),
        b(0x3a10000000000000),
    ],
    [
        b(0x3d61d0798b3403eb),
        b(0x3d7bfb93b8757f7c),
        b(0xba10000000000000),
    ],
    [
        b(0x3d905d3aa746e163),
        b(0x3da9b46cfb0f10ca),
        b(0x3a40000000000000),
    ],
    [
        b(0x3dbd3f710390db87),
        b(0x3dd6f89f6df8258d),
        b(0x3a70000000000000),
    ],
    [
        b(0x3dd9e2371e233d1b),
        b(0x3df45437a2ebe657),
        b(0x3a90000000000000),
    ],
    [
        b(0x3df386de1f01225a),
        b(0x3e0eac33f52580c1),
        b(0x3aa0000000000000),
    ],
    [
        b(0x3e1520cc578bf7cc),
        b(0x3e30980f68058c7f),
        b(0xbad0000000000000),
    ],
    [
        b(0x3e8a5bdf2b61615b),
        b(0x3ea4b3c41e10a1d4),
        b(0x3b40000000000000),
    ],
    [
        b(0x3e8ed835e8ecc245),
        b(0x3ea839ab56b14ffd),
        b(0x3b40000000000000),
    ],
    [
        b(0x3e95b79e364c2d17),
        b(0x3eb10e838704c63d),
        b(0x3b50000000000000),
    ],
    [
        b(0x3eaa96d0004e5b8b),
        b(0x3ec4e20edbb1c21b),
        b(0x3b60000000000000),
    ],
    [
        b(0x3ed7b544ccbafe6a),
        b(0x3ef29ecae32f9ca3),
        b(0x3b90000000000000),
    ],
    [
        b(0x3efa2f422a07a3d4),
        b(0x3f1490ba1569549f),
        b(0x3bb0000000000000),
    ],
    [
        b(0x3f0ee10ecdb9b092),
        b(0x3f28409e333ea2e8),
        b(0xbbc0000000000000),
    ],
    [
        b(0x3f0ee3f52b4af0dc),
        b(0x3f2842e540b07ac1),
        b(0x3bc0000000000000),
    ],
    [
        b(0x3f21c2dc0a9340ef),
        b(0x3f3be630d1090fe6),
        b(0x3bd0000000000000),
    ],
    [
        b(0x3f275fdc341dc7a1),
        b(0x3f425bb6997b4387),
        b(0xbbe0000000000000),
    ],
    [
        b(0x3f3a572fa6b3d117),
        b(0x3f54b016bd111ed5),
        b(0xbbf0000000000000),
    ],
    [
        b(0x3f4a537a6de092a1),
        b(0x3f64ad2f60d5240b),
        b(0x3c00000000000000),
    ],
    [
        b(0x3f4db74ba716abb6),
        b(0x3f6756c5a7eec959),
        b(0x3c00000000000000),
    ],
    [
        b(0x3f55d89dc03193cd),
        b(0x3f712874c9307181),
        b(0xbc10000000000000),
    ],
    [
        b(0x3f854ae0fa9f24b9),
        b(0x3fa0baa21da88501),
        b(0xbc40000000000000),
    ],
    [
        b(0x3f88582f89424fce),
        b(0x3fa321061924ca03),
        b(0x3c40000000000000),
    ],
    [
        b(0x3f914fc0e0c2dace),
        b(0x3fab37ef5831a537),
        b(0x3c40000000000000),
    ],
    [
        b(0x3fa309ce21202cca),
        b(0x3fbe0ac5527e7f0d),
        b(0x3c50000000000000),
    ],
    [
        b(0x3fabb6715a0b1f81),
        b(0x3fc5fa4b5e7ce93f),
        b(0x3c60000000000000),
    ],
    [
        b(0x3fb1e38ee7c71b98),
        b(0x3fcc8f62be40c3a1),
        b(0xbc60000000000000),
    ],
    [
        b(0x3fb983c8c74ade5d),
        b(0x3fd4b88c3e5b04d0),
        b(0x3c70000000000000),
    ],
    [
        b(0x3fba334561b8192c),
        b(0x3fd5513de069862b),
        b(0x3c70000000000000),
    ],
    [
        b(0x3fba33741abea942),
        b(0x3fd55166a4d7d836),
        b(0x3c70000000000000),
    ],
    [
        b(0x3fbc176d0b4666d3),
        b(0x3fd6fb0d2df2ae41),
        b(0x3c70000000000000),
    ],
    [
        b(0x3fcca50e673ede6b),
        b(0x3feb1ed1cc270a2d),
        b(0x3c80000000000000),
    ],
    [
        b(0x3fcdf3c63292f1f3),
        b(0x3fecef531bfb44bf),
        b(0xbc80000000000000),
    ],
    [
        b(0x3fcf551afda4c896),
        b(0x3feef7dd0e5c6350),
        b(0x3c80000000000000),
    ],
    [
        b(0x3fd8b9be647e02a9),
        b(0x4005717df9abccd3),
        b(0x3ca0000000000000),
    ],
    [
        b(0x3fdb648e5b0804da),
        b(0x40116265f83e8121),
        b(0xbcb0000000000000),
    ],
    [
        b(0x3fddd9d1ecffc9a0),
        b(0x4022e342ca2440ee),
        b(0x3cc0000000000000),
    ],
    [
        b(0x3fdee846d3680301),
        b(0x4032a04fa64d35ff),
        b(0x3cd0000000000000),
    ],
];
// END GENERATED DB

/// The table `T` of tanpi/tanpi.c.
// BEGIN GENERATED T from tanpi/tanpi.c T (tools/tables)
pub(super) const T: [[f64; 2]; 32] = [
    [b(0x0000000000000000), b(0x0000000000000000)],
    [b(0x3bfada13ceebab9d), b(0x3fa927278a3b1162)],
    [b(0x3c587d054f689d7a), b(0x3fb936bb8c5b2da2)],
    [b(0x3c52cfb5a746f62c), b(0x3fc2fcac73a60640)],
    [b(0x3c2ef5d367441946), b(0x3fc975f5e0553158)],
    [b(0x3c65a6d6c3c8b6a7), b(0x3fd007fa758626ae)],
    [b(0xbc6d704d1bfdb6e8), b(0x3fd36a08355c63dc)],
    [b(0x3c678e945dc3913c), b(0x3fd6e649f7d78649)],
    [b(0x3c708b2fb1366ea9), b(0x3fda827999fcef32)],
    [b(0x3c741522f15e53c5), b(0x3fde450e0d273e7a)],
    [b(0xbc8e564bcd1e635d), b(0x3fe11ab7190834ec)],
    [b(0xbc810b4421e6a4f8), b(0x3fe32e1889047ffd)],
    [b(0x3c87a8c52172b675), b(0x3fe561b82ab7f990)],
    [b(0xbc8aa7538e44e996), b(0x3fe7bb99ed2990cf)],
    [b(0xbc7a6db80fe796fe), b(0x3fea43002ae42850)],
    [b(0x3c78dcad85e60fbe), b(0x3fed00cbc7384d2e)],
    [b(0x0000000000000000), b(0x3ff0000000000000)],
    [b(0x3c9946cc0b66979f), b(0x3ff1a73d55278c4b)],
    [b(0xbc787e5ad9735569), b(0x3ff37efd8d87607e)],
    [b(0x3c86a085e3bc3af6), b(0x3ff592d11142fa55)],
    [b(0x3c9419fa6954928f), b(0x3ff7f218e25a7461)],
    [b(0xbc7b6fb77846d763), b(0x3ffab1c35d8a74ea)],
    [b(0x3c80fb3e75c7098e), b(0x3ffdef13b73c1406)],
    [b(0x3c97ce6cb463c972), b(0x4000ea21d716fbf7)],
    [b(0x3ca21165f626cdd5), b(0x4003504f333f9de6)],
    [b(0x3c7aca947bfb1dcc), b(0x40065bc6cc825147)],
    [b(0xbc9b7a14d0d691be), b(0x400a5f59e90600dd)],
    [b(0xbc889fcd637fbf3b), b(0x400ff01305ecd8dc)],
    [b(0x3c810706fed37f0e), b(0x40141bfee2424771)],
    [b(0xbcaae397239c5a0d), b(0x401af73f4ca3310f)],
    [b(0x3cc351daea79411d), b(0x40244e6c595afdcc)],
    [b(0xbc7b6e6b4de0cd24), b(0x40345affed201b55)],
];
// END GENERATED T
