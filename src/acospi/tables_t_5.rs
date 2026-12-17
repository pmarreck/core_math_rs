// Correctly-rounded acospi of binary64 value.
//
// Copyright (c) 2021-2023 Paul Zimmermann and Tom Hubrecht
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
// ExNative translated these tables into Rust from src/binary64/acospi/acospi.c of CORE-MATH at the revision pinned in flake.nix.

//! The tables of the port of acospi/acospi.c.

use crate::b;

/// The table `T` of acospi/acospi.c.
// BEGIN GENERATED T_5 from acospi/acospi.c T (tools/tables)
pub(super) const T_5: [[f64; 8]; 40] = [
    [
        b(0x3fec94c4dce4df36),
        b(0xbff489a376d74d4a),
        b(0xbfe5371828d689f5),
        b(0xbff098ea983bc81a),
        b(0xbffb41c7553e44d5),
        b(0xc009dced81db0cee),
        b(0xc01a069740e99d3e),
        b(0x3fe410000000ce3a),
    ], // i=160 64.598
    [
        b(0x3fec6b9c3d759d43),
        b(0xbff49f0cc7cc78de),
        b(0xbfe59bf8d496e0a5),
        b(0xbff107ff34ca96bf),
        b(0xbffc4a9ec3cf085d),
        b(0xc00b1e74be94ad62),
        b(0xc01b948d6618c791),
        b(0x3fe43000000151bc),
    ], // i=161 63.983
    [
        b(0x3fec424865a5bd5d),
        b(0xbff4b4dc4ada2061),
        b(0xbfe60380990fe788),
        b(0xbff17b50cbdf1819),
        b(0xbffd6064c91d451e),
        b(0xc00c734b800748d4),
        b(0xc01d3ee52516cd90),
        b(0x3fe4500000001db6),
    ], // i=162 63.759
    [
        b(0x3fec18c8865d29f2),
        b(0xbff4cb14b406a7c6),
        b(0xbfe66dc9826c62f8),
        b(0xbff1f314a31c802c),
        b(0xbffe83e151fd238e),
        b(0xc00ddcd42e5abc65),
        b(0xc01f07f495df89f3),
        b(0x3fe47000000074aa),
    ], // i=163 64.622
    [
        b(0x3febef1bcb0844dc),
        b(0xbff4e1b8d203e315),
        b(0xbfe6daeee5febdfe),
        b(0xbff26f833c35e679),
        b(0xbfffb5eab4b68097),
        b(0xc00f5c8ed433da92),
        b(0xc020792bdb9c7c98),
        b(0x3fe4900000003438),
    ], // i=164 64.232
    [
        b(0x3febc541595689bf),
        b(0xbff4f8cb8f87e796),
        b(0xbfe74b0d76767a38),
        b(0xbff2f0d891164b6b),
        b(0xc0007bb373dccfe2),
        b(0xc0107a0dfafbc8b7),
        b(0xc02180701b77937c),
        b(0x3fe4b0000000192e),
    ], // i=165 64.058
    [
        b(0x3feb9b3851047e91),
        b(0xbff5104ff4b34aa7),
        b(0xbfe7be435969c538),
        b(0xbff3775454f57ccb),
        b(0xc00124a66ad0c529),
        b(0xc011529fdba386de),
        b(0xc0229b552e764ac3),
        b(0x3fe4d0000001249a),
    ], // i=166 64.134
    [
        b(0x3feb70ffcba718d0),
        b(0xbff52849288b1478),
        b(0xbfe834b03e68a7c3),
        b(0xbff4033a3aee1a75),
        b(0xc001d652e929d500),
        b(0xc01238f2ac46f226),
        b(0xc023cb8ef8ce2264),
        b(0x3fe4effffffec6a9),
    ], // i=167 63.577
    [
        b(0x3feb4696dc562ff1),
        b(0xbff540ba729ba7f7),
        b(0xbfe8ae75781e0de9),
        b(0xbff494d2431409b6),
        b(0xc00291479ae64e2d),
        b(0xc0132e118c645cb5),
        b(0xc0251300de69c5bd),
        b(0x3fe50fffffffae2d),
    ], // i=168 63.778
    [
        b(0x3feb1bfc8f8617fe),
        b(0xbff559a73c98e71c),
        b(0xbfe92bb616c4781b),
        b(0xbff52c690d9d9187),
        b(0xc003561e0f2bb8ea),
        b(0xc014331f424c7693),
        b(0xc02673bbfd781335),
        b(0x3fe5300000005920),
    ], // i=169 63.7
    [
        b(0x3feaf12feab06f05),
        b(0xbff573131433bfe7),
        b(0xbfe9ac970524071d),
        b(0xbff5ca503606ec3b),
        b(0xc004257bb0d74299),
        b(0xc0154958a239b463),
        b(0xc027f004d1546b9d),
        b(0x3fe55000000007ae),
    ], // i=170 63.59
    [
        b(0x3feac62fec0ab9e2),
        b(0xbff58d01ad03e283),
        b(0xbfea313f279a93c1),
        b(0xbff66edeb624a635),
        b(0xc0050012d81779dd),
        b(0xc01672173ba3a00d),
        b(0xc0298a626c721398),
        b(0x3fe57000000053aa),
    ], // i=171 63.653
    [
        b(0x3fea9afb8a3e2ee7),
        b(0xbff5a776e28e8334),
        b(0xbfeab9d77d80360f),
        b(0xbff71a71521d762e),
        b(0xc005e6a3f857f620),
        b(0xc017aed456197ee8),
        b(0xc02b45987806e20e),
        b(0x3fe590000000ff9e),
    ], // i=172 63.694
    [
        b(0x3fea6f91b41789c0),
        b(0xbff5c276ba71e8f6),
        b(0xbfeb468b453b210d),
        b(0xbff7cd6b0e5a90ec),
        b(0xc006d9feeda91a38),
        b(0xc019012c482b3248),
        b(0xc02d24bc6968d188),
        b(0x3fe5affffffea651),
    ], // i=173 63.595
    [
        b(0x3fea43f1501e65f5),
        b(0xbff5de0566c31da0),
        b(0xbfebd7882379e5c8),
        b(0xbff88835b0c4255e),
        b(0xc007db046e1d4137),
        b(0xc01a6ae234cfb04c),
        b(0xc02f2b322298994a),
        b(0x3fe5d00000001344),
    ], // i=174 63.268
    [
        b(0x3fea18193c583136),
        b(0xbff5fa274875f554),
        b(0xbfec6cfe4cf9546e),
        b(0xbff94b424d56db05),
        b(0xc008eaa7a180e8fb),
        b(0xc01bede43abf5cf8),
        b(0xc030ae60d2a21c22),
        b(0x3fe5effffffffab9),
    ], // i=175 63.343
    [
        b(0x3fe9ec084dcdb422),
        b(0xbff616e0f21419d9),
        b(0xbfed0720b4782180),
        b(0xbffa1709e11597a6),
        b(0xc00a09efe6d8371e),
        b(0xc01d8c502895732b),
        b(0xc031decc2bace9c4),
        b(0x3fe6100000001ffa),
    ], // i=176 63.384
    [
        b(0x3fe9bfbd50317080),
        b(0xbff634372a8b9516),
        b(0xbfeda6253bf817d1),
        b(0xbffaec0dfb44f60c),
        b(0xc00b39facabde5dd),
        b(0xc01f4878c4aa495d),
        b(0xc033292e501f59c9),
        b(0x3fe6300000004bce),
    ], // i=177 62.89
    [
        b(0x3fe9933705713f5c),
        b(0xbff6522ef03a2634),
        b(0xbfee4a44ea599864),
        b(0xbffbcad977769f87),
        b(0xc00c7bfe362d33c3),
        b(0xc0209275df82f11d),
        b(0xc034901f5629cae3),
        b(0x3fe650000000330a),
    ], // i=178 62.991
    [
        b(0x3fe966742542cdc3),
        b(0xbff670cd7c2fc64f),
        b(0xbfeef3bc2586630c),
        b(0xbffcb40149fec3db),
        b(0xc00dd14adc7aca04),
        b(0xc021923c325c4eaa),
        b(0xc03616805ebdf193),
        b(0x3fe6700000007a8e),
    ], // i=179 62.826
    [
        b(0x3fe939735cae7ff7),
        b(0xbff6901845aa4910),
        b(0xbfefa2caf19003b6),
        b(0xbffda82560d50653),
        b(0xc00f3b4ef03e4691),
        b(0xc022a51b97f16d0a),
        b(0xc037bf8a595e7c32),
        b(0x3fe6900000000cae),
    ], // i=180 62.998
    [
        b(0x3fe90c334d898904),
        b(0xbff6b01505d970f5),
        b(0xbff02bda9abdde68),
        b(0xbffea7f19b8b70ad),
        b(0xc0105dcc9488a31d),
        b(0xc023ccc92a87a329),
        b(0xc0398ed63f054b21),
        b(0x3fe6b000000041f0),
    ], // i=181 62.77
    [
        b(0x3fe8deb28df47c47),
        b(0xbff6d0c9bbe240ea),
        b(0xbff0896182fcc849),
        b(0xbfffb41edc94a510),
        b(0xc01129ee11f0fe07),
        b(0xc0250b27b8dfbdf0),
        b(0xc03b886c8c4d5608),
        b(0x3fe6d00000004f16),
    ], // i=182 62.457
    [
        b(0x3fe8b0efa7c611fa),
        b(0xbff6f23cb13866d8),
        b(0xbff0ea207b824cf7),
        b(0xc00066ba1bb078c3),
        b(0xc01202f91571e00a),
        b(0xc026624d4434b0c4),
        b(0xc03db0cf573fdcfe),
        b(0x3fe6f0000000d3ea),
    ], // i=183 62.484
    [
        b(0x3fe882e917f7d5f5),
        b(0xbff714747e450ae1),
        b(0xbff14e403a64884b),
        b(0xc000fa641f21ded8),
        b(0xc012e9f0b90c751d),
        b(0xc027d4893d5f97c9),
        b(0xc0400688b3928679),
        b(0x3fe70fffffffba87),
    ], // i=184 62.33
    [
        b(0x3fe8549d4df7ed47),
        b(0xbff737780f775926),
        b(0xbff1b5ec1289036a),
        b(0xc00195813a5a6f16),
        b(0xc013dff06ce8bed1),
        b(0xc029646b9f33d3b1),
        b(0xc04151732ee4c78e),
        b(0x3fe7300000001896),
    ], // i=185 62.334
    [
        b(0x3fe8260aab0a4d53),
        b(0xbff75b4eaaa78e78),
        b(0xbff2215228b4bd63),
        b(0xc002388e74a721fe),
        b(0xc014e62ea3eb6f2c),
        b(0xc02b14cd06f5975f),
        b(0xc042bc5c53ce5de0),
        b(0x3fe7500000000ba8),
    ], // i=186 62.142
    [
        b(0x3fe7f72f819da81a),
        b(0xbff77ffff4e90137),
        b(0xbff290a3adaa9d69),
        b(0xc002e412fe94c730),
        b(0xc015fdffd6c0343b),
        b(0xc02ce8d7f39676b3),
        b(0xc0444ae43cd8dadb),
        b(0x3fe76fffffefa109),
    ], // i=187 61.953
    [
        b(0x3fe7c80a1413e209),
        b(0xbff7a593f93c2a1b),
        b(0xbff304151f251a6e),
        b(0xc00398a13124abae),
        b(0xc01728d9ed14eac2),
        b(0xc02ee41360544b04),
        b(0xc0460122bb27ff5d),
        b(0x3fe78ffffffee08b),
    ], // i=188 61.82
    [
        b(0x3fe7989894d80aa7),
        b(0xbff7cc132eb4a884),
        b(0xbff37bde8bd19f81),
        b(0xc00456d7a4dd7912),
        b(0xc01868580fd6de2e),
        b(0xc03085376f69fa61),
        b(0xc047e3bb49161a68),
        b(0x3fe7afffffffce25),
    ], // i=189 61.755
    [
        b(0x3fe768d9249c5ce6),
        b(0xbff7f386809bc4fb),
        b(0xbff3f83be29922a7),
        b(0xc0051f62704542da),
        b(0xc019be3f08a35933),
        b(0xc031b0284955276a),
        b(0xc049f7eed5208dca),
        b(0x3fe7d00000001c2c),
    ], // i=190 61.66
    [
        b(0x3fe738c9d1d679ce),
        b(0xbff81bf7562d8fef),
        b(0xbff4796d46955ba0),
        b(0xc005f2fc86964e14),
        b(0xc01b2c822edad027),
        b(0xc032f5529ded2291),
        b(0xc04c43b83d4762a9),
        b(0x3fe7efffffff90db),
    ], // i=191 61.485
    [
        b(0x3ff71f93c6d63c51),
        b(0xbfc0fa989278b9e8),
        b(0x3fa12e5718944089),
        b(0xbf87279ee5dcae5b),
        b(0x3f71e4f5193c9038),
        b(0xbf5df9bd40debb84),
        b(0x3fe80fffffffc78b),
        b(0x0000000000000000),
    ], // i=192 66.95
    [
        b(0x3ff71d74fd079481),
        b(0xbfc0f205bc1b6ea9),
        b(0x3fa11d06c3c02540),
        b(0xbf8703fa55440ee2),
        b(0x3f71bfae59d98d05),
        b(0xbf5daad1b6208ad8),
        b(0x3fe83000000c4c04),
        b(0x0000000000000000),
    ], // i=193 66.82
    [
        b(0x3ff71b57450b185b),
        b(0xbfc0e97b8744d4e9),
        b(0x3fa10bd10e8918b1),
        b(0xbf86e09fefffe701),
        b(0x3f719ac9a3a4d121),
        b(0xbf5d5ce14b42d997),
        b(0x3fe85000000081ae),
        b(0x0000000000000000),
    ], // i=194 67.683
    [
        b(0x3ff7193a9dcb1183),
        b(0xbfc0e0f9e6a97d75),
        b(0x3fa0fab5c184b761),
        b(0xbf86bd8ef30f0a88),
        b(0x3f717645bed0ee29),
        b(0xbf5d0fe85712628d),
        b(0x3fe86ffffffff97d),
        b(0x0000000000000000),
    ], // i=195 66.726
    [
        b(0x3ff7171f06367b20),
        b(0xbfc0d880cd25cbc6),
        b(0x3fa0e9b4a5f2a742),
        b(0xbf869ac69e0dff6e),
        b(0x3f71522178791ebc),
        b(0xbf5cc3e3404d5cbd),
        b(0x3fe8900000004e0e),
        b(0x0000000000000000),
    ], // i=196 66.731
    [
        b(0x3ff715047d3d6663),
        b(0xbfc0d0102daf2776),
        b(0x3fa0d8cd859d7a3f),
        b(0xbf86784632f1ad8c),
        b(0x3f712e5ba1c65e02),
        b(0xbf5c78ce7cc40d3b),
        b(0x3fe8afffffff68c1),
        b(0x0000000000000000),
    ], // i=197 66.352
    [
        b(0x3ff712eb01d12eab),
        b(0xbfc0c7a7fb5498ac),
        b(0x3fa0c8002adabad0),
        b(0xbf86560cf60253d3),
        b(0x3f710af310c6e4f7),
        b(0xbf5c2ea691c94f3d),
        b(0x3fe8d00000004792),
        b(0x0000000000000000),
    ], // i=198 66.218
    [
        b(0x3ff710d292e52438),
        b(0xbfc0bf4829413bf8),
        b(0x3fa0b74c608ea2ed),
        b(0xbf86341a2dddfad5),
        b(0x3f70e7e69f7eb7cf),
        b(0xbf5be568130d1fbb),
        b(0x3fe8f0000000a53e),
        b(0x0000000000000000),
    ], // i=199 67.838
];
// END GENERATED T_5
