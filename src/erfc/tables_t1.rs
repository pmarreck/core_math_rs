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
// Source map: `T1` is the table `T1` of erfc.c (lines 467-530).

//! The table `T1` of `exp_1`: for 0 <= i < 64, `T1[i]` is the best double-double approximation of 2^(i/64).

use crate::b;

// BEGIN GENERATED T1 from erfc/erfc.c T1 (tools/tables)
pub(super) const T1: [[f64; 2]; 64] = [
    [b(0x3ff0000000000000), b(0x0000000000000000)],
    [b(0x3ff02c9a3e778061), b(0xbc719083535b085d)],
    [b(0x3ff059b0d3158574), b(0x3c8d73e2a475b465)],
    [b(0x3ff0874518759bc8), b(0x3c6186be4bb284ff)],
    [b(0x3ff0b5586cf9890f), b(0x3c98a62e4adc610b)],
    [b(0x3ff0e3ec32d3d1a2), b(0x3c403a1727c57b53)],
    [b(0x3ff11301d0125b51), b(0xbc96c51039449b3a)],
    [b(0x3ff1429aaea92de0), b(0xbc932fbf9af1369e)],
    [b(0x3ff172b83c7d517b), b(0xbc819041b9d78a76)],
    [b(0x3ff1a35beb6fcb75), b(0x3c8e5b4c7b4968e4)],
    [b(0x3ff1d4873168b9aa), b(0x3c9e016e00a2643c)],
    [b(0x3ff2063b88628cd6), b(0x3c8dc775814a8495)],
    [b(0x3ff2387a6e756238), b(0x3c99b07eb6c70573)],
    [b(0x3ff26b4565e27cdd), b(0x3c82bd339940e9d9)],
    [b(0x3ff29e9df51fdee1), b(0x3c8612e8afad1255)],
    [b(0x3ff2d285a6e4030b), b(0x3c90024754db41d5)],
    [b(0x3ff306fe0a31b715), b(0x3c86f46ad23182e4)],
    [b(0x3ff33c08b26416ff), b(0x3c932721843659a6)],
    [b(0x3ff371a7373aa9cb), b(0xbc963aeabf42eae2)],
    [b(0x3ff3a7db34e59ff7), b(0xbc75e436d661f5e3)],
    [b(0x3ff3dea64c123422), b(0x3c8ada0911f09ebc)],
    [b(0x3ff4160a21f72e2a), b(0xbc5ef3691c309278)],
    [b(0x3ff44e086061892d), b(0x3c489b7a04ef80d0)],
    [b(0x3ff486a2b5c13cd0), b(0x3c73c1a3b69062f0)],
    [b(0x3ff4bfdad5362a27), b(0x3c7d4397afec42e2)],
    [b(0x3ff4f9b2769d2ca7), b(0xbc94b309d25957e3)],
    [b(0x3ff5342b569d4f82), b(0xbc807abe1db13cad)],
    [b(0x3ff56f4736b527da), b(0x3c99bb2c011d93ad)],
    [b(0x3ff5ab07dd485429), b(0x3c96324c054647ad)],
    [b(0x3ff5e76f15ad2148), b(0x3c9ba6f93080e65e)],
    [b(0x3ff6247eb03a5585), b(0xbc9383c17e40b497)],
    [b(0x3ff6623882552225), b(0xbc9bb60987591c34)],
    [b(0x3ff6a09e667f3bcd), b(0xbc9bdd3413b26456)],
    [b(0x3ff6dfb23c651a2f), b(0xbc6bbe3a683c88ab)],
    [b(0x3ff71f75e8ec5f74), b(0xbc816e4786887a99)],
    [b(0x3ff75feb564267c9), b(0xbc90245957316dd3)],
    [b(0x3ff7a11473eb0187), b(0xbc841577ee04992f)],
    [b(0x3ff7e2f336cf4e62), b(0x3c705d02ba15797e)],
    [b(0x3ff82589994cce13), b(0xbc9d4c1dd41532d8)],
    [b(0x3ff868d99b4492ed), b(0xbc9fc6f89bd4f6ba)],
    [b(0x3ff8ace5422aa0db), b(0x3c96e9f156864b27)],
    [b(0x3ff8f1ae99157736), b(0x3c85cc13a2e3976c)],
    [b(0x3ff93737b0cdc5e5), b(0xbc675fc781b57ebc)],
    [b(0x3ff97d829fde4e50), b(0xbc9d185b7c1b85d1)],
    [b(0x3ff9c49182a3f090), b(0x3c7c7c46b071f2be)],
    [b(0x3ffa0c667b5de565), b(0xbc9359495d1cd533)],
    [b(0x3ffa5503b23e255d), b(0xbc9d2f6edb8d41e1)],
    [b(0x3ffa9e6b5579fdbf), b(0x3c90fac90ef7fd31)],
    [b(0x3ffae89f995ad3ad), b(0x3c97a1cd345dcc81)],
    [b(0x3ffb33a2b84f15fb), b(0xbc62805e3084d708)],
    [b(0x3ffb7f76f2fb5e47), b(0xbc75584f7e54ac3b)],
    [b(0x3ffbcc1e904bc1d2), b(0x3c823dd07a2d9e84)],
    [b(0x3ffc199bdd85529c), b(0x3c811065895048dd)],
    [b(0x3ffc67f12e57d14b), b(0x3c92884dff483cad)],
    [b(0x3ffcb720dcef9069), b(0x3c7503cbd1e949db)],
    [b(0x3ffd072d4a07897c), b(0xbc9cbc3743797a9c)],
    [b(0x3ffd5818dcfba487), b(0x3c82ed02d75b3707)],
    [b(0x3ffda9e603db3285), b(0x3c9c2300696db532)],
    [b(0x3ffdfc97337b9b5f), b(0xbc91a5cd4f184b5c)],
    [b(0x3ffe502ee78b3ff6), b(0x3c839e8980a9cc8f)],
    [b(0x3ffea4afa2a490da), b(0xbc9e9c23179c2893)],
    [b(0x3ffefa1bee615a27), b(0x3c9dc7f486a4b6b0)],
    [b(0x3fff50765b6e4540), b(0x3c99d3e12dd8a18b)],
    [b(0x3fffa7c1819e90d8), b(0x3c874853f3a5931e)],
];
// END GENERATED T1
