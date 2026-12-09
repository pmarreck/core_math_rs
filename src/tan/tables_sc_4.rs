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
// Source map: `SC_4` is rows 193 to 256 of the table `SC` (lines 1336-1399 of tan.c).

//! The table `SC[i]` of `cr_tan`: for each i, 0 <= i < 256, xi = i/2^11 + SC[i][0], and SC[i][1] and SC[i][2] approximate sin2pi(xi) and cos2pi(xi) with 53+15 bits of accuracy.
//! Part 4: rows 193 to 256.

use crate::b;

// BEGIN GENERATED SC_4 from tan/tan.c SC (tools/tables)
pub(super) const SC_4: [[f64; 3]; 64] = [
    [
        b(0xbe6d66a897800000),
        b(0x3fe1c73aa0150cf9),
        b(0x3fea9b668fb0503f),
    ], // 192
    [
        b(0x3e4311ea86000000),
        b(0x3fe1dc1b7db74db1),
        b(0x3fea8d675d9c6cc8),
    ], // 193
    [
        b(0xbe041c02b8000000),
        b(0x3fe1f0f08a1a06a4),
        b(0x3fea7f5853bb4309),
    ], // 194
    [
        b(0xbe5ca1f4ed000000),
        b(0x3fe205ba57211271),
        b(0x3fea71391146958f),
    ], // 195
    [
        b(0xbe3910ce77000000),
        b(0x3fe21a7988f8326b),
        b(0x3fea63092626202f),
    ], // 196
    [
        b(0x3e62bfadbee00000),
        b(0x3fe22f2dc71afab6),
        b(0x3fea54c8cd9fd0d9),
    ], // 197
    [
        b(0xbe45f1c02a800000),
        b(0x3fe243d5df4afb93),
        b(0x3fea4678dbbe5e73),
    ], // 198
    [
        b(0xbe1db12b90000000),
        b(0x3fe2587347f493a4),
        b(0x3fea38184db0df23),
    ], // 199
    [
        b(0xbe17b29e00000000),
        b(0x3fe26d05490f2f61),
        b(0x3fea29a7a2f40b49),
    ], // 200
    [
        b(0xbe2b3ddca4000000),
        b(0x3fe2818be6930629),
        b(0x3fea1b26d8f070d7),
    ], // 201
    [
        b(0x3e2e112744000000),
        b(0x3fe2960730ff2bcd),
        b(0x3fea0c95e3df5e0e),
    ], // 202
    [
        b(0xbe35269766000000),
        b(0x3fe2aa76dafcbbf4),
        b(0x3fe9fdf4fae1df6f),
    ], // 203
    [
        b(0xbe309777e1000000),
        b(0x3fe2bedb1b6b4e15),
        b(0x3fe9ef43f6cbe162),
    ], // 204
    [
        b(0x3e3ae2051f000000),
        b(0x3fe2d333e4617f25),
        b(0x3fe9e082e148680e),
    ], // 205
    [
        b(0xbe436f6ced800000),
        b(0x3fe2e780cb47180e),
        b(0x3fe9d1b207f383c3),
    ], // 206
    [
        b(0xbe323fdc6b000000),
        b(0x3fe2fbc23fba2f44),
        b(0x3fe9c2d1197130a7),
    ], // 207
    [
        b(0x3debc540e0000000),
        b(0x3fe30ff7fd6d967d),
        b(0x3fe9b3e0478b961b),
    ], // 208
    [
        b(0xbe3cfb4ed7000000),
        b(0x3fe32421da0bf0e9),
        b(0x3fe9a4dfb1c89326),
    ], // 209
    [
        b(0x3e555802aec00000),
        b(0x3fe3384042a92b1d),
        b(0x3fe995cf06920d11),
    ], // 210
    [
        b(0x3e360719e4000000),
        b(0x3fe34c52608e3a92),
        b(0x3fe986aee6d6837e),
    ], // 211
    [
        b(0xbe1cbf2e48000000),
        b(0x3fe36058ac8863b6),
        b(0x3fe9777ef832c986),
    ], // 212
    [
        b(0x3e49061c32000000),
        b(0x3fe374533ab707d0),
        b(0x3fe9683f2ad7e2ec),
    ], // 213
    [
        b(0xbe4da84dfe000000),
        b(0x3fe3884160f9488f),
        b(0x3fe958f000fdd50a),
    ], // 214
    [
        b(0x3e292e8a74000000),
        b(0x3fe39c23eba6b22a),
        b(0x3fe94990dd9cee51),
    ], // 215
    [
        b(0xbe2bff5d9a000000),
        b(0x3fe3affa20756bdd),
        b(0x3fe93a225056084a),
    ], // 216
    [
        b(0x3db4c46200000000),
        b(0x3fe3c3c4498e98eb),
        b(0x3fe92aa41fbb951c),
    ], // 217
    [
        b(0xbe3e4613e9000000),
        b(0x3fe3d782261dff62),
        b(0x3fe91b167e92d706),
    ], // 218
    [
        b(0x3e10eb2964000000),
        b(0x3fe3eb33ed579bbe),
        b(0x3fe90b794146043c),
    ], // 219
    [
        b(0xbe260abec2000000),
        b(0x3fe3fed94c834d8a),
        b(0x3fe8fbcca9583479),
    ], // 220
    [
        b(0x3e46954977000000),
        b(0x3fe4127281ddac03),
        b(0x3fe8ec1085083553),
    ], // 221
    [
        b(0x3e2a16fec2000000),
        b(0x3fe425ff1f841235),
        b(0x3fe8dc452ca328d3),
    ], // 222
    [
        b(0xbe427bcdd3000000),
        b(0x3fe4397f44aa44f2),
        b(0x3fe8cc6a8771e165),
    ], // 223
    [
        b(0xbe360dded4000000),
        b(0x3fe44cf317a563db),
        b(0x3fe8bc8076122736),
    ], // 224
    [
        b(0xbe59a8f405c00000),
        b(0x3fe4605a2b02d705),
        b(0x3fe8ac875232f3ef),
    ], // 225
    [
        b(0x3e432777dc000000),
        b(0x3fe473b532bc5a67),
        b(0x3fe89c7e8713120c),
    ], // 226
    [
        b(0xbe51418a7b000000),
        b(0x3fe4870306ca20e2),
        b(0x3fe88c670a0ea774),
    ], // 227
    [
        b(0xbe3fed182e000000),
        b(0x3fe49a44886b5340),
        b(0x3fe87c401fdf05e5),
    ], // 228
    [
        b(0x3e486144d8000000),
        b(0x3fe4ad796ea1410c),
        b(0x3fe86c0a04dbacc5),
    ], // 229
    [
        b(0x3de1bc2e60000000),
        b(0x3fe4c0a14640d2af),
        b(0x3fe85bc51aa114c2),
    ], // 230
    [
        b(0xbe3f53d2fe000000),
        b(0x3fe4d3bc5aaa8cd5),
        b(0x3fe84b7121b30a13),
    ], // 231
    [
        b(0xbe12e100a0000000),
        b(0x3fe4e6cab91556be),
        b(0x3fe83b0e0e6b6ccc),
    ], // 232
    [
        b(0xbe2fa58c62000000),
        b(0x3fe4f9cc1c69fdde),
        b(0x3fe82a9c1c1ab463),
    ], // 233
    [
        b(0x3debb491e0000000),
        b(0x3fe50cc09fdcbd92),
        b(0x3fe81a1b3342f858),
    ], // 234
    [
        b(0x3e3a115410000000),
        b(0x3fe51fa82c3aa029),
        b(0x3fe8098b67ea8509),
    ], // 235
    [
        b(0x3e4ab0a5d3000000),
        b(0x3fe53282b20b96b6),
        b(0x3fe7f8ecc7919530),
    ], // 236
    [
        b(0xbe3cba0438000000),
        b(0x3fe5454fe43a7d7c),
        b(0x3fe7e83f96af78a0),
    ], // 237
    [
        b(0xbe20dd83a4000000),
        b(0x3fe5581033a81573),
        b(0x3fe7d783712e20ec),
    ], // 238
    [
        b(0xbe3e9a8299000000),
        b(0x3fe56ac33fbb8253),
        b(0x3fe7c6b8acf90fa6),
    ], // 239
    [
        b(0x3e2225c4aa000000),
        b(0x3fe57d6939d4b513),
        b(0x3fe7b5df1da18065),
    ], // 240
    [
        b(0xbe482e66e0000000),
        b(0x3fe59001b9e64d79),
        b(0x3fe7a4f72157cfdf),
    ], // 241
    [
        b(0x3e551a6a35400000),
        b(0x3fe5a28d5b36d597),
        b(0x3fe794002a7c9023),
    ], // 242
    [
        b(0x3e513917f4000000),
        b(0x3fe5b50b4e10bec1),
        b(0x3fe782faf6dc7ba2),
    ], // 243
    [
        b(0x3e149310cc000000),
        b(0x3fe5c77bc15ab4ef),
        b(0x3fe771e75c43942e),
    ], // 244
    [
        b(0x3e124d493c000000),
        b(0x3fe5d9dee9de49db),
        b(0x3fe760c529bc17b0),
    ], // 245
    [
        b(0xbe504638f7000000),
        b(0x3fe5ec347044e0f4),
        b(0x3fe74f94b0af9720),
    ], // 246
    [
        b(0xbe23f41b28000000),
        b(0x3fe5fe7cb834600c),
        b(0x3fe73e55936a5160),
    ], // 247
    [
        b(0xbe1a5f6f5c000000),
        b(0x3fe610b7515d1562),
        b(0x3fe72d083b8214eb),
    ], // 248
    [
        b(0x3e319fb2e0000000),
        b(0x3fe622e459eafbc1),
        b(0x3fe71bac8c7b0592),
    ], // 249
    [
        b(0xbe356d2c2b000000),
        b(0x3fe6350396fe4e62),
        b(0x3fe70a42bec51665),
    ], // 250
    [
        b(0xbe33c156c2000000),
        b(0x3fe64715385bed93),
        b(0x3fe6f8caa4969708),
    ], // 251
    [
        b(0xbe2f23e576000000),
        b(0x3fe659191d2fd57f),
        b(0x3fe6e7445d74f711),
    ], // 252
    [
        b(0x3e11e4be38000000),
        b(0x3fe66b0f41d484c4),
        b(0x3fe6d5afecd4938d),
    ], // 253
    [
        b(0xbe4397cc8d800000),
        b(0x3fe67cf76eac73df),
        b(0x3fe6c40d89625f63),
    ], // 254
    [
        b(0xbe3202f686000000),
        b(0x3fe68ed1e0990551),
        b(0x3fe6b25cf728c350),
    ], // 255
];
// END GENERATED SC_4
