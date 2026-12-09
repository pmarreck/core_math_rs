// Correctly rounded log(1+x) for binary64 values.
//
// Copyright (c) 2024-2026 Alexei Sibidanov <sibid@uvic.ca>.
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
// ExNative translated these tables into Rust from src/binary64/log1p/log1p.c of CORE-MATH at the revision pinned in flake.nix.

//! The factors `rt[4][16]` of the quadripartite scheme centered around zero.

use crate::b;

/// The factors `rt[4][16]` of the quadripartite scheme centered around zero.
// BEGIN GENERATED RT from log1p/log1p.c rt (tools/tables)
pub(super) const RT: [[f64; 16]; 4] = [
    [
        b(0x3ff6a09e68000000),
        b(0x3ff5ab07e0000000),
        b(0x3ff4bfdad8000000),
        b(0x3ff3dea650000000),
        b(0x3ff306fe08000000),
        b(0x3ff2387a70000000),
        b(0x3ff172b840000000),
        b(0x3ff0b55870000000),
        b(0x3ff0000000000000),
        b(0x3feea4afa0000000),
        b(0x3fed5818e0000000),
        b(0x3fec199be0000000),
        b(0x3feae89f98000000),
        b(0x3fe9c49180000000),
        b(0x3fe8ace540000000),
        b(0x3fe7a11470000000),
    ],
    [
        b(0x3ff059b0d0000000),
        b(0x3ff04e5f70000000),
        b(0x3ff04315e8000000),
        b(0x3ff037d430000000),
        b(0x3ff02c9a40000000),
        b(0x3ff0216818000000),
        b(0x3ff0163da8000000),
        b(0x3ff00b1af8000000),
        b(0x3ff0000000000000),
        b(0x3fefe9d968000000),
        b(0x3fefd3c228000000),
        b(0x3fefbdba38000000),
        b(0x3fefa7c180000000),
        b(0x3fef91d800000000),
        b(0x3fef7bfdb0000000),
        b(0x3fef663278000000),
    ],
    [
        b(0x3ff0058c88000000),
        b(0x3ff004dad8000000),
        b(0x3ff0042938000000),
        b(0x3ff0037798000000),
        b(0x3ff002c608000000),
        b(0x3ff0021478000000),
        b(0x3ff00162f0000000),
        b(0x3ff000b178000000),
        b(0x3ff0000000000000),
        b(0x3feffe9d20000000),
        b(0x3feffd3a58000000),
        b(0x3feffbd798000000),
        b(0x3feffa74e8000000),
        b(0x3feff91248000000),
        b(0x3feff7afb8000000),
        b(0x3feff64d38000000),
    ],
    [
        b(0x3ff00058b8000000),
        b(0x3ff0004da0000000),
        b(0x3ff0004288000000),
        b(0x3ff0003778000000),
        b(0x3ff0002c60000000),
        b(0x3ff0002148000000),
        b(0x3ff0001630000000),
        b(0x3ff0000b18000000),
        b(0x3ff0000000000000),
        b(0x3fefffe9d0000000),
        b(0x3fefffd3a0000000),
        b(0x3fefffbd78000000),
        b(0x3fefffa748000000),
        b(0x3fefff9118000000),
        b(0x3fefff7ae8000000),
        b(0x3fefff64c0000000),
    ],
];
// END GENERATED RT

