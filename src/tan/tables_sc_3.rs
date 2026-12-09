// Correctly-rounded tangent function for binary64 value.
//
// Copyright (c) 2022-2025 Paul Zimmermann and Tom Hubrecht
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
// ExNative translated these tables into Rust from src/binary64/tan/tan.c of CORE-MATH at the pinned revision 4531625f19bbc37c122cb3a6d3084c00db98a70a.
// Source map: `SC_3` is rows 129 to 192 of the table `SC` (lines 1272-1335 of tan.c).

//! The table `SC[i]` of `cr_tan`: for each i, 0 <= i < 256, xi = i/2^11 + SC[i][0], and SC[i][1] and SC[i][2] approximate sin2pi(xi) and cos2pi(xi) with 53+15 bits of accuracy.
//! Part 3: rows 129 to 192.

use crate::b;

// BEGIN GENERATED SC_3 from tan/tan.c SC (tools/tables)
pub(super) const SC_3: [[f64; 3]; 64] = [
    [
        b(0x3e4aca3733800000),
        b(0x3fd87de2f4704f98),
        b(0x3fed906bbf17f4da),
    ], // 128
    [
        b(0xbe1910c4f0000000),
        b(0x3fd8ac4b7dc0d986),
        b(0x3fed86c4862b5d6e),
    ], // 129
    [
        b(0xbe033bb860000000),
        b(0x3fd8daa52b4dc041),
        b(0x3fed7d0b0374a559),
    ], // 130
    [
        b(0xbe469e1507000000),
        b(0x3fd908ef408ad220),
        b(0x3fed733f5e71c3bc),
    ], // 131
    [
        b(0x3e4cffacf0800000),
        b(0x3fd9372ab7784d36),
        b(0x3fed696161d786c9),
    ], // 132
    [
        b(0xbe58629d9f000000),
        b(0x3fd965552b0849ab),
        b(0x3fed5f7190eeae23),
    ], // 133
    [
        b(0x3e14150000000000),
        b(0x3fd99371687c64f3),
        b(0x3fed556f5155d9dd),
    ], // 134
    [
        b(0xbe4bd37aad800000),
        b(0x3fd9c17cf40715cb),
        b(0x3fed4b5b2caf8386),
    ], // 135
    [
        b(0x3e5d02cde7000000),
        b(0x3fd9ef79ea4d995d),
        b(0x3fed4134ac5eb246),
    ], // 136
    [
        b(0xbe110547ac000000),
        b(0x3fda1d653d9adf5e),
        b(0x3fed36fc7d291602),
    ], // 137
    [
        b(0xbe401a1a22800000),
        b(0x3fda4b40f9c0120b),
        b(0x3fed2cb22b45236b),
    ], // 138
    [
        b(0x3e23ce2bac000000),
        b(0x3fda790ce2056b9a),
        b(0x3fed2255c3ae11a5),
    ], // 139
    [
        b(0xbdfccb4a60000000),
        b(0x3fdaa6c828db4ea8),
        b(0x3fed17e774d4e3e2),
    ], // 140
    [
        b(0x3e25db4b00000000),
        b(0x3fdad47321f29847),
        b(0x3fed0d672bc0b122),
    ], // 141
    [
        b(0x3e232f6a6e000000),
        b(0x3fdb020d7a285e23),
        b(0x3fed02d4fb84d334),
    ], // 142
    [
        b(0x3e5cf8e39bc00000),
        b(0x3fdb2f97c27f7494),
        b(0x3fecf830c2248c5e),
    ], // 143
    [
        b(0x3e18927bb0000000),
        b(0x3fdb5d10129a750a),
        b(0x3feced7af22cb105),
    ], // 144
    [
        b(0xbe33dec3c1000000),
        b(0x3fdb8a77f8d0bbc5),
        b(0x3fece2b32e50d6cd),
    ], // 145
    [
        b(0xbe326ba536000000),
        b(0x3fdbb7cf08f0290d),
        b(0x3fecd7d98fcf3b1e),
    ], // 146
    [
        b(0x3e223c568e000000),
        b(0x3fdbe51524e3aa53),
        b(0x3fecccee1da3d56e),
    ], // 147
    [
        b(0xbe2f3b3af0000000),
        b(0x3fdc1249c1f5f2f6),
        b(0x3fecc1f0f95e1e24),
    ], // 148
    [
        b(0xbe31286a47000000),
        b(0x3fdc3f6d2ef7054b),
        b(0x3fecb6e20ff37e81),
    ], // 149
    [
        b(0x3e2641214e000000),
        b(0x3fdc6c7f594003d9),
        b(0x3fecabc165bf1b60),
    ], // 150
    [
        b(0x3e40cda7c9000000),
        b(0x3fdc997ff2bffccb),
        b(0x3feca08f0dee434c),
    ], // 151
    [
        b(0xbe35557ac9000000),
        b(0x3fdcc66e7b42e8f1),
        b(0x3fec954b28bca62e),
    ], // 152
    [
        b(0x3e3555eb62000000),
        b(0x3fdcf34bccc567a1),
        b(0x3fec89f57f6e20f3),
    ], // 153
    [
        b(0xbe34e0e361000000),
        b(0x3fdd2016cbb5e39a),
        b(0x3fec7e8e59999e1f),
    ], // 154
    [
        b(0x3e2446da1e000000),
        b(0x3fdd4cd039d0ed05),
        b(0x3fec731585f970eb),
    ], // 155
    [
        b(0x3e2103d328000000),
        b(0x3fdd797767638dec),
        b(0x3fec678b3174afe1),
    ], // 156
    [
        b(0x3e35814d60000000),
        b(0x3fdda60c7ae9dc22),
        b(0x3fec5bef522be6fb),
    ], // 157
    [
        b(0xbe25e2321e000000),
        b(0x3fddd28f054cbb3f),
        b(0x3fec5042052c8c42),
    ], // 158
    [
        b(0xbe2a259ffe000000),
        b(0x3fddfeff54854631),
        b(0x3fec44833611bc7d),
    ], // 159
    [
        b(0xbe04f28d80000000),
        b(0x3fde2b5d34665b35),
        b(0x3fec38b2f278ea7e),
    ], // 160
    [
        b(0xbdbde57100000000),
        b(0x3fde57a86d137f20),
        b(0x3fec2cd1493d05c2),
    ], // 161
    [
        b(0x3e2e0d8d14000000),
        b(0x3fde83e0ffb7bfb4),
        b(0x3fec20de3a08ea07),
    ], // 162
    [
        b(0xbe312a858e000000),
        b(0x3fdeb0067e48baf4),
        b(0x3fec14d9e2bd511e),
    ], // 163
    [
        b(0x3e49a17403000000),
        b(0x3fdedc19997a4431),
        b(0x3fec08c413089b2e),
    ], // 164
    [
        b(0x3e268c8636000000),
        b(0x3fdf0819163d1bc0),
        b(0x3febfc9d21568f32),
    ], // 165
    [
        b(0x3e24cc5eb8000000),
        b(0x3fdf3405a482e11d),
        b(0x3febf064dd580fc9),
    ], // 166
    [
        b(0xbe4fce7cd8000000),
        b(0x3fdf5fde8f3f11d4),
        b(0x3febe41b798f6b97),
    ], // 167
    [
        b(0xbe2af81690000000),
        b(0x3fdf8ba4c98a9816),
        b(0x3febd7c0b1a7f14b),
    ], // 168
    [
        b(0x3de6e39e20000000),
        b(0x3fdfb7575d1ea750),
        b(0x3febcb54cac5dde5),
    ], // 169
    [
        b(0x3e330f9256000000),
        b(0x3fdfe2f665dcd168),
        b(0x3febbed7bd1e17b0),
    ], // 170
    [
        b(0x3e0626de20000000),
        b(0x3fe00740ca0d5fbb),
        b(0x3febb2499f9fe7a3),
    ], // 171
    [
        b(0x3e15cc7030000000),
        b(0x3fe01cfc8afeea0e),
        b(0x3feba5aa650dd495),
    ], // 172
    [
        b(0xbdf6191e60000000),
        b(0x3fe032ae54fe4057),
        b(0x3feb98fa2065a5e6),
    ], // 173
    [
        b(0xbe06b14850000000),
        b(0x3fe0485624c328c8),
        b(0x3feb8c38d39737bc),
    ], // 174
    [
        b(0xbe211fbc3a000000),
        b(0x3fe05df3e66a716d),
        b(0x3feb7f668a580fd0),
    ], // 175
    [
        b(0xbe40eca7f0000000),
        b(0x3fe07387825589ec),
        b(0x3feb728352c44517),
    ], // 176
    [
        b(0xbe68073bc9e00000),
        b(0x3fe089109ef1284d),
        b(0x3feb658f630112ed),
    ], // 177
    [
        b(0xbe49dcf0ad000000),
        b(0x3fe09e9051603e29),
        b(0x3feb588a13ab750f),
    ], // 178
    [
        b(0xbe206ea9f0000000),
        b(0x3fe0b405820e78e7),
        b(0x3feb4b740d3cc07b),
    ], // 179
    [
        b(0xbe136a8d0c000000),
        b(0x3fe0c9704a1ea4e5),
        b(0x3feb3e4d40f5524d),
    ], // 180
    [
        b(0x3e163d1f30000000),
        b(0x3fe0ded0bc01a533),
        b(0x3feb3115a3a628af),
    ], // 181
    [
        b(0x3e5f3181f1400000),
        b(0x3fe0f4270e4787bf),
        b(0x3feb23cd1314c779),
    ], // 182
    [
        b(0xbe2f269b78000000),
        b(0x3fe109723e75c5cf),
        b(0x3feb167430cfebdb),
    ], // 183
    [
        b(0x3e41d84dc0800000),
        b(0x3fe11eb36bc9db52),
        b(0x3feb090a4915ee88),
    ], // 184
    [
        b(0xbe408e6006800000),
        b(0x3fe133e9ba0061d8),
        b(0x3feafb8fe69a6527),
    ], // 185
    [
        b(0x3e4cda72ab000000),
        b(0x3fe14915d557a7c9),
        b(0x3feaee049bc0aee0),
    ], // 186
    [
        b(0xbe1f32f950000000),
        b(0x3fe15e36dfb6bb55),
        b(0x3feae068f6991699),
    ], // 187
    [
        b(0x3e3138092d000000),
        b(0x3fe1734d6f34d7f0),
        b(0x3fead2bc96c1e1f5),
    ], // 188
    [
        b(0x3e56b382dd400000),
        b(0x3fe188595ae376a5),
        b(0x3feac4ff962bdb6d),
    ], // 189
    [
        b(0xbe3f12fafa000000),
        b(0x3fe19d59f592a587),
        b(0x3feab7326685eb57),
    ], // 190
    [
        b(0xbe32909e5a000000),
        b(0x3fe1b2500aed7ac6),
        b(0x3feaa954823cf815),
    ], // 191
];
// END GENERATED SC_3
