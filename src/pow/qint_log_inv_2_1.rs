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
// Source map: `LOG_INV_3_2_1` is rows 1 to 55 of the table `LOG_INV_3_2` of qint.h (lines 1244-1374).

//! The table `_LOG_INV_3_2` of `cr_pow` (`qint.h`): `LOG_INV_3_2[j-8128]` approximates -log(INVERSE_3_2[j-8128]).
//! Part 1: rows 1 to 55.

use super::qint::{Qint, q};

// BEGIN GENERATED LOG_INV_3_2_1 from pow/qint.h _LOG_INV_3_2 (tools/tables)
pub(super) const LOG_INV_3_2_1: [Qint; 55] = [
    q(
        0xff015358833c47e1,
        0xbb481c8ee1416959,
        0xed961f7cd039d43b,
        0x3813c435abc461e9,
        -8,
        0x1,
    ), // j=8128
    q(
        0xfb0933b732572a6d,
        0x214cca3dd1d4796a,
        0x63275973180916,
        0xce33d61e9d12b379,
        -8,
        0x1,
    ), // j=8129
    q(
        0xf710f492711d9d26,
        0xfbc7b38b17b2019,
        0x53eb4b80e74f4d9f,
        0xec0f1ece69a0881,
        -8,
        0x1,
    ), // j=8130
    q(
        0xf31895e84b1a6be6,
        0xb76782b9e88c84cb,
        0x3765e2cb07bc7842,
        0x1b2970050550b17b,
        -8,
        0x1,
    ), // j=8131
    q(
        0xef2017b6cba9cf9a,
        0x2dc85881664025b4,
        0xce96efdd54fdcc41,
        0xc953aa9864a2c806,
        -8,
        0x1,
    ), // j=8132
    q(
        0xeb2779fbfdf96874,
        0xce4ab4e678d0ed03,
        0x7c9ecdfd8f89db96,
        0xa637f86e778c350c,
        -8,
        0x1,
    ), // j=8133
    q(
        0xe72ebcb5ed08382b,
        0xb60585f4c4bb6062,
        0x1caec15031f4dc54,
        0x197d0a42fdccbac4,
        -8,
        0x1,
    ), // j=8134
    q(
        0xe335dfe2a3a69c2b,
        0x59bcffe9d5650564,
        0x50c342f5fce295a8,
        0xac842dc0defcda11,
        -8,
        0x1,
    ), // j=8135
    q(
        0xdf3ce3802c7647cd,
        0x3602021fa93b1e18,
        0x4f178f6a8fbb9ca5,
        0x4f07c79076670299,
        -8,
        0x1,
    ), // j=8136
    q(
        0xdb43c78c91ea3e8c,
        0x9944002534d09b3d,
        0x2354c6de776e85ab,
        0x7bfb018bb7288d07,
        -8,
        0x1,
    ), // j=8137
    q(
        0xd74a8c05de46ce3a,
        0x87aa95782311a277,
        0x2ba2456733804a75,
        0x33512ca3a3f6fe2b,
        -8,
        0x1,
    ), // j=8138
    q(
        0xd35130ea1ba18930,
        0xb88be10313a1303c,
        0xc17153c5ab3b0225,
        0xe1f11ff3205d196e,
        -8,
        0x1,
    ), // j=8139
    q(
        0xcf57b63753e14083,
        0xad54bc31433dddba,
        0x3d675807b776c8c3,
        0x50075ac879e03385,
        -8,
        0x1,
    ), // j=8140
    q(
        0xcb5e1beb90bdfe33,
        0xe1b7d813e3f825e0,
        0xd24faf76303783f0,
        0x55ff6c2398186fbe,
        -8,
        0x1,
    ), // j=8141
    q(
        0xc7646204dbc0ff5e,
        0x14f8c1be7370f218,
        0xb165fd239443b62c,
        0x237e837cc1f0bdfb,
        -8,
        0x1,
    ), // j=8142
    q(
        0xc36a88813e44ae6a,
        0xac27c5a6139cd30c,
        0x3e814a96bc97e05e,
        0xa2417a23566b2cd7,
        -8,
        0x1,
    ), // j=8143
    q(
        0xbf708f5ec1749d3c,
        0x2d23a0744e00f594,
        0x68f9c68b2e5248,
        0x1d701478d6f6c2b6,
        -8,
        0x1,
    ), // j=8144
    q(
        0xbb76769b6e4d7f5c,
        0xd235e25fb9644c30,
        0x869c4dd8468b27de,
        0x605b72cc1d8025bc,
        -8,
        0x1,
    ), // j=8145
    q(
        0xb77c3e354d9d242b,
        0x361ee0bcb5db0449,
        0x567cab7f031b369,
        0xd9bec487ee14afeb,
        -8,
        0x1,
    ), // j=8146
    q(
        0xb381e62a68027106,
        0x18660815da3d7962,
        0xd14621e31d9f0de1,
        0x8fbb93f3b4e5b10e,
        -8,
        0x1,
    ), // j=8147
    q(
        0xaf876e78c5ed5b77,
        0x39c357b6bfdf81b4,
        0xf2591df10cea40d0,
        0x730872806a501e6e,
        -8,
        0x1,
    ), // j=8148
    q(
        0xab8cd71e6f9ee35d,
        0x5076c62c951204f5,
        0xb058f99c8186daa4,
        0xae0d7dcbc2a675ab,
        -8,
        0x1,
    ), // j=8149
    q(
        0xa79220196d290d15,
        0x146244d643f7fa2a,
        0x90fee0b93d40db31,
        0xe67bce480f351d7b,
        -8,
        0x1,
    ), // j=8150
    q(
        0xa3974967c66edba1,
        0x62bb0f3208d9a1ba,
        0xcdd5aab43dfdb463,
        0x9338ef1dac85e113,
        -8,
        0x1,
    ), // j=8151
    q(
        0x9f9c530783244ad2,
        0x7926e92808bd580c,
        0x9a874314df180c72,
        0x2272c79abfdb422c,
        -8,
        0x1,
    ), // j=8152
    q(
        0x9ba13cf6aace496c,
        0x4819e620d5fcc067,
        0x9066b677760637d4,
        0x308f6e39ffa6ca4c,
        -8,
        0x1,
    ), // j=8153
    q(
        0x97a6073344c2b34b,
        0xdc494943d427214e,
        0x423f0610339ed04b,
        0x185c41879a1a0e44,
        -8,
        0x1,
    ), // j=8154
    q(
        0x93aab1bb58284b8b,
        0xdf0805c4161e404b,
        0xb467a7c6839cc262,
        0x831c3f31eb48d551,
        -8,
        0x1,
    ), // j=8155
    q(
        0x8faf3c8cebf6b6a8,
        0x2d615caaa0514c3b,
        0xf729c68cd270f129,
        0xaab9342f19cba76c,
        -8,
        0x1,
    ), // j=8156
    q(
        0x8bb3a7a606f674a0,
        0x85c60c12eca0aedb,
        0xa3fb0e5c1d39e0e8,
        0x1dca7781b6e7202f,
        -8,
        0x1,
    ), // j=8157
    q(
        0x87b7f304afc0db1a,
        0x4c207a522524f8de,
        0x3d54277ac7f378a6,
        0xa5d1bbca5392d277,
        -8,
        0x1,
    ), // j=8158
    q(
        0x83bc1ea6ecc00f81,
        0x64243e02c6215a4e,
        0xb38c33565546e35c,
        0x19646b6a5fd02489,
        -8,
        0x1,
    ), // j=8159
    q(
        0xff805515885e0250,
        0x435ab4da6a5bb48c,
        0xcd29dd6d72582491,
        0xba6e335a1a33227f,
        -9,
        0x1,
    ), // j=8160
    q(
        0xf7882d5c7832c6cc,
        0x9e06fc84b6ea5e24,
        0x699801dab452e328,
        0x96dc3d1e75ba8032,
        -9,
        0x1,
    ), // j=8161
    q(
        0xef8fc61eb4b74f6e,
        0x91ab122ee427cfb4,
        0x8862e24ccd48f678,
        0x95fa76270a5d0366,
        -9,
        0x1,
    ), // j=8162
    q(
        0xe7971f584945efae,
        0x5f832513e3211642,
        0xa65998dde4dd76e0,
        0xbbb102dc658c60,
        -9,
        0x1,
    ), // j=8163
    q(
        0xdf9e390540da5fbe,
        0x5e7b48cfeeb85aa7,
        0xbcaca74cb74df3d2,
        0x55bfb0c4fdd76008,
        -9,
        0x1,
    ), // j=8164
    q(
        0xd7a51321a611b0c1,
        0xb36a9f58eb4ccd07,
        0x8770a2e82b32cf54,
        0xc9fdca283fb5d971,
        -9,
        0x1,
    ), // j=8165
    q(
        0xcfabada9832a4101,
        0x3360751e43c7af35,
        0x5d10db5217ec2ab8,
        0xc60248447782dce7,
        -9,
        0x1,
    ), // j=8166
    q(
        0xc7b20898e203b01e,
        0x6fab78aca91193cb,
        0x5e4d97ba155a9de6,
        0xcdd79f978d1afd7b,
        -9,
        0x1,
    ), // j=8167
    q(
        0xbfb823ebcc1ed344,
        0xeb432409cffdad8d,
        0x568dc2013b32ced6,
        0x72b53615be59209e,
        -9,
        0x1,
    ), // j=8168
    q(
        0xb7bdff9e4a9da959,
        0x793b5acf3a336461,
        0x9cffddada1c113a2,
        0xb54d414e644993a8,
        -9,
        0x1,
    ), // j=8169
    q(
        0xafc39bac66434f27,
        0xc3ea2cd93f316b33,
        0xbfcaabcf0318ef95,
        0x85a480f694e7b857,
        -9,
        0x1,
    ), // j=8170
    q(
        0xa7c8f8122773f38d,
        0xfc679a28e9d9f212,
        0x487785d971aec0af,
        0x61cbdae5b7255821,
        -9,
        0x1,
    ), // j=8171
    q(
        0x9fce14cb9634cba6,
        0xb20f215bd3b58c60,
        0xd8ba6eedf272eeb0,
        0x574dfcf4f87b33e8,
        -9,
        0x1,
    ), // j=8172
    q(
        0x97d2f1d4ba2c06f0,
        0xd1aacedcefe9d376,
        0xb21c7fe4cdbc5967,
        0xd35c35c4241c3714,
        -9,
        0x1,
    ), // j=8173
    q(
        0x8fd78f299aa0c375,
        0xcbef6fac33691e95,
        0x466fab846a1e3e70,
        0xef6ef4000ffc2f4b,
        -9,
        0x1,
    ), // j=8174
    q(
        0x87dbecc63e7b01ed,
        0xe2f1775134c8da75,
        0x134f09715ee9c6cf,
        0x48be7593379645aa,
        -9,
        0x1,
    ), // j=8175
    q(
        0xffc0154d588733c5,
        0x3c742a7c76356395,
        0xb1d845d134023d8e,
        0x66ad982559cdd0ce,
        -10,
        0x1,
    ), // j=8176
    q(
        0xefc7d18dd4485b9e,
        0xca47c52b7d7ffce2,
        0x13c8ea71e3d8fe30,
        0x8edd8e108ea7f135,
        -10,
        0x1,
    ), // j=8177
    q(
        0xdfcf0e45fbce3e80,
        0x7e4cfbd830393b87,
        0x83304a61505642d8,
        0xceeccccf5069ebf8,
        -10,
        0x1,
    ), // j=8178
    q(
        0xcfd5cb6dd9ef05dd,
        0x7370ae83f9e72748,
        0x140f4a016e0c0d28,
        0x5aea5efc41fa18fd,
        -10,
        0x1,
    ), // j=8179
    q(
        0xbfdc08fd78c229b9,
        0xe6dbb624f9739781,
        0xbbd85b81581c98f8,
        0xe1340de77cd6a600,
        -10,
        0x1,
    ), // j=8180
    q(
        0xafe1c6ece1a058dd,
        0x97fa2fd0c9dc723d,
        0x998985ef1e4636e0,
        0x306c5597c846f0b9,
        -10,
        0x1,
    ), // j=8181
    q(
        0x9fe705341d236102,
        0x7199cd06ae5d39b3,
        0x67da60b1a110ff9,
        0x14c940c27f248ced,
        -10,
        0x1,
    ), // j=8182
];
// END GENERATED LOG_INV_3_2_1