/// The reciprocals `rf[64]` of the fast path, approximately from 1/sqrt(2) to sqrt(2).
// BEGIN GENERATED RF from log1p/log1p.c rf (tools/tables)
pub(super) const RF: [f64; 64] = [
    b(0x3ff6816818000000),
    b(0x3ff642c858000000),
    b(0x3ff6058160000000),
    b(0x3ff5c98828000000),
    b(0x3ff58ed230000000),
    b(0x3ff5555558000000),
    b(0x3ff51d07e8000000),
    b(0x3ff4e5e0a8000000),
    b(0x3ff4afd6a0000000),
    b(0x3ff47ae148000000),
    b(0x3ff446f868000000),
    b(0x3ff4141418000000),
    b(0x3ff3e22cc0000000),
    b(0x3ff3b13b10000000),
    b(0x3ff3813810000000),
    b(0x3ff3521cf8000000),
    b(0x3ff323e348000000),
    b(0x3ff2f684c0000000),
    b(0x3ff2c9fb50000000),
    b(0x3ff29e4128000000),
    b(0x3ff27350b8000000),
    b(0x3ff2492490000000),
    b(0x3ff21fb780000000),
    b(0x3ff1f70480000000),
    b(0x3ff1cf06b0000000),
    b(0x3ff1a7b960000000),
    b(0x3ff1811810000000),
    b(0x3ff15b1e60000000),
    b(0x3ff135c810000000),
    b(0x3ff1111110000000),
    b(0x3ff0ecf568000000),
    b(0x3ff0c97150000000),
    b(0x3ff0a68108000000),
    b(0x3ff0842108000000),
    b(0x3ff0624dd0000000),
    b(0x3ff0410410000000),
    b(0x3ff0204080000000),
    b(0x3ff0000000000000),
    b(0x3fef81f820000000),
    b(0x3fef07c1f0000000),
    b(0x3fee9131a8000000),
    b(0x3fee1e1e20000000),
    b(0x3fedae6078000000),
    b(0x3fed41d420000000),
    b(0x3fecd85688000000),
    b(0x3fec71c720000000),
    b(0x3fec0e0700000000),
    b(0x3febacf918000000),
    b(0x3feb4e81b8000000),
    b(0x3feaf286c0000000),
    b(0x3fea98ef60000000),
    b(0x3fea41a418000000),
    b(0x3fe9ec8e98000000),
    b(0x3fe9999998000000),
    b(0x3fe948b100000000),
    b(0x3fe8f9c190000000),
    b(0x3fe8acb910000000),
    b(0x3fe8618618000000),
    b(0x3fe8181818000000),
    b(0x3fe7d05f40000000),
    b(0x3fe78a4c80000000),
    b(0x3fe745d178000000),
    b(0x3fe702e060000000),
    b(0x3fe6c16c18000000),
];
// END GENERATED RF

