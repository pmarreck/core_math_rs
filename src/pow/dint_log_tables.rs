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
// ExNative translated this table into Rust from src/binary64/pow/dint.h of CORE-MATH at the pinned revision 4531625f19bbc37c122cb3a6d3084c00db98a70a.
// Source map: `LOG_INV_2_1` is the table `LOG_INV_2_1` of dint.h (lines 840-933). `LOG_INV_2_2` is the table `LOG_INV_2_2` of dint.h (lines 943-1073).

//! The tables of -log(r) of the second iteration of `cr_pow` (`dint.h`): `LOG_INV_2_1[i-90]` approximates -log(INVERSE_2_1[i-90]).

use super::dint::{Dint, d};

// BEGIN GENERATED LOG_INV_2_1 from pow/dint.h _LOG_INV_2_1 (tools/tables)
pub(super) const LOG_INV_2_1: [Dint; 92] = [
    d(0xb1641795ce3ca97b, 0x7af915300e517391, -2, 0x1), // i=90
    d(0xabb3b8ba2ad362a4, 0xd5b6506cc17a01f1, -2, 0x1), // i=91
    d(0xa5f2fcabbbc506da, 0x64ca4fb7ec323d73, -2, 0x1), // i=92
    d(0xa0218434353f1de8, 0x6093efa632530ac8, -2, 0x1), // i=93
    d(0x9bb93315fec2d792, 0xa7589fba0865790e, -2, 0x1), // i=94
    d(0x95c981d5c4e924ed, 0x29404f5aa577d6b2, -2, 0x1), // i=95
    d(0x914a0fde7bcb2d12, 0x1429ed3aea197a5d, -2, 0x1), // i=96
    d(0x8b3ae55d5d30701c, 0xe63eab883717047e, -2, 0x1), // i=97
    d(0x86a35abcd5ba5903, 0xec81c3cbd925cccf, -2, 0x1), // i=98
    d(0x8073622d6a80e634, 0x6a97009015316071, -2, 0x1), // i=99
    d(0xf7856e5ee2c9b290, 0xc6f2a1b84190a7d7, -3, 0x1), // i=100
    d(0xee0de5055f63eb06, 0x98a33316df83ba57, -3, 0x1), // i=101
    d(0xe47fbe3cd4d10d61, 0x2ec0f797fdcd1257, -3, 0x1), // i=102
    d(0xdada8cf47dad2374, 0x4ffb833c3409ee78, -3, 0x1), // i=103
    d(0xd11de0ff15ab18c9, 0xb88d83d4cc613f20, -3, 0x1), // i=104
    d(0xc74946f4436a0552, 0xc4f5cb531201c0d1, -3, 0x1), // i=105
    d(0xbd5c481086c848df, 0x1b596b5030403240, -3, 0x1), // i=106
    d(0xb3566a13956a86f6, 0xff1b1e1574d9fd54, -3, 0x1), // i=107
    d(0xa9372f1d0da1bd17, 0x200eb71e58cd36de, -3, 0x1), // i=108
    d(0x9efe158766314e54, 0xc571827efe892fc4, -3, 0x1), // i=109
    d(0x981eb8c723fe97f4, 0xa31c134fb702d432, -3, 0x1), // i=110
    d(0x8db956a97b3d0148, 0x3023472cd739f9de, -3, 0x1), // i=111
    d(0x8338a89652cb7150, 0xc647eb86498c2ce1, -3, 0x1), // i=112
    d(0xf85186008b15330b, 0xe64b8b775997898d, -4, 0x1), // i=113
    d(0xe2f2a47ade3a18ae, 0xb0bf7c0b0d8bb4ed, -4, 0x1), // i=114
    d(0xd49369d256ab1b28, 0x5e9154e1d5263cd5, -4, 0x1), // i=115
    d(0xbed3b36bd8966422, 0x240644d7d9ed08af, -4, 0x1), // i=116
    d(0xb032c549ba861d8e, 0xf74e27bc92ce336a, -4, 0x1), // i=117
    d(0xa176e5f5323781dd, 0xd4f935996c92e8cc, -4, 0x1), // i=118
    d(0x8b29b7751bd70743, 0x12e0b9ee992f236d, -4, 0x1), // i=119
    d(0xf85186008b15330b, 0xe64b8b775997898d, -5, 0x1), // i=120
    d(0xda16eb88cb8df614, 0x68a63ecfb66e94ac, -5, 0x1), // i=121
    d(0xac52dd7e4726a463, 0x547a963a91bb3012, -5, 0x1), // i=122
    d(0x8d86cc491ecbfe16, 0x51776453b7e8254d, -5, 0x1), // i=123
    d(0xdcfe013d7c8cbfde, 0xa32dbac46f30cfff, -6, 0x1), // i=124
    d(0x9e75221a352ba779, 0xa52b7ea62f2198d0, -6, 0x1), // i=125
    d(0xbee23afc0853b6e9, 0x289782c20df350a1, -7, 0x1), // i=126
    d(0x0, 0x0, 127, 0x1),                              // i=127
    d(0x0, 0x0, 127, 0x1),                              // i=128
    d(0xc122451c45155104, 0xb16137f09a002b3c, -7, 0x0), // i=129
    d(0xa195492cc06604e6, 0x4a18dff7cdb4ae5c, -6, 0x0), // i=130
    d(0xe31e9760a5578c63, 0xf9eb2f284f31c35c, -6, 0x0), // i=131
    d(0x8a4f1f2002d46756, 0x5be970314148c645, -5, 0x0), // i=132
    d(0xab8ae2601e777722, 0x3b89d7f254f8d4d, -5, 0x0),  // i=133
    d(0xcd0c3dab9ef3dd1b, 0x13b26f298aa357c8, -5, 0x0), // i=134
    d(0xe65b9e6eed965c36, 0xe09f5fe2058d6006, -5, 0x0), // i=135
    d(0x842cc5acf1d03445, 0x1fecdfa819b96098, -4, 0x0), // i=136
    d(0x9103dae3c2a4ec67, 0xe0863df62ab5671a, -4, 0x0), // i=137
    d(0xa242f01edefd6a37, 0x469355b78dc796e3, -4, 0x0), // i=138
    d(0xaf4ad26cbc8e5be7, 0xe8b8b88a14ff0ce, -4, 0x0),  // i=139
    d(0xc0cbf17a071f80dc, 0xf96ffdf76a147ccc, -4, 0x0), // i=140
    d(0xce06196a692a41fb, 0xbe3ccc15326765f, -4, 0x0),  // i=141
    d(0xdb56446d6ad8deff, 0xa8112e35a60e6375, -4, 0x0), // i=142
    d(0xe8bcbc410c9b219d, 0xaf7df76ad29e5b60, -4, 0x0), // i=143
    d(0xf639cc185088fe5d, 0x4066e87f2c0f7340, -4, 0x0), // i=144
    d(0x842cc5acf1d03445, 0x1fecdfa819b96098, -3, 0x0), // i=145
    d(0x8b064012593d85a5, 0x52013c7a80ad089b, -3, 0x0), // i=146
    d(0x91eb89524e100d23, 0x8fd3df5c52d67e7b, -3, 0x0), // i=147
    d(0x98dcca69d27c263b, 0x8e94203f336fc8c5, -3, 0x0), // i=148
    d(0x9fda2d2cc9465c4f, 0x32b9565f5355182, -3, 0x0),  // i=149
    d(0xa6e3dc4bde0e3cdb, 0x570ff874170d2a9, -3, 0x0),  // i=150
    d(0xab9be6480c66ea9e, 0x9ae21fd871b8d27c, -3, 0x0), // i=151
    d(0xb2ba75f46099cf8b, 0x2c3c2e77904afa78, -3, 0x0), // i=152
    d(0xb9e5c83a7e8a655b, 0xcbffe9661fe72421, -3, 0x0), // i=153
    d(0xc11e0b2a8d1e0ddb, 0x9a631e830fd30904, -3, 0x0), // i=154
    d(0xc8636dcfe5e6ca0a, 0x88e72835b3292d50, -3, 0x0), // i=155
    d(0xcd43bc6f5d51c3e8, 0xfbfb0e3f0fd23074, -3, 0x0), // i=156
    d(0xd49f69e456cf1b79, 0x5f53bd2e406e66e7, -3, 0x0), // i=157
    d(0xdc08b985c11e9068, 0x3b9cd767c3b1ac53, -3, 0x0), // i=158
    d(0xe1014558bfcda3e2, 0x35470a74be1230ec, -3, 0x0), // i=159
    d(0xe881bf932af3dac0, 0xc524848e3443e040, -3, 0x0), // i=160
    d(0xed89ed86a44a01aa, 0x11d49f96cb88317b, -3, 0x0), // i=161
    d(0xf52224f82557a459, 0x8dcca8d7f17fa2a9, -3, 0x0), // i=162
    d(0xfa3a589a6f9146d8, 0x388212895529a6fb, -3, 0x0), // i=163
    d(0x80f572b1363487b9, 0xf5bd0b5b3479d5f4, -2, 0x0), // i=164
    d(0x8389c3026ac3139b, 0x62dda9d2270fa1f4, -2, 0x0), // i=165
    d(0x86216b3b0b17188b, 0x163ceae88f720f1e, -2, 0x0), // i=166
    d(0x8a0b3f79b3bc180f, 0x49b55ea7d3730d7, -2, 0x0),  // i=167
    d(0x8cab69dcde17d2f7, 0x3ad1aa142b94f16a, -2, 0x0), // i=168
    d(0x8f4f0b3c44cfa2a2, 0x586e9343c9cfdbac, -2, 0x0), // i=169
    d(0x934b1089a6dc93c1, 0xdf5bb3b60554e152, -2, 0x0), // i=170
    d(0x95f783e6e49a9cfa, 0x4a5004f3ef063313, -2, 0x0), // i=171
    d(0x98a78f0e9ae71d85, 0x2cdec34784707839, -2, 0x0), // i=172
    d(0x9b5b3bb5f088b766, 0xd878bbe3d392be25, -2, 0x0), // i=173
    d(0x9e1293b9998c1daa, 0x5b035eae273a855f, -2, 0x0), // i=174
    d(0xa22c8f029cfa45a9, 0xdb5b709e0b69e773, -2, 0x0), // i=175
    d(0xa4ed3f9de620f666, 0x9b5e973353638c11, -2, 0x0), // i=176
    d(0xa7b1bf5dd4c07d4e, 0x699db68db75e9a7f, -2, 0x0), // i=177
    d(0xaa7a18dbdf0d44aa, 0x604884a8dd76d08a, -2, 0x0), // i=178
    d(0xad4656ddf6fd070c, 0x9ea10260fe452ba2, -2, 0x0), // i=179
    d(0xb0168457848f5f48, 0xbb6f9fb246068d52, -2, 0x0), // i=180
    d(0xb2eaac6a67005513, 0xf4b716f6fec8156b, -2, 0x0), // i=181
];
// END GENERATED LOG_INV_2_1

