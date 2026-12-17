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
// BEGIN GENERATED T_2 from acospi/acospi.c T (tools/tables)
pub(super) const T_2: [[f64; 8]; 40] = [
    [
        b(0x3ff6973f6fdf680f),
        b(0xbff0343d9159dd8d),
        b(0xbfb508e423b48b34),
        b(0xbfc7dddc0ed5d97a),
        b(0xbfb0df9279aafcc4),
        b(0xbfb9dd58465923c0),
        b(0xbfaf0d2ce03a9d87),
        b(0x3fc440000000f922),
    ], // i=40 64.431
    [
        b(0x3ff68709dec32aa8),
        b(0xbff036e7a550d25c),
        b(0xbfb5987d8d0a96fe),
        b(0xbfc8001d22f38134),
        b(0xbfb161d0a111844c),
        b(0xbfba3c21bbece4cd),
        b(0xbfb012818df20cc4),
        b(0x3fc4bfffffffaf31),
    ], // i=41 64.408
    [
        b(0x3ff676d19a94e1bc),
        b(0xbff039a3b96e0e74),
        b(0xbfb628e78e0bf137),
        b(0xbfc8236492cecffa),
        b(0xbfb1e5f0fb7dd5dd),
        b(0xbfba9e3d71bc4af6),
        b(0xbfb0a1f6dd2593c5),
        b(0x3fc53fffffffcdd9),
    ], // i=42 64.977
    [
        b(0x3ff666969147661c),
        b(0xbff03c71e8275c5f),
        b(0xbfb6ba28584c398e),
        b(0xbfc847b6338c4131),
        b(0xbfb26c0459a58df2),
        b(0xbfbb03c0f5207f82),
        b(0xbfb135226a841bfc),
        b(0x3fc5c00000000d8c),
    ], // i=43 64.394
    [
        b(0x3ff65658b0b297ae),
        b(0xbff03f524cba3263),
        b(0xbfb74c4634c4bf68),
        b(0xbfc86d15fc5f3d40),
        b(0xbfb2f41bfa442c8e),
        b(0xbfbb6cc2b758d196),
        b(0xbfb1cc12f7dd6dbc),
        b(0x3fc6400000001fea),
    ], // i=44 66.033
    [
        b(0x3ff64617e692a300),
        b(0xbff04245032ea9f0),
        b(0xbfb7df4784a2f89b),
        b(0xbfc89388076a72fa),
        b(0xbfb37e498e85441e),
        b(0xbfbbd95a160f6a9d),
        b(0xbfb26704ce77d56b),
        b(0x3fc6c00000003b2a),
    ], // i=45 64.887
    [
        b(0x3ff635d420875812),
        b(0xbff0454a285a8d14),
        b(0xbfb87332c21b99f1),
        b(0xbfc8bb1092a9361d),
        b(0xbfb40a9f3eceb242),
        b(0xbfbc499f6433ff60),
        b(0xbfb30627a5c5d56c),
        b(0x3fc74000000006ba),
    ], // i=46 64.227
    [
        b(0x3ff6258d4c132bac),
        b(0xbff04861d9e48dbd),
        b(0xbfb9080e81462ee2),
        b(0xbfc8e3b400e33532),
        b(0xbfb4992fafb1c3e8),
        b(0xbfbcbdabf336ef02),
        b(0xbfb3a97b45c4c021),
        b(0x3fc7c00000001038),
    ], // i=47 64.794
    [
        b(0x3ff61543569aaa93),
        b(0xbff04b8c364782ce),
        b(0xbfb99de170fa5909),
        b(0xbfc90d76daa903ed),
        b(0xbfb52a0e06c1e2d6),
        b(0xbfbd359a1cdc2e3a),
        b(0xbfb4515a21e5983c),
        b(0x3fc83fffffffa6df),
    ], // i=48 64.796
    [
        b(0x3ff604f62d634e06),
        b(0xbff04ec95cd5deee),
        b(0xbfba34b25bb8a91f),
        b(0xbfc9385dcf5c7ab9),
        b(0xbfb5bd4df01d79e5),
        b(0xbfbdb1854d5fd617),
        b(0xbfb4fdd284dce08a),
        b(0x3fc8bfffffff7cfb),
    ], // i=49 64.788
    [
        b(0x3ff5f4a5bd92e0a3),
        b(0xbff052196dbd285a),
        b(0xbfbacc8828947cc5),
        b(0xbfc9646db6425e44),
        b(0xbfb65303a3a304db),
        b(0xbfbe318a0e3e743e),
        b(0xbfb5af453ba13ccd),
        b(0x3fc93fffffffbe95),
    ], // i=50 65.133
    [
        b(0x3ff5e451f42e9f7c),
        b(0xbff0557c8a099a78),
        b(0xbfbb6569dc26b1ef),
        b(0xbfc991ab8f9fc63e),
        b(0xbfb6eb43eae7c501),
        b(0xbfbeb5c6115dd46a),
        b(0xbfb665b1206461b2),
        b(0x3fc9c000000021d2),
    ], // i=51 65.479
    [
        b(0x3ff5d3fabe1a56de),
        b(0xbff058f2d3a9e659),
        b(0xbfbbff5e99873377),
        b(0xbfc9c01c85e31b78),
        b(0xbfb7862426dfbd50),
        b(0xbfbf3e583cf00be9),
        b(0xbfb721512657c562),
        b(0x3fca3ffffffffc15),
    ], // i=52 64.93
    [
        b(0x3ff5c3a0081755ad),
        b(0xbff05c7c6d731b24),
        b(0xbfbc9a6da34f05be),
        b(0xbfc9efc5eed99102),
        b(0xbfb823ba560faea5),
        b(0xbfbfcb60b7cd79ee),
        b(0xbfb7e27d5c87e887),
        b(0x3fcabfffffff7d41),
    ], // i=53 64.455
    [
        b(0x3ff5b341bec33a5b),
        b(0xbff060197b24b7ca),
        b(0xbfbd369e5ca30f48),
        b(0xbfca20ad4cf19ded),
        b(0xbfb8c41d1b19e430),
        b(0xbfc02e807b367bf3),
        b(0xbfb8a94b92c5f705),
        b(0x3fcb40000001f6b6),
    ], // i=54 66.67
    [
        b(0x3ff5a2dfce98c380),
        b(0xbff063ca216c6a00),
        b(0xbfbdd3f84a331e7e),
        b(0xbfca52d8508456f8),
        b(0xbfb96763c3284854),
        b(0xbfc079ade441fa73),
        b(0xbfb975f97a8dedd6),
        b(0x3fcbc0000000447c),
    ], // i=55 64.437
    [
        b(0x3ff5927a23ebd7cd),
        b(0xbff0678e85eafecd),
        b(0xbfbe7283136e849e),
        b(0xbfca864cd93ab3dc),
        b(0xbfba0da64cf7b789),
        b(0xbfc0c74ab3abeb5d),
        b(0xbfba48e869e2cc49),
        b(0x3fcc400000007bbc),
    ], // i=56 65.395
    [
        b(0x3ff58210aaebb6d3),
        b(0xbff06b66cf38158d),
        b(0xbfbf12468385dc26),
        b(0xbfcabb10f76e3e79),
        b(0xbfbab6fd7015f33a),
        b(0xbfc11769c265227d),
        b(0xbfbb2239b0d502c5),
        b(0x3fccbffffffd5295),
    ], // i=57 64.89
    [
        b(0x3ff571a34f9eb46a),
        b(0xbff06f5324e76f25),
        b(0xbfbfb34a8ab3949b),
        b(0xbfcaf12aedac7ac9),
        b(0xbfbb6382a459425b),
        b(0xbfc16a1ead8db744),
        b(0xbfbc023bcb6ff9fb),
        b(0x3fcd3fffffffd461),
    ], // i=58 65.186
    [
        b(0x3ff56131fde742b5),
        b(0xbff07353af8c2f65),
        b(0xbfc02acb9f993d2d),
        b(0xbfcb28a1322b5d6d),
        b(0xbfbc1350299056c3),
        b(0xbfc1bf7ddea6a254),
        b(0xbfbce923cdd7680a),
        b(0x3fcdbffffff06263),
    ], // i=59 64.132
    [
        b(0x3ff550bca175781d),
        b(0xbff0776898c0fbff),
        b(0xbfc07c9a6f7ece28),
        b(0xbfcb617a708ef530),
        b(0xbfbcc681101b077f),
        b(0xbfc2179c94852244),
        b(0xbfbdd759c6cb4961),
        b(0x3fce3fffffff8859),
    ], // i=60 65.073
    [
        b(0x3ff5404325db6048),
        b(0xbff07b920b27c2f3),
        b(0xbfc0cf15e820f1fa),
        b(0xbfcb9bbd8b49cc87),
        b(0xbfbd7d3140bbb350),
        b(0xbfc27290ec06b53b),
        b(0xbfbeccf208ae3d17),
        b(0x3fcebfffffffdd3b),
    ], // i=61 65.106
    [
        b(0x3ff52fc576782753),
        b(0xbff07fd03273bf8a),
        b(0xbfc1224251b8743b),
        b(0xbfcbd7719d9aaaec),
        b(0xbfbe377d85f7b4d0),
        b(0xbfc2d071ea0bc280),
        b(0xbfbfca7b6a10ee90),
        b(0x3fcf3fffffffef73),
    ], // i=62 64.193
    [
        b(0x3ff51f437e808d47),
        b(0xbff084233b6c7882),
        b(0xbfc176240a1e16c7),
        b(0xbfcc149dfd388dce),
        b(0xbfbef583954ae3fe),
        b(0xbfc33157855db36c),
        b(0xbfc06810859b673e),
        b(0x3fcfc00000002dde),
    ], // i=63 64.885
    [
        b(0x3ff50ebd28fc514d),
        b(0xbff0888b53f39c35),
        b(0xbfc1cabf85842846),
        b(0xbfcc534a3c36f248),
        b(0xbfbfb76218aae08c),
        b(0xbfc3955ab14fce1b),
        b(0xbfc0ef1633e7f9a8),
        b(0x3fd01fffffff4107),
    ], // i=64 65.314
    [
        b(0x3ff4fe3260c3d6b5),
        b(0xbff08d08ab0b0357),
        b(0xbfc220194f34e30b),
        b(0xbfcc937e2afda2df),
        b(0xbfc03e9c5c51c4aa),
        b(0xbfc3fc9568e0b9ed),
        b(0xbfc17a8afa5d2111),
        b(0x3fd05ffffffff725),
    ], // i=65 64.333
    [
        b(0x3ff4eda3108130a3),
        b(0xbff0919b70d9f765),
        b(0xbfc276360a45315c),
        b(0xbfccd541da480a52),
        b(0xbfc0a3941367a796),
        b(0xbfc46722ba5f211e),
        b(0xbfc20ab45e9f1575),
        b(0x3fd09fffffffd495),
    ], // i=66 64.315
    [
        b(0x3ff4dd0f22acc672),
        b(0xbff09643d6b3d714),
        b(0xbfc2cd1a72642cb2),
        b(0xbfcd189d9d4ada36),
        b(0xbfc10aa9149f0c3f),
        b(0xbfc4d51ed3deee2c),
        b(0xbfc29f804434d1db),
        b(0x3fd0e0000000112c),
    ], // i=67 64.77
    [
        b(0x3ff4cc76818d8ee5),
        b(0xbff09b020f1df239),
        b(0xbfc324cb5c9e7706),
        b(0xbfcd5d9a0be2320c),
        b(0xbfc173ecd2963eb1),
        b(0xbfc546a70ffa9dbe),
        b(0xbfc339653d6fa362),
        b(0x3fd120000000088e),
    ], // i=68 64.803
    [
        b(0x3ff4bbd917370a87),
        b(0xbff09fd64dd635e9),
        b(0xbfc37d4db833e1c0),
        b(0xbfcda44004e00df3),
        b(0xbfc1df7155e72fa4),
        b(0xbfc5bbda0396b585),
        b(0xbfc3d8759c330f31),
        b(0x3fd1600000005ee6),
    ], // i=69 64.301
    [
        b(0x3ff4ab36cd88d8eb),
        b(0xbff0a4c0c7d99782),
        b(0xbfc3d6a68f6b8571),
        b(0xbfcdec98b06c8e66),
        b(0xbfc24d49432dc563),
        b(0xbfc634d78c1dca4c),
        b(0xbfc47cf249275da4),
        b(0x3fd19fffffffdb0f),
    ], // i=70 67.408
    [
        b(0x3ff49a8f8e2c6ba4),
        b(0xbff0a9c1b36b409c),
        b(0xbfc430db08790d53),
        b(0xbfce36ad8287cc54),
        b(0xbfc2bd87e1afd6b1),
        b(0xbfc6b1c0dea2d531),
        b(0xbfc527207e23aa89),
        b(0x3fd1dfffffff68b3),
    ], // i=71 66.785
    [
        b(0x3ff489e342943062),
        b(0xbff0aed9481b8618),
        b(0xbfc48bf06661bb6b),
        b(0xbfce82883da048a9),
        b(0xbfc330412245786f),
        b(0xbfc732b897c6a352),
        b(0xbfc5d72844e36d23),
        b(0x3fd220000000594e),
    ], // i=72 64.49
    [
        b(0x3ff47931d3fb83ab),
        b(0xbff0b407beced595),
        b(0xbfc4e7ec09e4c212),
        b(0xbfced032f5415dc1),
        b(0xbfc3a589a66554c8),
        b(0xbfc7b7e2cc500cc4),
        b(0xbfc68d5487421308),
        b(0x3fd25fffffff8c03),
    ], // i=73 65.058
    [
        b(0x3ff4687b2b62a177),
        b(0xbff0b94d51c619dd),
        b(0xbfc544d37281bf2f),
        b(0xbfcf1fb810f16e64),
        b(0xbfc41d76c7d01e02),
        b(0xbfc841651af5c1bf),
        b(0xbfc749e1e554d3df),
        b(0x3fd29fffffffd8e9),
    ], // i=74 64.219
    [
        b(0x3ff457bf318fe923),
        b(0xbff0beaa3ca5b872),
        b(0xbfc5a2ac3f6a7b05),
        b(0xbfcf71224f163cf1),
        b(0xbfc4981ea04fd460),
        b(0xbfc8cf66bebca0de),
        b(0xbfc80d2053353325),
        b(0x3fd2dffffffff087),
    ], // i=75 66.309
    [
        b(0x3ff446fdcf0ce1e2),
        b(0xbff0c41ebc7e1e01),
        b(0xbfc6017c3094d859),
        b(0xbfcfc47cc80cfe8e),
        b(0xbfc51598120e84fe),
        b(0xbfc96210a2aa4326),
        b(0xbfc8d7523d6b86b1),
        b(0x3fd3200000006796),
    ], // i=76 65.603
    [
        b(0x3ff43636ec2c3571),
        b(0xbff0c9ab0fd19b47),
        b(0xbfc6614927a30afc),
        b(0xbfd00ce9789b7a8b),
        b(0xbfc595facff1a806),
        b(0xbfc9f98d76081dcc),
        b(0xbfc9a8d055319d59),
        b(0x3fd35fffffe76d7b),
    ], // i=77 64.358
    [
        b(0x3ff4256a70e6ccc2),
        b(0xbff0cf4f76a81efd),
        b(0xbfc6c21929bfa918),
        b(0xbfd03898507d8162),
        b(0xbfc6195f67b606d5),
        b(0xbfca9609c3586c74),
        b(0xbfca81e94a373c9e),
        b(0x3fd3a0000000337c),
    ], // i=78 65.294
    [
        b(0x3ff41498451c1bce),
        b(0xbff0d50c3282299f),
        b(0xbfc723f25f4ae6d5),
        b(0xbfd0655108771d78),
        b(0xbfc69fdf496eb48d),
        b(0xbfcb37b404f12143),
        b(0xbfcb62e271d35ca2),
        b(0x3fd3e0000000115e),
    ], // i=79 64.264
];
// END GENERATED T_2
