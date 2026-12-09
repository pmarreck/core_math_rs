// Correctly-rounded power function for two binary64 values.
//
// Copyright (c) 2022, 2023 CERN and Inria
// Authors: Tom Hubrecht and Paul Zimmermann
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
// ExNative translated this table into Rust from src/binary64/pow/qint.h of CORE-MATH at the pinned revision 4531625f19bbc37c122cb3a6d3084c00db98a70a.
// Source map: `LOG_INV_3_2_2` is rows 56 to 110 of the table `LOG_INV_3_2` of qint.h (lines 1244-1374).

//! The table `_LOG_INV_3_2` of `cr_pow` (`qint.h`): `LOG_INV_3_2[j-8128]` approximates -log(INVERSE_3_2[j-8128]).
//! Part 2: rows 56 to 110.

use super::qint::{Qint, q};

// BEGIN GENERATED LOG_INV_3_2_2 from pow/qint.h _LOG_INV_3_2 (tools/tables)
pub(super) const LOG_INV_3_2_2: [Qint; 55] = [
    q(
        0x8febc3cb332616ff,
        0x7b6d1248c3e1fd3f,
        0xd8ceb8a313143c9c,
        0xe1449e20d24508b2,
        -10,
        0x1,
    ), // j=8183
    q(
        0xffe0055455887de0,
        0x26828c92649a3a38,
        0xc3585d8bbd3ac1b8,
        0xd315929badc83115,
        -11,
        0x1,
    ), // j=8184
    q(
        0xdfe7839214b4e8ae,
        0xda6959f7f0e01bf0,
        0x3ff9151061ec91aa,
        0x8f307c96ffa40bba,
        -11,
        0x1,
    ), // j=8185
    q(
        0xbfee023faf0c2480,
        0xb47505bfa5a03b06,
        0x2b8ff7c8377c9037,
        0x6cd9392c0d17528b,
        -11,
        0x1,
    ), // j=8186
    q(
        0x9ff3814d2e4a36b2,
        0xa8740b91c95df537,
        0x5526081fe3d93a56,
        0x3f68c3cd00e45f8b,
        -11,
        0x1,
    ), // j=8187
    q(
        0xfff0015535588833,
        0x3c56c598c659c2a2,
        0xf5c74f2f07e4f272,
        0xc451b2e04ebd63ee,
        -12,
        0x1,
    ), // j=8188
    q(
        0xbff7008ff5e0c257,
        0x379eba7e6465ff63,
        0x3535a7e74bbb0089,
        0x937a324b4307d36,
        -12,
        0x1,
    ), // j=8189
    q(
        0xfff8005551558885,
        0xde026e271ee0549c,
        0x8cd0b8002d083c9b,
        0x2e9198222f25f83c,
        -13,
        0x1,
    ), // j=8190
    q(0x0, 0x0, 0x0, 0x0, 255, 0x1), // j=8191
    q(0x0, 0x0, 0x0, 0x0, 255, 0x1), // j=8192
    q(
        0xc004802401440c26,
        0xdfeb485085f6f453,
        0xb62f8fe41e621f91,
        0x274178d2188f9ea7,
        -13,
        0x0,
    ), // j=8193
    q(
        0xa00640535a37a37a,
        0x6bc1e20eac8448b4,
        0xdf9f60ec72f7062,
        0x6f190de53deca5e8,
        -12,
        0x0,
    ), // j=8194
    q(
        0xe00c40e4bd6e4efd,
        0xc72446cc1bf728bd,
        0x5e7d3be7e456c8a7,
        0x180e4b0fc869da77,
        -12,
        0x0,
    ), // j=8195
    q(
        0x900a20f319a3e273,
        0x569b26aaa485ea5b,
        0xf5e4d6d9243bca81,
        0x2714208ba14d04c8,
        -11,
        0x0,
    ), // j=8196
    q(
        0xb00f21bbe3e388ee,
        0x5f69768284463b9b,
        0x18baa187613466f,
        0x5b94041491764cd7,
        -11,
        0x0,
    ), // j=8197
    q(
        0xd01522dcc4f87991,
        0x14d9d76196d8043a,
        0x179e870f7485c2eb,
        0x7931552a9aec92fb,
        -11,
        0x0,
    ), // j=8198
    q(
        0xf01c2465c5e61b6f,
        0x661e135f49a47c40,
        0x42882a135aa4aa82,
        0x82166812bed98c2d,
        -11,
        0x0,
    ), // j=8199
    q(
        0x881213337898871e,
        0x9a31ba0cbc030352,
        0xdc58134f3ce2ed6e,
        0x6c0826bdc4127939,
        -10,
        0x0,
    ), // j=8200
    q(
        0x98169478296fad41,
        0x7ad1e9c315328f7d,
        0xcc0b6a758f391573,
        0xa0bdfad5f77c4a7f,
        -10,
        0x0,
    ), // j=8201
    q(
        0xa81b9608fc3c50ec,
        0xf105b66ec4703ede,
        0x76406288c82a0e9c,
        0xc06e5c3eaccc9b65,
        -10,
        0x0,
    ), // j=8202
    q(
        0xb82117edf8832797,
        0xd6aef30cd312169a,
        0x24ed9892618f8da1,
        0x6091c8f53e42724e,
        -10,
        0x0,
    ), // j=8203
    q(
        0xc8271a2f2689e388,
        0xe6e2acf8f4d4c249,
        0x830dad0cbcb297de,
        0x6f8eeb67afc8978d,
        -10,
        0x0,
    ), // j=8204
    q(
        0xd82d9cd48f574c00,
        0x28bb3cd9f2a65fb4,
        0x9c8f264a305434a2,
        0x719267af576b8da7,
        -10,
        0x0,
    ), // j=8205
    q(
        0xe8349fe63cb35564,
        0x224a96f5a7471c45,
        0xd39ed746e5b2ba94,
        0xdb742c4b8aeaa82e,
        -10,
        0x0,
    ), // j=8206
    q(
        0xf83c236c39273972,
        0xd462b63756c87e80,
        0x157ee3bffb879ef4,
        0x9e384ccad23b6068,
        -10,
        0x0,
    ), // j=8207
    q(
        0x842213b747fec7bb,
        0x3ff51287882500ed,
        0x124d4848d57cf1e2,
        0xca3575b044a7e9d6,
        -9,
        0x0,
    ), // j=8208
    q(
        0x8c2655faa6a1323f,
        0x1ab9679b55f78a6a,
        0x84963a91b59a785c,
        0xf77577a5e4380677,
        -9,
        0x0,
    ), // j=8209
    q(
        0x942ad8843ee1a9cd,
        0x17e4b7ac6c600cb4,
        0x6767118f1a71745b,
        0x98a85668eda9496f,
        -9,
        0x0,
    ), // j=8210
    q(
        0x9c2f9b581787cf0d,
        0xfd1a09c848e3950d,
        0xe0e66fad558345db,
        0xd0914651b6655eb2,
        -9,
        0x0,
    ), // j=8211
    q(
        0xa4349e7a37bc21ed,
        0x318b2ddd9d0a33b3,
        0x9dd7a4359a20f4ae,
        0x176ea6faed5bf263,
        -9,
        0x0,
    ), // j=8212
    q(
        0xac39e1eea7080dbc,
        0x9dd91e52c79fd070,
        0x184596be172aa3d1,
        0x8a86b1bb367fee8,
        -9,
        0x0,
    ), // j=8213
    q(
        0xb43f65b96d55f55a,
        0x72de1d99ce252efd,
        0x149ec47368e2b10f,
        0xb294ccdf83577dc0,
        -9,
        0x0,
    ), // j=8214
    q(
        0xbc4529de92f13f58,
        0xd7bd1d62ef25480d,
        0x7b1a44d708e0875b,
        0x83a3462cb58566da,
        -9,
        0x0,
    ), // j=8215
    q(
        0xc44b2e6220866227,
        0x7f921124f1ecb59e,
        0x7696655fbc6715a6,
        0xb820b79a7e7be96f,
        -9,
        0x0,
    ), // j=8216
    q(
        0xcc5173481f22f03f,
        0x271ee1cd6d5cdf9d,
        0x808228274a503b4b,
        0x3ec027918b227262,
        -9,
        0x0,
    ), // j=8217
    q(
        0xd457f8949835a44e,
        0xfad0cc8b5faea8cb,
        0xa39dee1517d770f7,
        0x87b62eb6a5071ae6,
        -9,
        0x0,
    ), // j=8218
    q(
        0xdc5ebe4b958e6d6b,
        0xe57a0acb9d5cd4de,
        0xd926113c7cf9cae4,
        0x2cc6a626c5980669,
        -9,
        0x0,
    ), // j=8219
    q(
        0xe465c471215e7b41,
        0xc81bb5a8d789f443,
        0x8c30a4efa2085a91,
        0xd8416fa14d8a0531,
        -9,
        0x0,
    ), // j=8220
    q(
        0xec6d0b0946384a46,
        0x9b1beb40437575f4,
        0x86e839aee0bd3623,
        0x447c2a52014276c5,
        -9,
        0x0,
    ), // j=8221
    q(
        0xf47492180f0fafef,
        0x7944509046652d98,
        0xb65fa4f60aca7f76,
        0x4229769700e69546,
        -9,
        0x0,
    ), // j=8222
    q(
        0xfc7c59a18739e6e7,
        0x94e51ebff53a2f15,
        0x12a476e601733b9f,
        0xe7eb2f0e037ceedb,
        -9,
        0x0,
    ), // j=8223
    q(
        0x824230d4dd36cda4,
        0x8bbc7f765b13ebbe,
        0x68772abd1ce3258c,
        0xe7cf18b488213d56,
        -8,
        0x0,
    ), // j=8224
    q(
        0x8646551a5a617b6b,
        0xf61305ef7390939c,
        0x1819673e1d680b66,
        0x3bb660c119045dcb,
        -8,
        0x0,
    ), // j=8225
    q(
        0x8a4a99a34159d69f,
        0x3abc32a78afd4b7a,
        0xea68f0383acd9ff4,
        0xe7d3305627ebab51,
        -8,
        0x0,
    ), // j=8226
    q(
        0x8e4efe71988d8426,
        0x17596a598cb29436,
        0x3dddd5d01649b409,
        0x314d41b7d5759903,
        -8,
        0x0,
    ), // j=8227
    q(
        0x92538387669afa1b,
        0x1c890bee9a9d743c,
        0x7139a25d67ed976c,
        0x715b9888be5228e7,
        -8,
        0x0,
    ), // j=8228
    q(
        0x965828e6b25185ec,
        0xeaafbd07b543145c,
        0xb28914b789a13376,
        0xc286d314221430a0,
        -8,
        0x0,
    ), // j=8229
    q(
        0x9a5cee9182b15280,
        0x6517bc4112d64b17,
        0x3e099f46da82a60f,
        0x5ac8c579eeb8644c,
        -8,
        0x0,
    ), // j=8230
    q(
        0x9e61d489deeb6e53,
        0xdb94a1dfd653d3a5,
        0x46503739bf42fb2e,
        0xeabea04e3ce90eed,
        -8,
        0x0,
    ), // j=8231
    q(
        0xa266dad1ce61d1a3,
        0x2ada01ce7ed3607f,
        0x99d41a958f292523,
        0x2b08613964628dc6,
        -8,
        0x0,
    ), // j=8232
    q(
        0xa66c016b58a7648c,
        0xd3b36c029ea7bb5d,
        0x36f49e73617ad152,
        0x967313472d10eeee,
        -8,
        0x0,
    ), // j=8233
    q(
        0xaa71485885800538,
        0x94c529f32403828,
        0x253f332743a0ff31,
        0x6548b3ed5877119a,
        -8,
        0x0,
    ), // j=8234
    q(
        0xae76af9b5ce08dfb,
        0xb6b6676248bba138,
        0xb6c98155115da0b7,
        0x6fcf6732c378b707,
        -8,
        0x0,
    ), // j=8235
    q(
        0xb27c3735e6eedb86,
        0x7bdd0c2a9c7a679a,
        0x5fb1c32c4c750e98,
        0xb5b84cc7549d184a,
        -8,
        0x0,
    ), // j=8236
    q(
        0xb47f0724b1906935,
        0x23deb274e953a258,
        0x990d7e42e0f2ed1b,
        0xe6c4e93f7ba138fe,
        -8,
        0x0,
    ), // j=8237
];
// END GENERATED LOG_INV_3_2_2
