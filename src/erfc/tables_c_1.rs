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
// Source map: `C_1` is rows 1 to 24 of the table `C` (lines 99-122 of erfc.c).

//! The table `C` of the fast path of `cr_erf_fast` in `cr_erfc`: for 1 <= i < 95, `C[i-1]` is a degree-10 polynomial approximation of erf(i/16+1/32+x) for -1/32 <= x <= 1/32.
//! Part 1: rows 1 to 24.

use crate::b;

// BEGIN GENERATED C_1 from erfc/erfc.c C (tools/tables)
pub(super) const C_1: [[f64; 13]; 24] = [
    [
        b(0x3fbb0081148a873a),
        b(0xbc2f0295f16ba5d8),
        b(0x3ff1e565bca400d4),
        b(0xbc962d0ac26c78d3),
        b(0xbfbad8189af6013d),
        b(0xbfd7712743c42914),
        b(0x3faaafd4760d7634),
        b(0x3fbba14988b4127e),
        b(0xbf91afcdb244078a),
        b(0xbf99d72ee25cf211),
        b(0x3f719502f7beca8f),
        b(0x3f73b955bfd46624),
        b(0xbf4a4e2d4d32228b),
    ], // i=1 69.005
    [
        b(0x3fc662a0bdf7a89f),
        b(0xbc4ef7bc5856c2d4),
        b(0x3ff19e5e92b964ab),
        b(0x3c6cca4dec08a640),
        b(0xbfc605f63767bdd6),
        b(0xbfd6582e9b69c9a9),
        b(0x3fb5aa32b580ec64),
        b(0x3fb97594c2593d3e),
        b(0xbf9c69c62749fb7f),
        b(0xbf96fa7f611aacdc),
        b(0x3f7bf1e628a4606e),
        b(0x3f70e50e4329e8a9),
        b(0xbf568ca9c1954b4c),
    ], // i=2 70.057
    [
        b(0x3fcf190aa85540e2),
        b(0xbc6e522ac9f718e6),
        b(0x3ff135e3075d076b),
        b(0xbc6e2d8ed30e4a48),
        b(0xbfce1e4d4ce2ccfb),
        b(0xbfd4c04e66e0d59b),
        b(0x3fbd2855d59988e8),
        b(0x3fb659a35f29781a),
        b(0xbfa2cf6266a634c8),
        b(0xbf92ef4180b1f3fa),
        b(0x3f823199a6da60e3),
        b(0x3f69e80d13a3368c),
        b(0xbf5ba4e4eff641dd),
    ], // i=3 70.889
    [
        b(0x3fd3c9aa8b84beda),
        b(0x3c538ec27d3e5820),
        b(0x3ff0ae54fa490723),
        b(0xbc9d016b7bc67433),
        b(0xbfd2c41f99922807),
        b(0xbfd2b900b640a201),
        b(0x3fc1c6c7eef8fa14),
        b(0x3fb277ad7822021e),
        b(0xbfa66c9b2023b9df),
        b(0xbf8bf7e7b4e8559e),
        b(0x3f853005de4b5751),
        b(0x3f60737c6ba405f0),
        b(0xbf606ccc916b15dc),
    ], // i=4 70.343
    [
        b(0x3fd7e15944d9d3e4),
        b(0xbc695f819cf77862),
        b(0x3ff00abcf3e187a9),
        b(0x3c85860d868dc542),
        b(0xbfd60ec3cf561a89),
        b(0xbfd05599bafe4ecc),
        b(0x3fc451ef6280e70f),
        b(0x3fac06c6e434be6f),
        b(0xbfa8e2d73679096f),
        b(0xbf80ea4a60550d9c),
        b(0x3f86c911882cc99c),
        b(0x3f48c65a9990353b),
        b(0xbf61e8a88301a7b5),
    ], // i=5 69.074
    [
        b(0x3fdbccfec24855b8),
        b(0xbc7472ab1c2b898c),
        b(0x3fee9d5a8e4c934e),
        b(0xbc79a002a2814a72),
        b(0xbfd8dfd9939e37af),
        b(0xbfcb588d8dc5bb96),
        b(0x3fc62338788aee97),
        b(0x3fa26cf85bc6dff9),
        b(0xbfaa1bcaa91da902),
        b(0xbf65b4a7d42d0f64),
        b(0x3f86edef7de2b68d),
        b(0xbf4037b458e2da8c),
        b(0xbf5e8d6001a54334),
    ], // i=6 70.183
    [
        b(0x3fdf86faa9428f9d),
        b(0x3c79996c0c376e32),
        b(0x3fecfc41e36c7df9),
        b(0xbc79be994724ea34),
        b(0xbfdb2c7dc535b619),
        b(0xbfc5a9de93f9c0d5),
        b(0x3fc7317958d24aae),
        b(0x3f9133e02ab7d777),
        b(0xbfaa155bbde32db8),
        b(0x3f672049c0cc8525),
        b(0x3f85adde5c722d85),
        b(0xbf5b0a7ec5dc80fc),
        b(0xbf5aa9393b806535),
    ], // i=7 70.135
    [
        b(0x3fe1855a5fd3dd50),
        b(0x3c88f6964e67d61a),
        b(0x3feb3aafcc27502e),
        b(0xbc7a9dd26edea8a2),
        b(0xbfdcee5ac8e9c531),
        b(0xbfbfa02983c853d1),
        b(0x3fc77cd75ec73100),
        b(0xbf5fa6f82f9333b7),
        b(0xbfa8e0db5528e559),
        b(0x3f800bf7062212bc),
        b(0x3f83319e670adc9f),
        b(0xbf658833e091aa36),
        b(0xbf58f99b6e81e8f5),
    ], // i=8 69.816
    [
        b(0x3fe32a54cb8db67b),
        b(0xbc696221f7e18978),
        b(0x3fe96164fafd8de3),
        b(0x3c70887f82841acc),
        b(0xbfde23a7ea0d187e),
        b(0xbfb3f5ee1564be49),
        b(0x3fc70e469de06907),
        b(0xbf93da6878ae6fd8),
        b(0xbfa6a0d076468415),
        b(0x3f88cf081f1fc304),
        b(0x3f7f6d62866525e6),
        b(0xbf6b93149d5701a4),
        b(0xbf51a6c1a9f7ea73),
    ], // i=9 70.229
    [
        b(0x3fe4b13713ad3513),
        b(0x3c6e944ee1b212e4),
        b(0x3fe7791b886e7403),
        b(0xbc6da43cb53d911c),
        b(0xbfdecef42310f844),
        b(0xbfa15c3c5ce705df),
        b(0x3fc5f6890affa468),
        b(0xbfa1da642fabd4da),
        b(0xbfa385991202c7eb),
        b(0x3f8fa4f37fc7c6d4),
        b(0x3f77156b4e430998),
        b(0xbf6f546a4377d648),
        b(0xbf432e4e5abb1e1a),
    ], // i=10 70.743
    [
        b(0x3fe61955607dd15d),
        b(0x3c898ff39319ab83),
        b(0x3fe58a445da7c74c),
        b(0x3c808ec8e156809b),
        b(0xbfdef6c246a12e7e),
        b(0x3f7e83e0da030480),
        b(0x3fc44cc65df8bfc7),
        b(0xbfa87d3c8dd62c82),
        b(0xbf9f9271a8a1d4e2),
        b(0x3f9225234c1c0a0e),
        b(0x3f6c0b0e055a0c48),
        b(0xbf70585251f84919),
        b(0xbf285bfb02436e0f),
    ], // i=11 70.022
    [
        b(0x3fe762870f720c6f),
        b(0x3c8118b1ba6da9a7),
        b(0x3fe39ccc1b136d5a),
        b(0x3c5faa9371c0dd80),
        b(0xbfdea4feea4e5add),
        b(0x3fa715e595343353),
        b(0x3fc22cdbdb4cdd0c),
        b(0xbfada50ae547e69e),
        b(0xbf975578f87f217d),
        b(0x3f9353319c65f251),
        b(0x3f539db53a2d03d5),
        b(0xbf6fc0364ce17870),
        b(0x3f3272bc18b0f2ce),
    ], // i=12 70.545
    [
        b(0x3fe88d1cd474a2e0),
        b(0x3c86f571ada77d52),
        b(0x3fe1b7e98fe26217),
        b(0x3c7952bd607eb12e),
        b(0xbfdde65a22ce0587),
        b(0x3fb40686a3f3dc2b),
        b(0x3fbf6b0cb6926c42),
        b(0xbfb09c7caecd317d),
        b(0xbf8da668f759eaea),
        b(0x3f9364e72035e80a),
        b(0xbf4d421975736447),
        b(0xbf6cc98454e96141),
        b(0x3f4a8860fdf17259),
    ], // i=13 71.537
    [
        b(0x3fe999d4192a5715),
        b(0xbc8c888a5759a92c),
        b(0x3fdfc3ee5d1524b0),
        b(0xbc527e60faac0278),
        b(0xbfdcc990045b293f),
        b(0x3fbb37338e6ac814),
        b(0x3fba0d11fe9ba61a),
        b(0xbfb19bb2ca3816ba),
        b(0xbf7a0b7d94791f03),
        b(0x3f9274a59774d5e6),
        b(0xbf664adea7b36f57),
        b(0xbf683684bd8ef173),
        b(0x3f538905afd229ff),
    ], // i=14 70.033
    [
        b(0x3fea89c850b7d54d),
        b(0xbc8e2752ebf0cd02),
        b(0x3fdc40b0729ed548),
        b(0xbc7c4c1c4927306d),
        b(0xbfdb5eaaef09de9d),
        b(0x3fc0847c7dad86af),
        b(0x3fb47de0a4f796ca),
        b(0xbfb1d9de8b54a3ec),
        b(0x3f533252fb810c7c),
        b(0x3f90ab3e329ded2f),
        b(0xbf712d82076274ed),
        b(0xbf6287bb4a78d728),
        b(0x3f557d31bd574da0),
    ], // i=15 70.519
    [
        b(0x3feb5e62fce16095),
        b(0x3c7bc3cff4400364),
        b(0x3fd8eed36b886d93),
        b(0x3c7ea7e17b96436d),
        b(0xbfd9b64a06e4b100),
        b(0x3fc2bb6e2c74d4fe),
        b(0x3fadee322c062364),
        b(0xbfb169960d5a983d),
        b(0x3f7feab4ad0bfc14),
        b(0x3f8c76eb94b07a5f),
        b(0xbf7584474ae8f994),
        b(0xbf588df75be9251f),
        b(0x3f54edef50317090),
    ], // i=16 72.437
    [
        b(0x3fec194b1d49a184),
        b(0xbc66770a58b27668),
        b(0x3fd5d4fd33729015),
        b(0xbc76db7d76e9e97b),
        b(0xbfd7e0f4f0454d97),
        b(0x3fc444bc66c35bc4),
        b(0x3fa356dbb5432550),
        b(0xbfb0643de6e8c574),
        b(0x3f8b2e1f789415e4),
        b(0x3f86ba6d9f4af32f),
        b(0xbf78138bf4573a6a),
        b(0xbf47e6e52a583322),
        b(0x3f50f87322fa18a3),
    ], // i=17 70.211
    [
        b(0x3fecbc54b476248d),
        b(0x3c81a5083b01ec0d),
        b(0x3fd2f7cc3fe6f423),
        b(0x3c79fbb4b774e85d),
        b(0xbfd5ee8429e30a49),
        b(0x3fc52a8395f96270),
        b(0x3f9313759f199499),
        b(0xbfadcf844d90282c),
        b(0x3f91e45f25ab54a1),
        b(0x3f8091cb68a58665),
        b(0xbf78ea40b0ac8b7b),
        b(0xbee6b91b1bf985f2),
        b(0x3f5158d9c0e1c327),
    ], // i=18 73.007
    [
        b(0x3fed4970f9ce00d9),
        b(0xbc756704209fca70),
        b(0x3fd059f59af7a906),
        b(0xbc70ce27da57f153),
        b(0xbfd3eda354ddd5ff),
        b(0x3fc57b85ad436067),
        b(0x3f58e90c2a157e8d),
        b(0xbfaa2893b28f4033),
        b(0x3f94d6af4484a1cb),
        b(0x3f74ccee8c8b1f57),
        b(0xbf783304b9e2e312),
        b(0x3f440cb679d0a832),
        b(0x3f4d6b5f4bdef24b),
    ], // i=19 75.628
    [
        b(0x3fedc29fb60715af),
        b(0x3c8ab029f047a087),
        b(0x3fcbf8e1b1ca2279),
        b(0x3be0426e10a38000),
        b(0xbfd1eb7095e57e16),
        b(0x3fc549ea6f7a013f),
        b(0xbf8b10f20d110552),
        b(0xbfa61420b5b34a55),
        b(0x3f9677b7ea46c6f2),
        b(0x3f624f9940ffd840),
        b(0xbf76304445e5f6ca),
        b(0x3f5222fabfa75bb0),
        b(0x3f3fdcf55be3c03e),
    ], // i=20 70.096
    [
        b(0x3fee29e22a89d766),
        b(0x3c8bcc9d569ed217),
        b(0x3fc7bd5c7df3fe9c),
        b(0x3c6488f3b06e1394),
        b(0xbfcfe674493fde22),
        b(0x3fc4a9feacf7e222),
        b(0xbf9a0082c90a1b0d),
        b(0xbfa1cf0e7655f99a),
        b(0x3f96e3396f042620),
        b(0xbf33a2d2cdd5650d),
        b(0xbf7334add14b9a31),
        b(0x3f57e12864580191),
        b(0x3f3dae75c3e2be46),
    ], // i=21 74.177
    [
        b(0x3fee812fc64db369),
        b(0x3c83c66a6a23d9a5),
        b(0x3fc3fda6bc016994),
        b(0x3c6586ddaff31a18),
        b(0xbfcc1cb27861fc79),
        b(0x3fc3b1051230b982),
        b(0xbfa1e645a2a638ff),
        b(0xbf9b1f643b14fd89),
        b(0x3f964297d7a66c20),
        b(0xbf63e365adfbccae),
        b(0xbf6f2aa2b3ef5ec2),
        b(0x3f5b3339ee2c8c49),
        b(0x3f20ef5710223110),
    ], // i=22 71.398
    [
        b(0x3feeca6ccd709544),
        b(0x3c6f3de8f1953470),
        b(0x3fc0b3f52ce8c383),
        b(0x3c6d1234b508bcfb),
        b(0xbfc8885019f5df29),
        b(0x3fc274275fc87eae),
        b(0xbfa57f7386bfd263),
        b(0xbf930769f45aaa8b),
        b(0x3f94c8231709cfee),
        b(0xbf70c2c99c75913f),
        b(0xbf67514483efc090),
        b(0x3f5c3ebcf121a533),
        b(0x3eede2f1801b8480),
    ], // i=23 73.855
    [
        b(0x3fef0762fde45ee6),
        b(0x3c89c3612a14fb77),
        b(0x3fbbb1c972f23e50),
        b(0x3c5ba69c564971e1),
        b(0xbfc5341e3c0177b6),
        b(0x3fc107929f6e7528),
        b(0xbfa7e1b362eacfe6),
        b(0xbf873b61e487b8a9),
        b(0x3f92aa763e0343a9),
        b(0xbf759a388fd2272d),
        b(0xbf5eea3c7f50e8de),
        b(0x3f5b5026fd87d0ca),
        b(0xbf30f2c660125dc6),
    ], // i=24 71.363
];
// END GENERATED C_1
