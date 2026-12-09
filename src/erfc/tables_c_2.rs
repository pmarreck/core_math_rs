//  Correctly-rounded complementary error function for the binary64 format
//
// Copyright (c) 2022-2026 Alexei Sibidanov, Paul Zimmermann, Tom Hubrecht and
// Claude-Pierre Jeannerod.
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
// ExNative translated these tables into Rust from src/binary64/erfc/erfc.c of CORE-MATH at the pinned revision 4531625f19bbc37c122cb3a6d3084c00db98a70a.
// Source map: `C_2` is rows 25 to 48 of the table `C` (lines 123-146 of erfc.c).

//! The table `C` of the fast path of `cr_erf_fast` in `cr_erfc`: for 1 <= i < 95, `C[i-1]` is a degree-10 polynomial approximation of erf(i/16+1/32+x) for -1/32 <= x <= 1/32.
//! Part 2: rows 25 to 48.

use crate::b;

// BEGIN GENERATED C_2 from erfc/erfc.c C (tools/tables)
pub(super) const C_2: [[f64; 13]; 24] = [
    [
        b(0x3fef39bc242e43e6),
        b(0xbc8dbae0fd9b967d),
        b(0x3fb6c7e64e7281cb),
        b(0x3c5aa87392dc4c20),
        b(0xbfc2274b86833f6e),
        b(0x3fbefb890e5b6633),
        b(0xbfa92c7dbb880b5c),
        b(0xbf74547708842f2b),
        b(0x3f902047ab6c08c4),
        b(0xbf7888355239e9ec),
        b(0xbf50313bb85e86e1),
        b(0x3f58ced9ddf3d834),
        b(0xbf32d520499bd799),
    ], // i=25 73.472
    [
        b(0x3fef62fe80272419),
        b(0xbc8b7c2d17fc31d3),
        b(0x3fb297db960e4f63),
        b(0xbc522bea9385fad9),
        b(0xbfbecb83b087b37b),
        b(0x3fbbce18363bbbb9),
        b(0xbfa985aaf97891cb),
        b(0x3f3cd95f2aa8601a),
        b(0x3f8ab9d43270d20f),
        b(0xbf79b93410d46789),
        b(0xbf29b530b472cadf),
        b(0x3f552f54de527458),
        b(0xbf36844d43c7d693),
    ], // i=26 72.129
    [
        b(0x3fef848acb544e95),
        b(0xbc8b27aa2c376c3c),
        b(0x3fae1d4cf1e2450a),
        b(0xbc4783e14555c1e9),
        b(0xbfb9e12e1fde7354),
        b(0x3fb8a27806de834f),
        b(0xbfa91674e13a339a),
        b(0x3f73bc75e8f9d448),
        b(0x3f851b4d09ac47b8),
        b(0xbf796dc7b5f9bd66),
        b(0x3f3e16520532bde9),
        b(0x3f50e742b323f434),
        b(0xbf3ac319bfed91d4),
    ], // i=27 72.979
    [
        b(0x3fef9f9ba8d3c733),
        b(0x3c8cd5790ff03ab3),
        b(0x3fa83298d717210e),
        b(0x3c4740e2b04276bf),
        b(0xbfb58d101f909971),
        b(0x3fb58f1456f7db5e),
        b(0xbfa808d17b33b814),
        b(0x3f80c1bdce673b10),
        b(0x3f7f5ff1c06e9df2),
        b(0xbf77f26b8865f398),
        b(0x3f4f87060e6f6460),
        b(0x3f48c6056bea9223),
        b(0xbf3e3499a90b84f5),
    ], // i=28 73.403
    [
        b(0x3fefb54641aebbc9),
        b(0xbc879975513f67e7),
        b(0x3fa34ac36ad8dafe),
        b(0x3c0902fb5363d360),
        b(0xbfb1c8ec267fe9e2),
        b(0x3fb2a52c5d83c050),
        b(0xbfa68541b2c0582c),
        b(0x3f85afe422155ad5),
        b(0x3f756303c111cd8a),
        b(0xbf7597ead749c06a),
        b(0x3f557b0870a7b4cf),
        b(0x3f3ffc0efb0ac024),
        b(0xbf39e3ea349ab39e),
    ], // i=29 73.624
    [
        b(0x3fefc67bcf2d7b8f),
        b(0xbc80d2748f976e8c),
        b(0x3f9e85c449e377f3),
        b(0xbc3cb7ccd2616394),
        b(0xbfad177f166cce53),
        b(0x3fafe23b75845cdf),
        b(0xbfa4b120f9dde895),
        b(0x3f88d9906d138bd5),
        b(0x3f69201b7e469e83),
        b(0xbf72aceacb2954f0),
        b(0x3f58d4e8140dc518),
        b(0x3f300a33f7e93047),
        b(0xbf372b7adfeee575),
    ], // i=30 74.601
    [
        b(0x3fefd40bd6d7a785),
        b(0x3c860d45e630998f),
        b(0x3f97f5188610ddc8),
        b(0xbc360e8565137ecb),
        b(0xbfa7954423f89a51),
        b(0x3faaf5baae337ae6),
        b(0xbfa2ad77b77d17dc),
        b(0x3f8a7b8c4a8d53fe),
        b(0x3f54593adc5d737a),
        b(0xbf6ef1cf14455c9c),
        b(0x3f5a1a04ce289b4b),
        b(0x3f03d14f37840954),
        b(0xbf350b861df174ee),
    ], // i=31 73.251
    [
        b(0x3fefdea6e062d0c9),
        b(0xbc764c70f379f670),
        b(0x3f92a875b5ffab56),
        b(0x3c0531231987c3b8),
        b(0xbfa2f3178cd7aa03),
        b(0x3fa68d1c45b96efe),
        b(0xbfa09648dd332653),
        b(0x3f8ad8b148089c02),
        b(0xbf2f00fa01e6ca19),
        b(0xbf68718785b34600),
        b(0x3f59a7b0da775387),
        b(0xbf2090258ede6532),
        b(0xbf2b3980b454d442),
    ], // i=32 73.521
    [
        b(0x3fefe6e1742f7cf6),
        b(0xbc8cebced8a49e04),
        b(0x3f8cd5ec93c12432),
        b(0xbc2bb85326a5eff3),
        b(0xbf9e2ff3aaae31e4),
        b(0x3fa2aa4e58242520),
        b(0xbf9d049824fc44db),
        b(0x3f8a34eda0fc336e),
        b(0xbf5682d8d1801582),
        b(0xbf6239bf51e17ea8),
        b(0x3f57e761274bf059),
        b(0xbf301e715d70d49f),
        b(0xbf24d89f3d9c30d5),
    ], // i=33 76.244
    [
        b(0x3fefed37386190fb),
        b(0x3c872b1549ea44ee),
        b(0x3f861beae53b72b7),
        b(0x3bf401790f84b248),
        b(0xbf97d6193f2417ad),
        b(0x3f9e947279e4a43b),
        b(0xbf99060301092cdc),
        b(0x3f88d14d4bdaa7f4),
        b(0xbf61f795ac880380),
        b(0xbf59222edb6bd145),
        b(0x3f553f95c7b01615),
        b(0xbf3529b07d094e1d),
        b(0xbf15b533d0382e20),
    ], // i=34 74.706
    [
        b(0x3feff20e0a7ba8c2),
        b(0xbc603f86c5a13f78),
        b(0x3f80d1d69569b82d),
        b(0xbc1a5e866bd1366e),
        b(0xbf92a8ca0dc14852),
        b(0x3f98cc071b719c43),
        b(0xbf954a148886e917),
        b(0x3f86e91361df3c9e),
        b(0xbf665c02e0d08291),
        b(0xbf4e94b0adc3b1ca),
        b(0x3f5210781b57b089),
        b(0xbf37b88f8c82fbff),
        b(0xbf068df27e9a1688),
    ], // i=35 74.851
    [
        b(0x3feff5b8fb26f5f6),
        b(0xbc87e917ec20b615),
        b(0x3f79646f35a76624),
        b(0xbc1f771f32fd191b),
        b(0xbf8cf68ed932f081),
        b(0x3f93e8735b5b73b1),
        b(0xbf91e1611aabcbea),
        b(0x3f84afd8cd100d70),
        b(0xbf68c72005b1cfcf),
        b(0xbf3c6a7216b336aa),
        b(0x3f4d577412afc2e2),
        b(0xbf3836a0c0e10a99),
        b(0x3eca8f39f410252a),
    ], // i=36 75.151
    [
        b(0x3feff87b1913e853),
        b(0xbc73ca98afc58454),
        b(0x3f730499b503957f),
        b(0xbbfd1eabb1c04f50),
        b(0xbf86496420203331),
        b(0x3f8fa73d7eb1b70d),
        b(0xbf8daa3005c2d3fe),
        b(0x3f8250942c31c3ad),
        b(0xbf6997578dc240a8),
        b(0xbf03904177639e63),
        b(0x3f46a6ed488a1f54),
        b(0xbf371cf0c5789c7d),
        b(0x3f043cb84231ab1c),
    ], // i=37 75.856
    [
        b(0x3feffa89fe5b3625),
        b(0x3c8934b2bcb7f9a3),
        b(0x3f6c4412bf4b8f0b),
        b(0xbbcbbcc9dca4ec60),
        b(0xbf8100f34713740d),
        b(0x3f88ebda0768e8e6),
        b(0xbf8850c68e8e5c3c),
        b(0x3f7fdac8346071b3),
        b(0xbf6929de70d00321),
        b(0x3f310c7101bc52d8),
        b(0x3f4070f7e89ec1e2),
        b(0xbf34e4b3dcf4f08d),
        b(0x3f0f0d43b9869b19),
    ], // i=38 75.476
    [
        b(0x3feffc10194fcb64),
        b(0x3c8ea14750ac9b59),
        b(0x3f64d78bba8ca5fd),
        b(0x3be4d9a93566b5b4),
        b(0xbf79ba107a459ce4),
        b(0x3f836f273fbd909b),
        b(0xbf83b38708f7bef7),
        b(0x3f7b3fdff1de2112),
        b(0xbf67d55d55d262d8),
        b(0x3f3eae5e05e74fcc),
        b(0x3f35ebc1e53214a9),
        b(0xbf31fd7c1cd5d63e),
        b(0x3f149559a04c8568),
    ], // i=39 76.483
    [
        b(0x3feffd2eae369a07),
        b(0xbc683b09df7f7db4),
        b(0x3f5e7f232d9e2630),
        b(0x3bfa26ac725599e5),
        b(0xbf734c7442de142b),
        b(0x3f7e066bed09942f),
        b(0xbf7f914f2c60b9bb),
        b(0x3f76f4662f6be13b),
        b(0xbf65e664591d6604),
        b(0x3f43a1598d880f36),
        b(0x3f2965b2e78a4544),
        b(0xbf2d8db42b193729),
        b(0x3f1449172919598e),
    ], // i=40 76.603
    [
        b(0x3feffdff92db56e5),
        b(0xbc78aeef4ee0690a),
        b(0x3f56235fbd7a4345),
        b(0xbbe11380fe434056),
        b(0xbf6cb5e029ba8f3d),
        b(0x3f76fa4c7ef470e9),
        b(0xbf7903a08305eeb0),
        b(0x3f730f12c83fdb23),
        b(0xbf639d769a774af1),
        b(0x3f45d79439ceaefd),
        b(0x3f15326883e7dfeb),
        b(0xbf27199782285958),
        b(0x3f147181c8911603),
    ], // i=41 77.827
    [
        b(0x3feffe96a78a04a9),
        b(0xbc82816fe4528f9b),
        b(0x3f4fe41cd9bb4eee),
        b(0x3bde3be508cae7ec),
        b(0xbf652d7b2896626a),
        b(0x3f716c192d8803dc),
        b(0xbf739bfce9b4ecc2),
        b(0x3f6f376a554e5dec),
        b(0xbf612e67cb7aa486),
        b(0x3f466d6e460b1614),
        b(0xbed54f70e4bde32b),
        b(0xbf210e125571fe1e),
        b(0x3f12842d46eb9f29),
    ], // i=42 78.426
    [
        b(0x3fefff0312b010b5),
        b(0x3c8155dec9cdc96b),
        b(0x3f46caa0d3582fe9),
        b(0xbbc97d95851163fc),
        b(0xbf5efb729f4be121),
        b(0x3f6a2da7cec01564),
        b(0xbf6e6c27ad2b1ce0),
        b(0x3f693b1f34b17723),
        b(0xbf5d8179cd2ad34f),
        b(0x3f45cf51e0add9bb),
        b(0xbf116d8f4b5119c7),
        b(0xbf1768557564f5f5),
        b(0x3f0f4fc9dde73f24),
    ], // i=43 78.437
    [
        b(0x3fefff50456dab8c),
        b(0xbc5a197a986f0de0),
        b(0x3f40295ef6591848),
        b(0xbbd262bd83520706),
        b(0xbf5679880e93e5c4),
        b(0x3f637d38e3a705af),
        b(0xbf675b371a264745),
        b(0x3f64231c3bfe3e65),
        b(0xbf58e184d4921105),
        b(0x3f445d5b5a7f77fa),
        b(0xbf1bf8ece4afedd2),
        b(0xbf0ccd677aaa82f7),
        b(0x3f09e5241d5b6b15),
    ], // i=44 80.203
    [
        b(0x3fefff86cfd3e657),
        b(0xbc72e06adb26f84e),
        b(0x3f36be02102b3520),
        b(0x3bb448bcfd3cfe0c),
        b(0xbf502b15777eb7c5),
        b(0x3f5cc1d886874d5b),
        b(0xbf61bff70664651d),
        b(0x3f5fc0f76c943696),
        b(0xbf54a22286622d3e),
        b(0x3f4268887688a6e6),
        b(0xbf20fa2692fd7da2),
        b(0xbefcc13d1a82f742),
        b(0x3f04153e6537aae5),
    ], // i=45 79.393
    [
        b(0x3fefffad0b901755),
        b(0x3c670d5c9a92b65c),
        b(0x3f2fc0d55470cf51),
        b(0xbbc6f2b03553d4c8),
        b(0xbf47121aff59f6a1),
        b(0x3f5506d6992fc8ff),
        b(0xbf5ab596015fc183),
        b(0x3f58bdd79a098723),
        b(0xbf50d88da9deb868),
        b(0x3f4031cdd07e4507),
        b(0xbf222fc41430a37d),
        b(0xbedb5cc9546afcec),
        b(0x3efd7ea1c7b8fdb6),
    ], // i=46 79.358
    [
        b(0x3fefffc7a37857d2),
        b(0xbc797b30fd4b6b48),
        b(0x3f25feada379d8b7),
        b(0xbbc0546c4da57036),
        b(0xbf405304df546ed8),
        b(0x3f4e79c081b79ebc),
        b(0xbf53e5dc1062db15),
        b(0x3f530eb20ccc1f98),
        b(0xbf4b1b06c20a060d),
        b(0x3f3bd52fbd55e0ef),
        b(0xbf2214afb8835b23),
        b(0x3ee19ae9d16650a0),
        b(0x3ef42d933ee154fd),
    ], // i=47 79.5
    [
        b(0x3fefffd9fdeabcce),
        b(0x3c80c43c3bc59762),
        b(0x3f1e3bcf436a1a95),
        b(0xbba6458a28a3f9b6),
        b(0xbf36e95311166825),
        b(0x3f45e3edf674e2db),
        b(0xbf4d5be6d15abe3a),
        b(0x3f4d07da13e640c2),
        b(0xbf458106cc648748),
        b(0x3f376c840985e5eb),
        b(0xbf2111de112b1a2e),
        b(0x3ef315fc34053fbd),
        b(0x3ee939439a75a553),
    ], // i=48 80.809
];
// END GENERATED C_2
