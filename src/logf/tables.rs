// Correctly-rounded logarithm function for binary32 value.
//
// Copyright (c) 2023-2026 Alexei Sibidanov and Paul Zimmermann.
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
// ExNative translated these tables into Rust from src/binary32/log/logf.c of CORE-MATH at the revision pinned in flake.nix.

//! The tables of `cr_logf`.

use crate::b;

/// The reciprocals that reduce the argument (`tr` of `cr_logf`).
// BEGIN GENERATED TR from binary32/log/logf.c tr (tools/tables)
pub(super) const TR: [f64; 65] = [
    b(0x3ff0000000000000),
    b(0x3fef81f820000000),
    b(0x3fef07c1f0000000),
    b(0x3fee9131ac000000),
    b(0x3fee1e1e1e000000),
    b(0x3fedae6077000000),
    b(0x3fed41d41d000000),
    b(0x3fecd85689000000),
    b(0x3fec71c71c000000),
    b(0x3fec0e0704000000),
    b(0x3febacf915000000),
    b(0x3feb4e81b5000000),
    b(0x3feaf286bd000000),
    b(0x3fea98ef60000000),
    b(0x3fea41a41a000000),
    b(0x3fe9ec8e95000000),
    b(0x3fe999999a000000),
    b(0x3fe948b0fd000000),
    b(0x3fe8f9c190000000),
    b(0x3fe8acb90f000000),
    b(0x3fe8618618000000),
    b(0x3fe8181818000000),
    b(0x3fe7d05f41000000),
    b(0x3fe78a4c81000000),
    b(0x3fe745d174000000),
    b(0x3fe702e05c000000),
    b(0x3fe6c16c17000000),
    b(0x3fe6816817000000),
    b(0x3fe642c859000000),
    b(0x3fe6058160000000),
    b(0x3fe5c9882c000000),
    b(0x3fe58ed231000000),
    b(0x3fe5555555000000),
    b(0x3fe51d07eb000000),
    b(0x3fe4e5e0a7000000),
    b(0x3fe4afd6a0000000),
    b(0x3fe47ae148000000),
    b(0x3fe446f865000000),
    b(0x3fe4141414000000),
    b(0x3fe3e22cbd000000),
    b(0x3fe3b13b14000000),
    b(0x3fe3813814000000),
    b(0x3fe3521cfb000000),
    b(0x3fe323e34a000000),
    b(0x3fe2f684be000000),
    b(0x3fe2c9fb4e000000),
    b(0x3fe29e412a000000),
    b(0x3fe27350b9000000),
    b(0x3fe2492492000000),
    b(0x3fe21fb781000000),
    b(0x3fe1f7047e000000),
    b(0x3fe1cf06ae000000),
    b(0x3fe1a7b961000000),
    b(0x3fe1811812000000),
    b(0x3fe15b1e5f000000),
    b(0x3fe135c811000000),
    b(0x3fe1111111000000),
    b(0x3fe0ecf56c000000),
    b(0x3fe0c97150000000),
    b(0x3fe0a6810a000000),
    b(0x3fe0842108000000),
    b(0x3fe0624dd3000000),
    b(0x3fe0410410000000),
    b(0x3fe0204081000000),
    b(0x3fe0000000000000),
];
// END GENERATED TR

/// The logarithms of those reciprocals (`tl` of `cr_logf`).
// BEGIN GENERATED TL from binary32/log/logf.c tl (tools/tables)
pub(super) const TL: [f64; 65] = [
    b(0xbd23b40815cd0628),
    b(0x3f8fc0a890fbb514),
    b(0x3f9f829b1e780b98),
    b(0x3fa77458f532c948),
    b(0x3faf0a30c2114ef2),
    b(0x3fb341d793bbc7f7),
    b(0x3fb6f0d28d256172),
    b(0x3fba926d3a6acb89),
    b(0x3fbe2707722ae90c),
    b(0x3fc0d77e7a90896c),
    b(0x3fc29552f6fff036),
    b(0x3fc44d2b6c5b7831),
    b(0x3fc5ff306ee78ee7),
    b(0x3fc7ab890410d41c),
    b(0x3fc9525a9e3451c7),
    b(0x3fcaf3c94ed0bb06),
    b(0x3fcc8ff7c59a9535),
    b(0x3fce27076d5aedf9),
    b(0x3fcfb9186b5e393e),
    b(0x3fd0a324e38b8e6d),
    b(0x3fd1675cacaba398),
    b(0x3fd22941fc0f76ef),
    b(0x3fd2e8e2bc311aba),
    b(0x3fd3a64c56b14373),
    b(0x3fd4618bc31c5c4c),
    b(0x3fd51aad874df5b7),
    b(0x3fd5d1bdbea80754),
    b(0x3fd686c81d331238),
    b(0x3fd739d7f6dbcd90),
    b(0x3fd7eaf83c82ad4d),
    b(0x3fd89a3385813fe4),
    b(0x3fd947941aa91484),
    b(0x3fd9f323edbf95d5),
    b(0x3fda9cec9a4205d3),
    b(0x3fdb44f77c5c8cec),
    b(0x3fdbeb4d9ea71905),
    b(0x3fdc8ff7c69a97ab),
    b(0x3fdd32fe7f38e95f),
    b(0x3fddd46a0501c22a),
    b(0x3fde7442617e8511),
    b(0x3fdf128f5eaf0476),
    b(0x3fdfaf588dd8f0a8),
    b(0x3fe02552a5edcfc4),
    b(0x3fe0723e5c64de05),
    b(0x3fe0be72e3852947),
    b(0x3fe109f39d554b5c),
    b(0x3fe154c3d2c4d4ae),
    b(0x3fe19ee6b38bc834),
    b(0x3fe1e85f5ef03f95),
    b(0x3fe23130d7fabe07),
    b(0x3fe2795e1219afe0),
    b(0x3fe2c0e9ec9c8d50),
    b(0x3fe307d7337f0f83),
    b(0x3fe34e289cb4e098),
    b(0x3fe393e0d42e28de),
    b(0x3fe3d9026ad555bf),
    b(0x3fe41d8fe8667173),
    b(0x3fe4618bc1ec5d87),
    b(0x3fe4a4f85d303d80),
    b(0x3fe4e7d8127f5a75),
    b(0x3fe52a2d26dbc470),
    b(0x3fe56bf9d597f25e),
    b(0x3fe5ad404cb59df2),
    b(0x3fe5ee02a928153a),
    b(0x3fe62e42fefa38b4),
];
// END GENERATED TL

/// The coefficients of the fast path's polynomial (`b` of `cr_logf`).
// BEGIN GENERATED B from binary32/log/logf.c b (tools/tables)
pub(super) const B: [f64; 3] = [
    b(0x3ff00000006342ea),
    b(0xbfe0001f7fdc3977),
    b(0x3fd554a4e5cae9cf),
];
// END GENERATED B

/// The coefficients of the accurate path's polynomial (`c` of `cr_logf`).
// BEGIN GENERATED C from binary32/log/logf.c c (tools/tables)
pub(super) const C: [f64; 7] = [
    b(0xbfe0000000000000),
    b(0x3fd55555555571ca),
    b(0xbfd0000000002d85),
    b(0x3fc9999987d0c963),
    b(0xbfc555554059a8bb),
    b(0x3fc24aebcf71a38f),
    b(0xbfc001c73915d758),
];
// END GENERATED C
