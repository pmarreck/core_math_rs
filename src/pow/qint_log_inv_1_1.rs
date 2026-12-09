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
// Source map: `LOG_INV_3_1_1` is rows 1 to 55 of the table `LOG_INV_3_1` of qint.h (lines 1142-1235).

//! The table `_LOG_INV_3_1` of `cr_pow` (`qint.h`): `LOG_INV_3_1[i-90]` approximates -log(INVERSE_3_1[i-90]).
//! Part 1: rows 1 to 55.

use super::qint::{Qint, q};

// BEGIN GENERATED LOG_INV_3_1_1 from pow/qint.h _LOG_INV_3_1 (tools/tables)
pub(super) const LOG_INV_3_1_1: [Qint; 55] = [
    q(
        0xb1641795ce3ca97b,
        0x7af915300e517391,
        0x362aee92bfa25a80,
        0x1646679ea2568305,
        -2,
        0x1,
    ), // i=90
    q(
        0xabb3b8ba2ad362a4,
        0xd5b6506cc17a01f1,
        0x706866327ef7c050,
        0x628f2d55f109eac9,
        -2,
        0x1,
    ), // i=91
    q(
        0xa5f2fcabbbc506da,
        0x64ca4fb7ec323d72,
        0xa68b0ce7a5e0a7ea,
        0xd6cad0f0b6c847ef,
        -2,
        0x1,
    ), // i=92
    q(
        0xa0218434353f1de8,
        0x6093efa632530ac8,
        0x304fb3b2345b41a9,
        0xe440d92b32eac488,
        -2,
        0x1,
    ), // i=93
    q(
        0x9bb93315fec2d792,
        0xa7589fba0865790d,
        0x82b75e91fcdfa14e,
        0x98d12c3138e33333,
        -2,
        0x1,
    ), // i=94
    q(
        0x95c981d5c4e924ed,
        0x29404f5aa577d6b1,
        0xba0ea3f2ae1e1d07,
        0x758e4ab7f718ea9f,
        -2,
        0x1,
    ), // i=95
    q(
        0x914a0fde7bcb2d12,
        0x1429ed3aea197a5d,
        0x355a6f4f0ec5ce8f,
        0xc4eca5fff76cbf20,
        -2,
        0x1,
    ), // i=96
    q(
        0x8b3ae55d5d30701c,
        0xe63eab883717047e,
        0xcfa09487833ea69,
        0x8791b8732b281e2f,
        -2,
        0x1,
    ), // i=97
    q(
        0x86a35abcd5ba5903,
        0xec81c3cbd925cccf,
        0x6a2f869f2c41ea0a,
        0x261913d1bbc49faf,
        -2,
        0x1,
    ), // i=98
    q(
        0x8073622d6a80e634,
        0x6a97009015316070,
        0x9f1d0d49f7cf8122,
        0xc0baf08f2dd617cf,
        -2,
        0x1,
    ), // i=99
    q(
        0xf7856e5ee2c9b290,
        0xc6f2a1b84190a7d6,
        0x94261a0e91f0e8f2,
        0x960d286867d7da8d,
        -3,
        0x1,
    ), // i=100
    q(
        0xee0de5055f63eb06,
        0x98a33316df83ba56,
        0xa28f0225cea42f20,
        0xc8c87785c07b059d,
        -3,
        0x1,
    ), // i=101
    q(
        0xe47fbe3cd4d10d61,
        0x2ec0f797fdcd1257,
        0x1d97a9d046b706c5,
        0xc3c4cfd592ff1d1b,
        -3,
        0x1,
    ), // i=102
    q(
        0xdada8cf47dad2374,
        0x4ffb833c3409ee78,
        0x3713df786be7d79f,
        0xdfdccbdb9cc5e4fc,
        -3,
        0x1,
    ), // i=103
    q(
        0xd11de0ff15ab18c9,
        0xb88d83d4cc613f1f,
        0x8db36c5996f30e02,
        0x67caaac70b1e203f,
        -3,
        0x1,
    ), // i=104
    q(
        0xc74946f4436a0552,
        0xc4f5cb531201c0d0,
        0xe377c62941756dda,
        0xbf31ff26e7952aa7,
        -3,
        0x1,
    ), // i=105
    q(
        0xbd5c481086c848df,
        0x1b596b503040323f,
        0xf0a4a6c408595abb,
        0x18b2e81de5a7413d,
        -3,
        0x1,
    ), // i=106
    q(
        0xb3566a13956a86f6,
        0xff1b1e1574d9fd53,
        0xd790e4993973cb21,
        0xb570c1978023c83,
        -3,
        0x1,
    ), // i=107
    q(
        0xa9372f1d0da1bd17,
        0x200eb71e58cd36de,
        0x631daa222aa1cc5e,
        0xc53df36a99bd161e,
        -3,
        0x1,
    ), // i=108
    q(
        0x9efe158766314e54,
        0xc571827efe892fc4,
        0x5fb87ab4717a500,
        0x73890974d65b5cfd,
        -3,
        0x1,
    ), // i=109
    q(
        0x981eb8c723fe97f4,
        0xa31c134fb702d431,
        0xa1267633d7a950a6,
        0xf1d435478be2e98d,
        -3,
        0x1,
    ), // i=110
    q(
        0x8db956a97b3d0148,
        0x3023472cd739f9de,
        0x3f642654cbb04a9b,
        0x501b839196278b37,
        -3,
        0x1,
    ), // i=111
    q(
        0x8338a89652cb7150,
        0xc647eb86498c2ce1,
        0x6fdaaacd24ed99fc,
        0x73619b3ac0a2580e,
        -3,
        0x1,
    ), // i=112
    q(
        0xf85186008b15330b,
        0xe64b8b775997898d,
        0x3474d3375b525967,
        0x1851f0a96f698496,
        -4,
        0x1,
    ), // i=113
    q(
        0xe2f2a47ade3a18ae,
        0xb0bf7c0b0d8bb4ec,
        0xb357c6e1bb965608,
        0xb1f3fb65de3326ac,
        -4,
        0x1,
    ), // i=114
    q(
        0xd49369d256ab1b28,
        0x5e9154e1d5263cd4,
        0xfb3f11769cc680ef,
        0x5588fd21488d3117,
        -4,
        0x1,
    ), // i=115
    q(
        0xbed3b36bd8966422,
        0x240644d7d9ed08ae,
        0x8bd331e0f0163a57,
        0xad0c8b665d0ba662,
        -4,
        0x1,
    ), // i=116
    q(
        0xb032c549ba861d8e,
        0xf74e27bc92ce336a,
        0x476c441f8cbfb247,
        0xb421b4cceddb6dec,
        -4,
        0x1,
    ), // i=117
    q(
        0xa176e5f5323781dd,
        0xd4f935996c92e8cb,
        0xb1ed0cd9e5eb16c4,
        0xd070037b7a65dbb6,
        -4,
        0x1,
    ), // i=118
    q(
        0x8b29b7751bd70743,
        0x12e0b9ee992f236d,
        0x21482d3342d35569,
        0xbf365c4132567724,
        -4,
        0x1,
    ), // i=119
    q(
        0xf85186008b15330b,
        0xe64b8b775997898d,
        0x3474d3375b525967,
        0x1851f0a96f698496,
        -5,
        0x1,
    ), // i=120
    q(
        0xda16eb88cb8df614,
        0x68a63ecfb66e94ab,
        0xce26340fc53dc9e7,
        0x7778bea9e4485112,
        -5,
        0x1,
    ), // i=121
    q(
        0xac52dd7e4726a463,
        0x547a963a91bb3012,
        0x6146c24c8704d774,
        0x9181c8e24fdd9bf3,
        -5,
        0x1,
    ), // i=122
    q(
        0x8d86cc491ecbfe16,
        0x51776453b7e8254d,
        0x1fe3399d400c4228,
        0x939ae69b03a586bc,
        -5,
        0x1,
    ), // i=123
    q(
        0xdcfe013d7c8cbfde,
        0xa32dbac46f30cffe,
        0xda998fa29b9bb98b,
        0x121d35ae45b4e2e1,
        -6,
        0x1,
    ), // i=124
    q(
        0x9e75221a352ba779,
        0xa52b7ea62f2198d0,
        0x797189a4ceffb772,
        0x67b1205aea8ed5f1,
        -6,
        0x1,
    ), // i=125
    q(
        0xbee23afc0853b6e9,
        0x289782c20df350a1,
        0x4943001d3f0647d1,
        0x907db46b91a9be11,
        -7,
        0x1,
    ), // i=126
    q(0x0, 0x0, 0x0, 0x0, 255, 0x1), // i=127
    q(0x0, 0x0, 0x0, 0x0, 255, 0x1), // i=128
    q(
        0xc122451c45155104,
        0xb16137f09a002b3c,
        0x114425f06f494d45,
        0xe2fa6c6fbca3a43a,
        -7,
        0x0,
    ), // i=129
    q(
        0xa195492cc06604e6,
        0x4a18dff7cdb4ae5c,
        0x1b120e15ca3dceb7,
        0x62148cc46c40db43,
        -6,
        0x0,
    ), // i=130
    q(
        0xe31e9760a5578c63,
        0xf9eb2f284f31c35c,
        0x739276a47bc0067f,
        0x13d3be097b445a02,
        -6,
        0x0,
    ), // i=131
    q(
        0x8a4f1f2002d46756,
        0x5be970314148c644,
        0xd7177b23dafc1e78,
        0x62496477de5b9b70,
        -5,
        0x0,
    ), // i=132
    q(
        0xab8ae2601e777722,
        0x3b89d7f254f8d4d,
        0x7fea49aded4406bd,
        0xbd68cbc383b2b959,
        -5,
        0x0,
    ), // i=133
    q(
        0xcd0c3dab9ef3dd1b,
        0x13b26f298aa357c8,
        0x307b8ee396d79ef6,
        0x801ddc72263552e3,
        -5,
        0x0,
    ), // i=134
    q(
        0xe65b9e6eed965c36,
        0xe09f5fe2058d6005,
        0xb58f9a65c1043b41,
        0xe2faca238c300fa9,
        -5,
        0x0,
    ), // i=135
    q(
        0x842cc5acf1d03445,
        0x1fecdfa819b96097,
        0xe362c7f8dd18e5cb,
        0x2c885ebb0a67bc24,
        -4,
        0x0,
    ), // i=136
    q(
        0x9103dae3c2a4ec67,
        0xe0863df62ab56719,
        0xe0c7d4d12db021b8,
        0x55776e4da79f922a,
        -4,
        0x0,
    ), // i=137
    q(
        0xa242f01edefd6a37,
        0x469355b78dc796e2,
        0xb3c575a2031956ec,
        0x395fd54d8695b022,
        -4,
        0x0,
    ), // i=138
    q(
        0xaf4ad26cbc8e5be7,
        0xe8b8b88a14ff0cd,
        0x9ad6b7f2deaa8ae6,
        0x47e37e4affafd5a1,
        -4,
        0x0,
    ), // i=139
    q(
        0xc0cbf17a071f80dc,
        0xf96ffdf76a147ccc,
        0x3700761ca4fb5278,
        0xf6961709acabf991,
        -4,
        0x0,
    ), // i=140
    q(
        0xce06196a692a41fb,
        0xbe3ccc15326765f,
        0x733187c6d6f39bb8,
        0xe3f54edc6e2e0350,
        -4,
        0x0,
    ), // i=141
    q(
        0xdb56446d6ad8deff,
        0xa8112e35a60e6374,
        0xdd62571dda9ce602,
        0xe44b58c81d361f18,
        -4,
        0x0,
    ), // i=142
    q(
        0xe8bcbc410c9b219d,
        0xaf7df76ad29e5b5f,
        0xe6a09f8913389334,
        0x7de7a2535752b786,
        -4,
        0x0,
    ), // i=143
    q(
        0xf639cc185088fe5d,
        0x4066e87f2c0f733f,
        0x8296a39b87519924,
        0x5a18333a98b0adbc,
        -4,
        0x0,
    ), // i=144
];
// END GENERATED LOG_INV_3_1_1