/// `LOG_INV_2_2[j-8128]` approximates -log(INVERSE_2_2[j-8128]).
// BEGIN GENERATED LOG_INV_2_2 from pow/dint.h _LOG_INV_2_2 (tools/tables)
pub(super) const LOG_INV_2_2: [Dint; 129] = [
    d(0xff015358833c47e1, 0xbb481c8ee141695a, -8, 0x1), // j=8128
    d(0xfb0933b732572a6d, 0x214cca3dd1d4796a, -8, 0x1), // j=8129
    d(0xf710f492711d9d26, 0xfbc7b38b17b2019, -8, 0x1),  // j=8130
    d(0xf31895e84b1a6be6, 0xb76782b9e88c84cb, -8, 0x1), // j=8131
    d(0xef2017b6cba9cf9a, 0x2dc85881664025b5, -8, 0x1), // j=8132
    d(0xeb2779fbfdf96874, 0xce4ab4e678d0ed03, -8, 0x1), // j=8133
    d(0xe72ebcb5ed08382b, 0xb60585f4c4bb6062, -8, 0x1), // j=8134
    d(0xe335dfe2a3a69c2b, 0x59bcffe9d5650564, -8, 0x1), // j=8135
    d(0xdf3ce3802c7647cd, 0x3602021fa93b1e18, -8, 0x1), // j=8136
    d(0xdb43c78c91ea3e8c, 0x9944002534d09b3d, -8, 0x1), // j=8137
    d(0xd74a8c05de46ce3a, 0x87aa95782311a277, -8, 0x1), // j=8138
    d(0xd35130ea1ba18930, 0xb88be10313a1303d, -8, 0x1), // j=8139
    d(0xcf57b63753e14083, 0xad54bc31433dddba, -8, 0x1), // j=8140
    d(0xcb5e1beb90bdfe33, 0xe1b7d813e3f825e1, -8, 0x1), // j=8141
    d(0xc7646204dbc0ff5e, 0x14f8c1be7370f219, -8, 0x1), // j=8142
    d(0xc36a88813e44ae6a, 0xac27c5a6139cd30c, -8, 0x1), // j=8143
    d(0xbf708f5ec1749d3c, 0x2d23a0744e00f594, -8, 0x1), // j=8144
    d(0xbb76769b6e4d7f5c, 0xd235e25fb9644c31, -8, 0x1), // j=8145
    d(0xb77c3e354d9d242b, 0x361ee0bcb5db0449, -8, 0x1), // j=8146
    d(0xb381e62a68027106, 0x18660815da3d7963, -8, 0x1), // j=8147
    d(0xaf876e78c5ed5b77, 0x39c357b6bfdf81b5, -8, 0x1), // j=8148
    d(0xab8cd71e6f9ee35d, 0x5076c62c951204f6, -8, 0x1), // j=8149
    d(0xa79220196d290d15, 0x146244d643f7fa2b, -8, 0x1), // j=8150
    d(0xa3974967c66edba1, 0x62bb0f3208d9a1bb, -8, 0x1), // j=8151
    d(0x9f9c530783244ad2, 0x7926e92808bd580d, -8, 0x1), // j=8152
    d(0x9ba13cf6aace496c, 0x4819e620d5fcc068, -8, 0x1), // j=8153
    d(0x97a6073344c2b34b, 0xdc494943d427214e, -8, 0x1), // j=8154
    d(0x93aab1bb58284b8b, 0xdf0805c4161e404c, -8, 0x1), // j=8155
    d(0x8faf3c8cebf6b6a8, 0x2d615caaa0514c3c, -8, 0x1), // j=8156
    d(0x8bb3a7a606f674a0, 0x85c60c12eca0aedc, -8, 0x1), // j=8157
    d(0x87b7f304afc0db1a, 0x4c207a522524f8de, -8, 0x1), // j=8158
    d(0x83bc1ea6ecc00f81, 0x64243e02c6215a4f, -8, 0x1), // j=8159
    d(0xff805515885e0250, 0x435ab4da6a5bb48d, -9, 0x1), // j=8160
    d(0xf7882d5c7832c6cc, 0x9e06fc84b6ea5e24, -9, 0x1), // j=8161
    d(0xef8fc61eb4b74f6e, 0x91ab122ee427cfb5, -9, 0x1), // j=8162
    d(0xe7971f584945efae, 0x5f832513e3211643, -9, 0x1), // j=8163
    d(0xdf9e390540da5fbe, 0x5e7b48cfeeb85aa8, -9, 0x1), // j=8164
    d(0xd7a51321a611b0c1, 0xb36a9f58eb4ccd08, -9, 0x1), // j=8165
    d(0xcfabada9832a4101, 0x3360751e43c7af35, -9, 0x1), // j=8166
    d(0xc7b20898e203b01e, 0x6fab78aca91193cb, -9, 0x1), // j=8167
    d(0xbfb823ebcc1ed344, 0xeb432409cffdad8d, -9, 0x1), // j=8168
    d(0xb7bdff9e4a9da959, 0x793b5acf3a336462, -9, 0x1), // j=8169
    d(0xafc39bac66434f27, 0xc3ea2cd93f316b34, -9, 0x1), // j=8170
    d(0xa7c8f8122773f38d, 0xfc679a28e9d9f212, -9, 0x1), // j=8171
    d(0x9fce14cb9634cba6, 0xb20f215bd3b58c61, -9, 0x1), // j=8172
    d(0x97d2f1d4ba2c06f0, 0xd1aacedcefe9d377, -9, 0x1), // j=8173
    d(0x8fd78f299aa0c375, 0xcbef6fac33691e95, -9, 0x1), // j=8174
    d(0x87dbecc63e7b01ed, 0xe2f1775134c8da75, -9, 0x1), // j=8175
    d(0xffc0154d588733c5, 0x3c742a7c76356396, -10, 0x1), // j=8176
    d(0xefc7d18dd4485b9e, 0xca47c52b7d7ffce2, -10, 0x1), // j=8177
    d(0xdfcf0e45fbce3e80, 0x7e4cfbd830393b88, -10, 0x1), // j=8178
    d(0xcfd5cb6dd9ef05dd, 0x7370ae83f9e72748, -10, 0x1), // j=8179
    d(0xbfdc08fd78c229b9, 0xe6dbb624f9739782, -10, 0x1), // j=8180
    d(0xafe1c6ece1a058dd, 0x97fa2fd0c9dc723e, -10, 0x1), // j=8181
    d(0x9fe705341d236102, 0x7199cd06ae5d39b3, -10, 0x1), // j=8182
    d(0x8febc3cb332616ff, 0x7b6d1248c3e1fd40, -10, 0x1), // j=8183
    d(0xffe0055455887de0, 0x26828c92649a3a39, -11, 0x1), // j=8184
    d(0xdfe7839214b4e8ae, 0xda6959f7f0e01bf0, -11, 0x1), // j=8185
    d(0xbfee023faf0c2480, 0xb47505bfa5a03b06, -11, 0x1), // j=8186
    d(0x9ff3814d2e4a36b2, 0xa8740b91c95df537, -11, 0x1), // j=8187
    d(0xfff0015535588833, 0x3c56c598c659c2a3, -12, 0x1), // j=8188
    d(0xbff7008ff5e0c257, 0x379eba7e6465ff63, -12, 0x1), // j=8189
    d(0xfff8005551558885, 0xde026e271ee0549d, -13, 0x1), // j=8190
    d(0x0, 0x0, 127, 0x1),                              // j=8191
    d(0x0, 0x0, 127, 0x1),                              // j=8192
    d(0xc004802401440c26, 0xdfeb485085f6f454, -13, 0x0), // j=8193
    d(0xa00640535a37a37a, 0x6bc1e20eac8448b4, -12, 0x0), // j=8194
    d(0xe00c40e4bd6e4efd, 0xc72446cc1bf728bd, -12, 0x0), // j=8195
    d(0x900a20f319a3e273, 0x569b26aaa485ea5c, -11, 0x0), // j=8196
    d(0xb00f21bbe3e388ee, 0x5f69768284463b9b, -11, 0x0), // j=8197
    d(0xd01522dcc4f87991, 0x14d9d76196d8043a, -11, 0x0), // j=8198
    d(0xf01c2465c5e61b6f, 0x661e135f49a47c40, -11, 0x0), // j=8199
    d(0x881213337898871e, 0x9a31ba0cbc030353, -10, 0x0), // j=8200
    d(0x98169478296fad41, 0x7ad1e9c315328f7e, -10, 0x0), // j=8201
    d(0xa81b9608fc3c50ec, 0xf105b66ec4703ede, -10, 0x0), // j=8202
    d(0xb82117edf8832797, 0xd6aef30cd312169a, -10, 0x0), // j=8203
    d(0xc8271a2f2689e388, 0xe6e2acf8f4d4c24a, -10, 0x0), // j=8204
    d(0xd82d9cd48f574c00, 0x28bb3cd9f2a65fb5, -10, 0x0), // j=8205
    d(0xe8349fe63cb35564, 0x224a96f5a7471c46, -10, 0x0), // j=8206
    d(0xf83c236c39273972, 0xd462b63756c87e80, -10, 0x0), // j=8207
    d(0x842213b747fec7bb, 0x3ff51287882500ed, -9, 0x0), // j=8208
    d(0x8c2655faa6a1323f, 0x1ab9679b55f78a6b, -9, 0x0), // j=8209
    d(0x942ad8843ee1a9cd, 0x17e4b7ac6c600cb4, -9, 0x0), // j=8210
    d(0x9c2f9b581787cf0d, 0xfd1a09c848e3950e, -9, 0x0), // j=8211
    d(0xa4349e7a37bc21ed, 0x318b2ddd9d0a33b4, -9, 0x0), // j=8212
    d(0xac39e1eea7080dbc, 0x9dd91e52c79fd070, -9, 0x0), // j=8213
    d(0xb43f65b96d55f55a, 0x72de1d99ce252efd, -9, 0x0), // j=8214
    d(0xbc4529de92f13f58, 0xd7bd1d62ef25480d, -9, 0x0), // j=8215
    d(0xc44b2e6220866227, 0x7f921124f1ecb59e, -9, 0x0), // j=8216
    d(0xcc5173481f22f03f, 0x271ee1cd6d5cdf9e, -9, 0x0), // j=8217
    d(0xd457f8949835a44e, 0xfad0cc8b5faea8cc, -9, 0x0), // j=8218
    d(0xdc5ebe4b958e6d6b, 0xe57a0acb9d5cd4df, -9, 0x0), // j=8219
    d(0xe465c471215e7b41, 0xc81bb5a8d789f444, -9, 0x0), // j=8220
    d(0xec6d0b0946384a46, 0x9b1beb40437575f5, -9, 0x0), // j=8221
    d(0xf47492180f0fafef, 0x7944509046652d99, -9, 0x0), // j=8222
    d(0xfc7c59a18739e6e7, 0x94e51ebff53a2f15, -9, 0x0), // j=8223
    d(0x824230d4dd36cda4, 0x8bbc7f765b13ebbe, -8, 0x0), // j=8224
    d(0x8646551a5a617b6b, 0xf61305ef7390939c, -8, 0x0), // j=8225
    d(0x8a4a99a34159d69f, 0x3abc32a78afd4b7b, -8, 0x0), // j=8226
    d(0x8e4efe71988d8426, 0x17596a598cb29436, -8, 0x0), // j=8227
    d(0x92538387669afa1b, 0x1c890bee9a9d743c, -8, 0x0), // j=8228
    d(0x965828e6b25185ec, 0xeaafbd07b543145d, -8, 0x0), // j=8229
    d(0x9a5cee9182b15280, 0x6517bc4112d64b17, -8, 0x0), // j=8230
    d(0x9e61d489deeb6e53, 0xdb94a1dfd653d3a5, -8, 0x0), // j=8231
    d(0xa266dad1ce61d1a3, 0x2ada01ce7ed36080, -8, 0x0), // j=8232
    d(0xa66c016b58a7648c, 0xd3b36c029ea7bb5d, -8, 0x0), // j=8233
    d(0xaa71485885800538, 0x94c529f32403828, -8, 0x0),  // j=8234
    d(0xae76af9b5ce08dfb, 0xb6b6676248bba139, -8, 0x0), // j=8235
    d(0xb27c3735e6eedb86, 0x7bdd0c2a9c7a679a, -8, 0x0), // j=8236
    d(0xb47f0724b1906935, 0x23deb274e953a259, -8, 0x0), // j=8237
    d(0xb884bf4697559ffa, 0xdae7e343fa859415, -8, 0x0), // j=8238
    d(0xbc8a97c544fdd5eb, 0x17759bff5c717993, -8, 0x0), // j=8239
    d(0xc09090a2c35aa070, 0x52e7e4dde874dace, -8, 0x0), // j=8240
    d(0xc496a9e11b6eb30c, 0xa88971f8277a4d11, -8, 0x0), // j=8241
    d(0xc89ce382566de587, 0x269de85f0df92588, -8, 0x0), // j=8242
    d(0xcca33d887dbd3a1a, 0x180d255422c3377c, -8, 0x0), // j=8243
    d(0xd0a9b7f59af2e3a2, 0x46da70925ee85c05, -8, 0x0), // j=8244
    d(0xd4b052cbb7d64bcf, 0x37968ceafaf7b453, -8, 0x0), // j=8245
    d(0xd8b70e0cde601954, 0x5dfba4cfdd38a059, -8, 0x0), // j=8246
    d(0xdcbde9bb18ba361b, 0x4ae21abe75d5a19b, -8, 0x0), // j=8247
    d(0xe0c4e5d8713fd576, 0xd3bd4fd98a1e6fe5, -8, 0x0), // j=8248
    d(0xe4cc0266f27d7a57, 0x33cf7d5ebfb93ad3, -8, 0x0), // j=8249
    d(0xe8d33f68a730fd7f, 0x2743c805a4928087, -8, 0x0), // j=8250
    d(0xecda9cdf9a4993ba, 0x5dbeb9795455a5, -8, 0x0),   // j=8251
    d(0xf0e21acdd6e7d412, 0xb6ed80852ae6fd63, -8, 0x0), // j=8252
    d(0xf4e9b935685dbe0b, 0xf237cff1acb306b3, -8, 0x0), // j=8253
    d(0xf8f178185a2ebfd9, 0xd81648249cece4c, -8, 0x0),  // j=8254
    d(0xfcf95778b80fbc98, 0x176cd56887ac7fe9, -8, 0x0), // j=8255
    d(0x8080abac46f38946, 0x662d417ced007a46, -7, 0x0), // j=8256
];
// END GENERATED LOG_INV_2_2