/// The logarithms `lf[64][2]` of the fast path: -ln(rf[][]) = lf[][1] + lf[][0].
// BEGIN GENERATED LF from log1p/log1p.c lf (tools/tables)
pub(super) const LF: [[f64; 2]; 64] = [
    [b(0xbd5f2f8281bade6a), b(0xbfd5d5bde3994000)],
    [b(0x3d5c2843fdd367a4), b(0xbfd522ae0438c000)],
    [b(0xbd306c10c34c14b0), b(0xbfd4718dc171c000)],
    [b(0x3d4cfa4e853f5890), b(0xbfd3c2526cb34000)],
    [b(0xbd5ce3ac179bd856), b(0xbfd314f1e0534000)],
    [b(0xbd5b91f82deb8122), b(0xbfd269621934c000)],
    [b(0x3d546bbb83d7163e), b(0xbfd1bf995a9a8000)],
    [b(0x3d5b842e5a74bdb0), b(0xbfd1178e84a80000)],
    [b(0xbd5862715e5bb534), b(0xbfd071385f4d4000)],
    [b(0xbd59bcbcbea0cdf8), b(0xbfcf991c6eb38000)],
    [b(0xbd401101cb605958), b(0xbfce530f10670000)],
    [b(0x3d50c38c81ad8f06), b(0xbfcd10380b658000)],
    [b(0x3d53aa40992a6d82), b(0xbfcbd0874c3c0000)],
    [b(0x3d530f68780ae82e), b(0xbfca93ed248b0000)],
    [b(0xbd07d116989d0980), b(0xbfc95a5ac5f70000)],
    [b(0xbd51e0012ba619ca), b(0xbfc823c150518000)],
    [b(0x3d454535d5671858), b(0xbfc6f0127cf58000)],
    [b(0xbd5ed87db3498128), b(0xbfc5bf407b540000)],
    [b(0xbd5aafde9c9fc39a), b(0xbfc4913d94338000)],
    [b(0xbd4015868c234000), b(0xbfc365fca3158000)],
    [b(0x3d5eff33f502c226), b(0xbfc23d7126ca0000)],
    [b(0x3d4b8521e874d358), b(0xbfc1178e72280000)],
    [b(0x3d454d75afe84568), b(0xbfbfe89129dc0000)],
    [b(0xbd51a813f3fa7c1e), b(0xbfbda72783840000)],
    [b(0xbd56c6676f40963e), b(0xbfbb6ac8afad0000)],
    [b(0xbd52620b7957a7a6), b(0xbfb9335e4d590000)],
    [b(0x3d4f8ffee5598f38), b(0xbfb700d2f4eb0000)],
    [b(0xbd5fab0f5bf42ca2), b(0xbfb4d31165200000)],
    [b(0xbd37a3e970b1c3a8), b(0xbfb2aa0492470000)],
    [b(0xbd4d030435fecb50), b(0xbfb08598a59e0000)],
    [b(0x3d435084a4fb8ab8), b(0xbfaccb7357de0000)],
    [b(0x3d432f36d60b44c4), b(0xbfa894aa1ca00000)],
    [b(0x3d2c1bcce5be8110), b(0xbfa466ae8a2e0000)],
    [b(0x3d5777740b18714a), b(0xbfa0415d81e80000)],
    [b(0xbd4955c057693d94), b(0xbf98492470c80000)],
    [b(0x3d44f71addb8be00), b(0xbf90205648940000)],
    [b(0xbd3bcda4e198afb0), b(0xbf801014f5880000)],
    [b(0x3bcc000000000000), b(0x0000000000000000)],
    [b(0xbd5fe0df75092c5e), b(0x3f8fc0a891000000)],
    [b(0x3d298036ec7e0a10), b(0x3f9f829b1e780000)],
    [b(0x3d5ba010f49e5ff0), b(0x3fa7745938320000)],
    [b(0xbd53ab13c266d328), b(0x3faf0a30a0120000)],
    [b(0xbd471798573e45d4), b(0x3fb341d78b1c0000)],
    [b(0x3d5ad32f072669fc), b(0x3fb6f0d272e50000)],
    [b(0xbd454e391e16ea38), b(0x3fba926d434b0000)],
    [b(0xbd2a302bbaf05590), b(0x3fbe27074e2b0000)],
    [b(0x3d3cb4cd66e31f30), b(0x3fc0d77e8cd08000)],
    [b(0xbd35b7a5bc474128), b(0x3fc29552e9200000)],
    [b(0xbd17062e8135f740), b(0x3fc44d2b5e4b8000)],
    [b(0x3d43d4c88fe1f4b0), b(0x3fc5ff3060a78000)],
    [b(0xbd537b70004a6946), b(0x3fc7ab8904110000)],
    [b(0xbd54a5885167c1ec), b(0x3fc9525aa7f48000)],
    [b(0x3d5ff9d5953004ac), b(0x3fcaf3c940008000)],
    [b(0x3d4a21ec41d8219c), b(0x3fcc8ff7cf9a8000)],
    [b(0xbd3a322bf2f02ae8), b(0x3fce27075e2b0000)],
    [b(0x3d5f1548b8a33616), b(0x3fcfb9186b5e0000)],
    [b(0x3d50e36401f7a006), b(0x3fd0a324e0f38000)],
    [b(0xbd59f1fa55382a8a), b(0x3fd1675cacabc000)],
    [b(0xbd3a69763deb0960), b(0x3fd22941fc0f8000)],
    [b(0x3d5d30bc3ac91bda), b(0x3fd2e8e2bee10000)],
    [b(0x3d37a79cf4d73b28), b(0x3fd3a64c59694000)],
    [b(0x3d5ec345197b22de), b(0x3fd4618bb81c4000)],
    [b(0xbd3f4810a30aeba8), b(0x3fd51aad7c2e0000)],
    [b(0x3d4394d2371c1d1c), b(0x3fd5d1bdbbd80000)],
];
// END GENERATED LF
