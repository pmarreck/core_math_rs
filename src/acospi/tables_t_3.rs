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
// BEGIN GENERATED T_3 from acospi/acospi.c T (tools/tables)
pub(super) const T_3: [[f64; 8]; 40] = [
    [
        b(0x3ff403c0504d76d7),
        b(0xbff0dae186785edc),
        b(0xbfc786db168d3e7b),
        b(0xbfd09319f167b9fc),
        b(0xbfc72994d36fdbc2),
        b(0xbfcbdebcbf69794a),
        b(0xbfcc4c1d806d56d0),
        b(0x3fd420000006679c),
    ], // i=80 64.14
    [
        b(0x3ff3f2e279c592fe),
        b(0xbff0e0cfb7372c78),
        b(0xbfc7ead9c406de41),
        b(0xbfd0c1f991bdc1d7),
        b(0xbfc7b69b5b857503),
        b(0xbfcc8b5699cc0d98),
        b(0xbfcd3dfd4835731a),
        b(0x3fd4600000002574),
    ], // i=81 64.142
    [
        b(0x3ff3e1fea87ffd4a),
        b(0xbff0e6d70b107882),
        b(0xbfc84ff5043dd9a4),
        b(0xbfd0f1f6a7af058a),
        b(0xbfc8470f3aa40cf1),
        b(0xbfcd3db6794922d7),
        b(0xbfce38d72b37534c),
        b(0x3fd49ffffffeec05),
    ], // i=82 64.938
    [
        b(0x3ff3d114c3369c94),
        b(0xbff0ecf7ca00785c),
        b(0xbfc8b6339cb91509),
        b(0xbfd123182b2043ff),
        b(0xbfc8db0dd7d1a891),
        b(0xbfcdf6139d137e46),
        b(0xbfcf3d28fb118fe2),
        b(0x3fd4dfffffff79cb),
    ], // i=83 64.509
    [
        b(0x3ff3c024b05a180c),
        b(0xbff0f3323dba2f40),
        b(0xbfc91d9c7d83c7be),
        b(0xbfd155654fddb76e),
        b(0xbfc972b5b4893674),
        b(0xbfceb4a7bc91f9a9),
        b(0xbfd0259d808701ca),
        b(0x3fd5200000001d3c),
    ], // i=84 65.555
    [
        b(0x3ff3af2e56101fd3),
        b(0xbff0f986b1b23d44),
        b(0xbfc98636c29b9ad9),
        b(0xbfd188e587dc68e6),
        b(0xbfca0e26792aa224),
        b(0xbfcf79af2738ceec),
        b(0xbfd0b1d5777050d6),
        b(0x3fd560000000a08c),
    ], // i=85 65.086
    [
        b(0x3ff39e319a321df4),
        b(0xbff0fff57329df85),
        b(0xbfc9f009b569cab6),
        b(0xbfd1bda085940b12),
        b(0xbfcaad810287bb5e),
        b(0xbfd022b472f7b545),
        b(0xbfd1435ef96e434e),
        b(0x3fd5a00000008332),
    ], // i=86 65.123
    [
        b(0x3ff38d2e624afd24),
        b(0xbff1067ed13aa36a),
        b(0xbfca5b1cce501203),
        b(0xbfd1f39e3e76b01b),
        b(0xbfcb50e76f8cddb4),
        b(0xbfd08c0b6f47dc69),
        b(0xbfd1da96aed12d03),
        b(0x3fd5e00000007d28),
    ], // i=87 65.343
    [
        b(0x3ff37c249396449f),
        b(0xbff10d231ce1f749),
        b(0xbfcac777b63c0966),
        b(0xbfd22ae6ed80c896),
        b(0xbfcbf87d30411346),
        b(0xbfd0f8fefcb1bd4f),
        b(0xbfd277a126d5f9d7),
        b(0x3fd61ffffffed243),
    ], // i=88 65.571
    [
        b(0x3ff36b1412fbd2e5),
        b(0xbff113e2a90e6eb0),
        b(0xbfcb3522485f7625),
        b(0xbfd2638315f1fd13),
        b(0xbfcca46714f80104),
        b(0xbfd169b3245dce6f),
        b(0xbfd31ad29d34356e),
        b(0x3fd6600000002ac4),
    ], // i=89 65.438
    [
        b(0x3ff359fcc5120892),
        b(0xbff11abdcaaae8af),
        b(0xbfcba42493cfb90d),
        b(0xbfd29d7b86107a8a),
        b(0xbfcd54cb5e958670),
        b(0xbfd1de4d9975a5e5),
        b(0xbfd3c470512e036a),
        b(0x3fd6a00000001124),
    ], // i=90 65.237
    [
        b(0x3ff348de8e17d2d3),
        b(0xbff121b4d8ad51a5),
        b(0xbfcc1486dd6a1c34),
        b(0xbfd2d8d95a27fce4),
        b(0xbfce09d1cfb45733),
        b(0xbfd256f5cf59ba6f),
        b(0xbfd474c7a7431a45),
        b(0x3fd6dfffffffc06d),
    ], // i=91 67.224
    [
        b(0x3ff337b951f42c49),
        b(0xbff128c82c23b213),
        b(0xbfcc8651a1a7104b),
        b(0xbfd315a5ff99e66f),
        b(0xbfcec3a3be8cb2db),
        b(0xbfd2d3d51121fb54),
        b(0xbfd52c2ecf9123be),
        b(0x3fd7200000003ce6),
    ], // i=92 64.554
    [
        b(0x3ff3268cf4349b4e),
        b(0xbff12ff82042105c),
        b(0xbfccf98d96862018),
        b(0xbfd353eb3814fca8),
        b(0xbfcf826c27e70369),
        b(0xbfd355169a81a5df),
        b(0xbfd5eaef9fcfef9d),
        b(0x3fd7600000000a3e),
    ], // i=93 66.13
    [
        b(0x3ff3155958099f49),
        b(0xbff137451271a74f),
        b(0xbfcd6e43ad9b226f),
        b(0xbfd393b31cfb2e4e),
        b(0xbfd0232be17d2803),
        b(0xbfd3dae7b23a4bf5),
        b(0xbfd6b16765251bc7),
        b(0x3fd7a00000006068),
    ], // i=94 65.48
    [
        b(0x3ff3041e6045d564),
        b(0xbff13eaf625f791d),
        b(0xbfcde47d161da6fe),
        b(0xbfd3d50822e6454e),
        b(0xbfd087ca8b2e1f5f),
        b(0xbfd46577c5f73208),
        b(0xbfd77ffe9c0692e4),
        b(0x3fd7e00000000746),
    ], // i=95 64.757
    [
        b(0x3ff2f2dbef5a889d),
        b(0xbff14637720c7a0c),
        b(0xbfce5c433f1f11a3),
        b(0xbfd417f51d60d62d),
        b(0xbfd0ef2a471e11a1),
        b(0xbfd4f4f8880efc73),
        b(0xbfd8570e39bf2ea9),
        b(0x3fd81fffffff9609),
    ], // i=96 65.939
    [
        b(0x3ff2e191e755a64e),
        b(0xbff14ddda5ddae36),
        b(0xbfced59fd9cdbd11),
        b(0xbfd45c8542c7501b),
        b(0xbfd1596449c8b189),
        b(0xbfd5899e0ef6fc50),
        b(0xbfd936fe2cf5d3d9),
        b(0x3fd860000000461e),
    ], // i=97 65.092
    [
        b(0x3ff2d04029e06510),
        b(0xbff155a264ac80a8),
        b(0xbfcf509cdbca63d1),
        b(0xbfd4a2c430559a47),
        b(0xbfd1c692d251d462),
        b(0xbfd6239ef690335d),
        b(0xbfda203c2875c72c),
        b(0x3fd89ffffffff98f),
    ], // i=98 64.625
    [
        b(0x3ff2bee6983af089),
        b(0xbff15d8617d9002d),
        b(0xbfcfcd4481ab0fd1),
        b(0xbfd4eabdee72c22b),
        b(0xbfd236d1377c6341),
        b(0xbfd6c33483a54b31),
        b(0xbfdb134e21ccf818),
        b(0x3fd8e00000000968),
    ], // i=99 65.449
    [
        b(0x3ff2ad85133b2200),
        b(0xbff165892b5b5bc3),
        b(0xbfd025d0a8c12fff),
        b(0xbfd5347ef5258369),
        b(0xbfd2aa3bf562ee5f),
        b(0xbfd7689ac98de76f),
        b(0xbfdc1099d7f5c6e9),
        b(0x3fd920000000880a),
    ], // i=100 64.53
    [
        b(0x3ff29c1b7b49be5c),
        b(0xbff16dac0dd6a3c1),
        b(0xbfd065df0ec608d6),
        b(0xbfd5801430c669ce),
        b(0xbfd320f0bbc7c675),
        b(0xbfd81410d219a2ba),
        b(0xbfdd18aa81433bfe),
        b(0x3fd960000000bb24),
    ], // i=101 65.149
    [
        b(0x3ff28aa9b05f6c7a),
        b(0xbff175ef30ac53c1),
        b(0xbfd0a6d3037bfef1),
        b(0xbfd5cd8b06ee35a2),
        b(0xbfd39b0e7d663625),
        b(0xbfd8c5d8c812c1ef),
        b(0xbfde2bfb8598882a),
        b(0x3fd9a00000005550),
    ], // i=102 65.592
    [
        b(0x3ff2792f920207e8),
        b(0xbff17e5308105f7e),
        b(0xbfd0e8b240681cd5),
        b(0xbfd61cf15ba106ac),
        b(0xbfd418b57febf13d),
        b(0xbfd97e38245ee89b),
        b(0xbfdf4b3a47454181),
        b(0x3fd9dfffffff1201),
    ], // i=103 64.584
    [
        b(0x3ff267acff40ffab),
        b(0xbff186d80b1e69cc),
        b(0xbfd12b82a982d31e),
        b(0xbfd66e5596bfb06a),
        b(0xbfd49a076d2711fe),
        b(0xbfda3d77de13bbcf),
        b(0xbfe03b6df60552f7),
        b(0x3fda1fffffff82a1),
    ], // i=104 64.788
    [
        b(0x3ff25621d6b45916),
        b(0xbff18f7eb3ee6efe),
        b(0xbfd16f4a4ec493a2),
        b(0xbfd6c1c6a9b253ce),
        b(0xbfd51f2764b28ca0),
        b(0xbfdb03e49d723d2b),
        b(0xbfe0d7d73ef3cb30),
        b(0x3fda5fffffffe61b),
    ], // i=105 64.232
    [
        b(0x3ff2448df677b8b6),
        b(0xbff198477fac1edc),
        b(0xbfd1b40f6dd2b4f5),
        b(0xbfd71754156eb4da),
        b(0xbfd5a83a0f42536f),
        b(0xbfdbd1cef264c4eb),
        b(0xbfe17b1b61e45dd5),
        b(0x3fdaa00000013c0e),
    ], // i=106 64.982
    [
        b(0x3ff232f13c29537b),
        b(0xbff1a132eead180d),
        b(0xbfd1f9d873af63c3),
        b(0xbfd76f0df0b9d3d7),
        b(0xbfd63565b27288b3),
        b(0xbfdca78b8e485663),
        b(0xbfe2259b6c3db2c2),
        b(0x3fdadfffffffc103),
    ], // i=107 65.42
    [
        b(0x3ff2214b84e34163),
        b(0xbff1aa41848ac9dc),
        b(0xbfd240abfe92a40f),
        b(0xbfd7c904eed73c69),
        b(0xbfd6c6d24639e7b4),
        b(0xbfdd857381ccedee),
        b(0xbfe2d7bae4d28ae6),
        b(0x3fdb1fffffff8735),
    ], // i=108 65.706
    [
        b(0x3ff20f9cad3b7ef8),
        b(0xbff1b373c839d872),
        b(0xbfd28890dfbd04ab),
        b(0xbfd8254a666e78c8),
        b(0xbfd75ca98b55c2e1),
        b(0xbfde6be47e7e06af),
        b(0xbfe391d6b0b11108),
        b(0x3fdb60000000660a),
    ], // i=109 64.689
    [
        b(0x3ff1fde4914008df),
        b(0xbff1bcca4424573e),
        b(0xbfd2d18e1d6e73b1),
        b(0xbfd883f058df4344),
        b(0xbfd7f717230a8529),
        b(0xbfdf5b411ceb8b76),
        b(0xbfe4545e915705d0),
        b(0x3fdb9fffffffc357),
    ], // i=110 64.626
    [
        b(0x3ff1ec230c715720),
        b(0xbff1c6458645d9e9),
        b(0xbfd31baaf4fa24df),
        b(0xbfd8e5097a00885e),
        b(0xbfd89648a8715580),
        b(0xbfe029f893b9a313),
        b(0xbfe51fd4e6462ea2),
        b(0x3fdbdfffffffd2db),
    ], // i=111 64.534
    [
        b(0x3ff1da57f9c0822b),
        b(0xbff1cfe6204698ff),
        b(0xbfd366eedce2cc0a),
        b(0xbfd948a938338544),
        b(0xbfd93a6dcb504420),
        b(0xbfe0ab30f505570a),
        b(0xbfe5f49c0f657e1e),
        b(0x3fdc200000013240),
    ], // i=112 64.231
    [
        b(0x3ff1c883338c5f3d),
        b(0xbff1d9aca7981d9f),
        b(0xbfd3b36187133440),
        b(0xbfd9aee3c4e90854),
        b(0xbfd9e3b86c3483a7),
        b(0xbfe13183439d0bc3),
        b(0xbfe6d33b550806cc),
        b(0x3fdc5fffffffe7c1),
    ], // i=113 65.107
    [
        b(0x3ff1b6a4939a326c),
        b(0xbff1e399b5956faa),
        b(0xbfd4010ae343a4b5),
        b(0xbfda17ce1db4502b),
        b(0xbfda925cbac2667c),
        b(0xbfe1bd2c29ab81bc),
        b(0xbfe7bc3ae1a70122),
        b(0x3fdc9fffffffcca1),
    ], // i=114 64.366
    [
        b(0x3ff1a4bbf3156ea1),
        b(0xbff1edade7a08c53),
        b(0xbfd44ff3215c6209),
        b(0xbfda837e15b113ec),
        b(0xbfdb46915572ada6),
        b(0xbfe24e6b9abcbcbd),
        b(0xbfe8b02e447251c1),
        b(0x3fdcdfffffff315d),
    ], // i=115 64.557
    [
        b(0x3ff192c92a8929fe),
        b(0xbff1f7e9df447dbe),
        b(0xbfd4a022b40fce76),
        b(0xbfdaf20a5f9057c8),
        b(0xbfdc008f6b93552b),
        b(0xbfe2e58507c00449),
        b(0xbfe9afa7e2db939b),
        b(0x3fdd1fffffffa845),
    ], // i=116 64.297
    [
        b(0x3ff180cc11ddad6e),
        b(0xbff2024e42566747),
        b(0xbfd4f1a25380e848),
        b(0xbfdb638a9817f9fc),
        b(0xbfdcc092e11ac31a),
        b(0xbfe382bf968ce08e),
        b(0xbfeabb50f3b4eb50),
        b(0x3fdd5fffffffa417),
    ], // i=117 64.662
    [
        b(0x3ff16ec48052a33b),
        b(0xbff20cdbbb19c57f),
        b(0xbfd5447b001897e7),
        b(0xbfdbd817514a2968),
        b(0xbfdd86da74fe18ec),
        b(0xbfe426665d5ca597),
        b(0xbfebd3d569f9c01e),
        b(0x3fdd9fffffffac51),
    ], // i=118 65.365
    [
        b(0x3ff15cb24c7b45de),
        b(0xbff21792f864e7c8),
        b(0xbfd598b60573c5be),
        b(0xbfdc4fca1e1d7566),
        b(0xbfde53a7e9c2eb2c),
        b(0xbfe4d0c8a26d84bd),
        b(0xbfecf9eb2e49e323),
        b(0x3fdddfffffffeb9f),
    ], // i=119 65.316
];
// END GENERATED T_3
