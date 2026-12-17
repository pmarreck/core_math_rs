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
// BEGIN GENERATED T_1 from acospi/acospi.c T (tools/tables)
pub(super) const T_1: [[f64; 8]; 40] = [
    [
        b(0x3ff921fb54442d18), // 0x4.6989e4b05fa3p-56,
        b(0xbff0000000000000),
        b(0xbcec6c0b6834ba0e),
        b(0xbfc555555551318a),
        b(0xbe3d02e84f046fb0),
        b(0xbfb3330337ffdfc1),
        b(0xbf42e509a02e335b),
        b(0x0000000000000000),
    ], // i=0 72.838
    [
        b(0x3ff909fb4b44253f),
        b(0xbff00012001e6037),
        b(0xbf68005100e28eb9),
        b(0xbfc5562d594993b6),
        b(0xbf6200a8c3965d9c),
        b(0xbfb3355447aa843d),
        b(0xbf5e026a0a5f0aef),
        b(0x3f77fffffffebc6f),
    ], // i=1 64.518
    [
        b(0x3ff8f9fb2a990bfb),
        b(0xbff0003200ea64c8),
        b(0xbf7400bb85b9a23f),
        b(0xbfc557ad73dabcdf),
        b(0xbf6e030d6eae8d23),
        b(0xbfb33914cbc551f1),
        b(0xbf69052bcaec1773),
        b(0x3f8400000000a072),
    ], // i=2 64.379
    [
        b(0x3ff8e9fae1ec5e86),
        b(0xbff00062038483f3),
        b(0xbf7c02029ec97416),
        b(0xbfc559edca9aafc8),
        b(0xbf7504305dafd9f7),
        b(0xbfb33eb677d14e3d),
        b(0xbf7186edf2c1538b),
        b(0x3f8c0000000173dc),
    ], // i=3 65.686
    [
        b(0x3ff8d9fa613b89ea),
        b(0xbff000a2099d022a),
        b(0xbf820222f613b541),
        b(0xbfc55cee95daeca9),
        b(0xbf7b08e7d9b5ed11),
        b(0xbfb3463a5fffc8c4),
        b(0xbf768eb18bc28196),
        b(0x3f91ffffffff1bef),
    ], // i=4 66.481
    [
        b(0x3ff8c9f99881e5bc),
        b(0xbff000f215747cef),
        b(0xbf8603e6d387928a),
        b(0xbfc560b020c3969b),
        b(0xbf8088220a9b46c8),
        b(0xbfb34fa1f513523f),
        b(0xbf7b9aa6a457192f),
        b(0x3f9600000000e7b8),
    ], // i=5 65.068
    [
        b(0x3ff8b9f877b8725b),
        b(0xbff0015229dc21c5),
        b(0xbf8a0671142e6ff1),
        b(0xbfc56532c961ca7b),
        b(0xbf838d6e3dc0130e),
        b(0xbfb35aef04dfe9d2),
        b(0xbf805605e2f608a4),
        b(0x3f99ffffffff24c1),
    ], // i=6 64.966
    [
        b(0x3ff8a9f6eed4e15f),
        b(0xbff001c24a35f6c6),
        b(0xbf8e09e5f7ed0f45),
        b(0xbfc56a7700b9c222),
        b(0xbf8694a48b8af916),
        b(0xbfb36823bad3f08b),
        b(0xbf82e1d1964a6284),
        b(0x3f9e0000000026a6),
    ], // i=7 64.484
    [
        b(0x3ff899f4edc9635a),
        b(0xbff002427a752d4c),
        b(0xbf910734eacbb336),
        b(0xbfc5707d4adc6e00),
        b(0xbf899e1157450dc9),
        b(0xbfb37742a0b7a1e4),
        b(0xbf85714ee0467369),
        b(0x3fa0ffffffffef23),
    ], // i=8 64.459
    [
        b(0x3ff889f26483e1ec),
        b(0xbff002d2bf1e8623),
        b(0xbf930a108f493ffa),
        b(0xbfc577463f00e4f7),
        b(0xbf8caa01713d90be),
        b(0xbfb3884e9f63c6e9),
        b(0xbf8804e8b4c133f6),
        b(0x3fa2fffffffe7e71),
    ], // i=9 64.306
    [
        b(0x3ff879ef42ed5a5b),
        b(0xbff003731d48c3fa),
        b(0xbf950d983139a09e),
        b(0xbfc57ed287a18a0a),
        b(0xbf8fb8c225b0575a),
        b(0xbfb39b4affcb63b0),
        b(0xbf8a9cfaddd34c0c),
        b(0x3fa4fffffffeed7d),
    ], // i=10 64.279
    [
        b(0x3ff869eb78e991c6),
        b(0xbff004239a9d28ae),
        b(0xbf9711de29462b92),
        b(0xbfc58722e29cc767),
        b(0xbf916550a5c8528d),
        b(0xbfb3b03b6be3ce92),
        b(0xbf8d3a6c22377945),
        b(0x3fa6ffffffff6f53),
    ], // i=11 64.782
    [
        b(0x3ff859e6f6564ab3),
        b(0xbff004e43d5805a6),
        b(0xbf9916f4e2d12b6f),
        b(0xbfc590382159cab6),
        b(0xbf92eff6aa2b1545),
        b(0xbfb3c723f003ff56),
        b(0xbf8fdd714b7bc66c),
        b(0x3fa9000000003224),
    ], // i=12 64.33
    [
        b(0x3ff849e1ab0aca76),
        b(0xbff005b50c4957e2),
        b(0xbf9b1ceeddc970fe),
        b(0xbfc59a1328f0f4ca),
        b(0xbf947c7aad7fcc87),
        b(0xbfb3e008fbf7c925),
        b(0xbf91434d9c3786f8),
        b(0x3fab000000004788),
    ], // i=13 64.655
    [
        b(0x3ff839db86d7338e),
        b(0xbff006960ed574a5),
        b(0xbf9d23deb0873651),
        b(0xbfc5a4b4f25842f6),
        b(0xbf960b0499f2ca91),
        b(0xbfb3faef648f515a),
        b(0xbf929b3d747278a6),
        b(0x3facffffffffd82b),
    ], // i=14 65.934
    [
        b(0x3ff829d47983f084),
        b(0xbff007874cf5c462),
        b(0xbf9f2bd709ab30f9),
        b(0xbfc5b01e8a93a2d4),
        b(0xbf979bbcbe4fc61e),
        b(0xbfb417dc652943ad),
        b(0xbf93f6d27b2cbba7),
        b(0x3faf00000000311e),
    ], // i=15 64.868
    [
        b(0x3ff819cc72d142db),
        b(0xbff00888cf398a56),
        b(0xbfa09a7558fed732),
        b(0xbfc5bc5112e92ac2),
        b(0xbf992ecbd6228734),
        b(0xbfb436d5a16421b5),
        b(0xbf95562f384ef754),
        b(0x3fb07fffffff9c8f),
    ], // i=16 64.429
    [
        b(0x3ff809c3627667ce),
        b(0xbff0099a9ec6c1b3),
        b(0xbfa19f9647301316),
        b(0xbfc5c94dc119b20c),
        b(0xbf9ac45b11c2bb6d),
        b(0xbfb457e126dfa8e5),
        b(0xbf96b9c978907f68),
        b(0x3fb18000000005e6),
    ], // i=17 65.118
    [
        b(0x3ff7f9b938215cf2),
        b(0xbff00abcc55b001d),
        b(0xbfa2a557d0d7ef2d),
        b(0xbfc5d715df9d13f0),
        b(0xbf9c5c941edcc181),
        b(0xbfb47b056f437d6e),
        b(0xbf9821e5ff7c96b4),
        b(0x3fb27fffffffc329),
    ], // i=18 65.39
    [
        b(0x3ff7e9ade375e48e),
        b(0xbff00bef4d4c742a),
        b(0xbfa3abc387636164),
        b(0xbfc5e5aacde3426c),
        b(0xbf9df7a130f072f6),
        b(0xbfb4a049625c398e),
        b(0xbf998ec111d7ee37),
        b(0x3fb3800000005926),
    ], // i=19 64.94
    [
        b(0x3ff7d9a1540d593a),
        b(0xbff00d32418ae534),
        b(0xbfa4b2e30d33fc86),
        b(0xbfc5f50e0098f737),
        b(0xbf9f95ad09eb22e6),
        b(0xbfb4c7b4585fc60f),
        b(0xbf9b00ac8c965ef2),
        b(0x3fb47fffffff9be3),
    ], // i=20 64.892
    [
        b(0x3ff7c99379758aa9),
        b(0xbff00e85ada0d548),
        b(0xbfa5bac016a943fd),
        b(0xbfc6054101f1a64e),
        b(0xbfa09b71818f2959),
        b(0xbfb4f14e1c4ac981),
        b(0xbf9c77f8af2a9e24),
        b(0x3fb580000000393c),
    ], // i=21 67.748
    [
        b(0x3ff7b9844330bdde),
        b(0xbff00fe99db49c9a),
        b(0xbfa6c3646b1ad2ee),
        b(0xbfc6164571f4d893),
        b(0xbfa16db78b26044e),
        b(0xbfb51d1eee6a4e68),
        b(0xbf9df4d9ac4c196a),
        b(0x3fb68000000008be),
    ], // i=22 64.168
    [
        b(0x3ff7a973a0b48f84),
        b(0xbff0115e1e89abf8),
        b(0xbfa7ccd9e5e88401),
        b(0xbfc6281d06d1305d),
        b(0xbfa241bef36b774f),
        b(0xbfb54b2f873a0e64),
        b(0xbf9f77bf2f15cceb),
        b(0x3fb7800000001812),
    ], // i=23 65.506
    [
        b(0x3ff79961816995f6),
        b(0xbff012e33d81d053),
        b(0xbfa8d72a77823475),
        b(0xbfc63ac98d33616b),
        b(0xbfa3179e65b8e077),
        b(0xbfb57b891a2a8474),
        b(0xbfa080657ba24afa),
        b(0x3fb880000000b248),
    ], // i=24 64.813
    [
        b(0x3ff7894dd4aad755),
        b(0xbff01479089e89e7),
        b(0xbfa9e26026766e75),
        b(0xbfc64e4ce8a21824),
        b(0xbfa3ef6cebbf9a88),
        b(0xbfb5ae3558a8e26b),
        b(0xbfa14855a81806f4),
        b(0x3fb9800000000ff4),
    ], // i=25 65.081
    [
        b(0x3ff7793889c4dcbd),
        b(0xbff0161f8e827e39),
        b(0xbfaaee85108bd609),
        b(0xbfc662a913df44c8),
        b(0xbfa4c941f2c51075),
        b(0xbfb5e33e75926448),
        b(0xbfa213b9f6f2e7e8),
        b(0x3fba7fffffff17b3),
    ], // i=26 64.919
    [
        b(0x3ff769218ff52aea),
        b(0xbff017d6de72f22b),
        b(0xbfabfba36bd89bd0),
        b(0xbfc677e0214e0178),
        b(0xbfa5a535509624ae),
        b(0xbfb61aaf285d96ec),
        b(0xbfa2e2b593a9222f),
        b(0x3fbb7fffffffb717),
    ], // i=27 64.544
    [
        b(0x3ff75908d669e9ec),
        b(0xbff0199f08594fac),
        b(0xbfad09c587db9e58),
        b(0xbfc68df43b5d5b8d),
        b(0xbfa6835f48bd262b),
        b(0xbfb65492b0f68076),
        b(0xbfa3b5973ea597ab),
        b(0x3fbc800000003818),
    ], // i=28 64.249
    [
        b(0x3ff748ee4c40f636),
        b(0xbff01b781cc4cd07),
        b(0xbfae18f5cea469d6),
        b(0xbfc6a4e7a4f9311e),
        b(0xbfa763d8920d31cd),
        b(0xbfb690f4db6cd400),
        b(0xbfa48c8796c0bac3),
        b(0x3fbd7fffffffdaab),
    ], // i=29 64.273
    [
        b(0x3ff738d1e087244b),
        b(0xbff01d622cec2209),
        b(0xbfaf293ec5fd42dd),
        b(0xbfc6bcbcba005163),
        b(0xbfa846ba5c215174),
        b(0xbfb6cfe2040ea4a9),
        b(0xbfa567b0b884be47),
        b(0x3fbe800000002cd0),
    ], // i=30 64.306
    [
        b(0x3ff728b38237fc97),
        b(0xbff01f5d4aaf412d),
        b(0xbfb01d55884965c6),
        b(0xbfc6d575efbf8860),
        b(0xbfa92c1e550e9df8),
        b(0xbfb711671b94ba69),
        b(0xbfa6473d3e183917),
        b(0x3fbf7ffffffed1ed),
    ], // i=31 66.891
    [
        b(0x3ff71893203c6f8f),
        b(0xbff0216988994331),
        b(0xbfb0a6a2b7997277),
        b(0xbfc6ef15d573fdc2),
        b(0xbfaa141eaf52c28f),
        b(0xbfb75591abb938bb),
        b(0xbfa72b5160a4507b),
        b(0x3fc03fffffffc5c1),
    ], // i=32 64.333
    [
        b(0x3ff70870a96adc0d),
        b(0xbff02386f9e23cd0),
        b(0xbfb1308c60fda193),
        b(0xbfc7099f14d18a22),
        b(0xbfaafed627bea996),
        b(0xbfb79c6fdbcfdd48),
        b(0xbfa81450b731a9e9),
        b(0x3fc0c00000009394),
    ], // i=33 64.578
    [
        b(0x3ff6f84c0c86028f),
        b(0xbff025b5b2714970),
        b(0xbfb1bb1804d0488e),
        b(0xbfc725147290d179),
        b(0xbfabec600bf2023c),
        b(0xbfb7e61075b239f0),
        b(0xbfa902599f661ce5),
        b(0x3fc140000001afe2),
    ], // i=34 64.402
    [
        b(0x3ff6e825383cd1af),
        b(0xbff027f5c6de8d69),
        b(0xbfb2464b3456dc13),
        b(0xbfc74178cf024fa7),
        b(0xbfacdcd840ab60eb),
        b(0xbfb83282eb1ebe64),
        b(0xbfa9f58b59a74990),
        b(0x3fc1bfffffff93ef),
    ], // i=35 65.679
    [
        b(0x3ff6d7fc1b280c44),
        b(0xbff02a474c7599b0),
        b(0xbfb2d22b9277965e),
        b(0xbfc75ecf26abbb0a),
        b(0xbfadd05b48621b58),
        b(0xbfb881d75af61ced),
        b(0xbfaaee68b1af19f9),
        b(0x3fc2400000007240),
    ], // i=36 64.691
    [
        b(0x3ff6c7d0a3cc04ed),
        b(0xbff02caa59375263),
        b(0xbfb35ebed44f8951),
        b(0xbfc77d1a92e4f5e1),
        b(0xbfaec7064a7101a2),
        b(0xbfb8d41e972e5ac0),
        b(0xbfabecc69d166a21),
        b(0x3fc2c0000000e626),
    ], // i=37 64.402
    [
        b(0x3ff6b7a2c0965d62),
        b(0xbff02f1f03dc7808),
        b(0xbfb3ec0ac1eecac0),
        b(0xbfc79c5e4a82f08b),
        b(0xbfafc0f719b5a977),
        b(0xbfb9296a2aab38d5),
        b(0xbfacf139a963c96e),
        b(0x3fc3400000002730),
    ], // i=38 65.241
    [
        b(0x3ff6a7725fdd5bc9),
        b(0xbff031a563d81032),
        b(0xbfb47a15370afc09),
        b(0xbfc7bc9da28716bf),
        b(0xbfb05f261e2d7b9f),
        b(0xbfb981cc5fa65a18),
        b(0xbfadfbfbba77fdf6),
        b(0x3fc3bfffffff95df),
    ], // i=39 64.887
];
// END GENERATED T_1
