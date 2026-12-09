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
// Source map: `C_3` is rows 49 to 72 of the table `C` (lines 147-170 of erfc.c).

//! The table `C` of the fast path of `cr_erf_fast` in `cr_erfc`: for 1 <= i < 95, `C[i-1]` is a degree-10 polynomial approximation of erf(i/16+1/32+x) for -1/32 <= x <= 1/32.
//! Part 3: rows 49 to 72.

use crate::b;

// BEGIN GENERATED C_3 from erfc/erfc.c C (tools/tables)
pub(super) const C_3: [[f64; 13]; 24] = [
    [
        b(0x3fefffe68f4fa777),
        b(0x3c32f21786b76440),
        b(0x3f149e17724f4d41),
        b(0x3ba747684f0023e4),
        b(0xbf2fe48c44d2ab81),
        b(0x3f3f2bd95d72a532),
        b(0xbf457389188a71a9),
        b(0x3f45decc4058f7a1),
        b(0xbf40d559cf0f2957),
        b(0x3f33583904af6f83),
        b(0xbf1efd7979333337),
        b(0x3ef904cf9fa5c1f6),
        b(0x3eda13a094bd56a2),
    ], // i=49 81.559
    [
        b(0x3fefffef1960d85d),
        b(0xbc8f7cc78053f6ad),
        b(0x3f0be6abbb10a5aa),
        b(0xbb9e50b219d40126),
        b(0xbf260403819b22b8),
        b(0x3f35fff1dde5305e),
        b(0xbf3f0c93c73e7f42),
        b(0x3f404cbf67af6c26),
        b(0xbf3a04893510426c),
        b(0x3f2f66b51a7bc4a0),
        b(0xbf1b410d7f2fd319),
        b(0x3efb99f9eb427956),
        b(0x3ebf26fcffb14441),
    ], // i=50 82.307
    [
        b(0x3feffff4db27f146),
        b(0x3c8ddecdd5e1d408),
        b(0x3f02bb5cc22e5db6),
        b(0x3b9c5112eca8acde),
        b(0xbf1e258948829ed1),
        b(0x3f2ec8a8e59d9d5b),
        b(0xbf36425722b9f3cd),
        b(0x3f380a83a7103b4b),
        b(0xbf33dbb9374004f9),
        b(0x3f2913b301d37bde),
        b(0xbf17563b0d94459f),
        b(0x3efbc01eea9a10be),
        b(0xbeb3df26463df6a5),
    ], // i=51 82.355
    [
        b(0x3feffff8b500e77c),
        b(0xbc71014e1f83ed4c),
        b(0x3ef8f4ccca7fc90d),
        b(0x3b9a5d4ec8b9de43),
        b(0xbf1478cffe1cd2ed),
        b(0x3f2559f04ad4de62),
        b(0xbf2f9e163b15c466),
        b(0x3f318bda8b8c1315),
        b(0xbf2df381bd3c058e),
        b(0x3f23b94f531bb6be),
        b(0xbf1385f32481ed94),
        b(0x3efa414bd2b7cb3c),
        b(0xbecac2bbe30f8767),
    ], // i=52 83.754
    [
        b(0x3feffffb43555b5f),
        b(0x3c8c17f83b8d73a2),
        b(0x3ef07ebd2a2d2844),
        b(0x3b9d1bbdc704f49b),
        b(0xbf0b93e442837f52),
        b(0x3f1d5cf1514977f3),
        b(0xbf263f5eb46877fd),
        b(0x3f295a0411e668b1),
        b(0xbf2652e5f2a88269),
        b(0x3f1e950ddb7f5444),
        b(0xbf0ffeb9383bdb3d),
        b(0x3ef7c24392346fdd),
        b(0xbed1f3b3254d7230),
    ], // i=53 83.181
    [
        b(0x3feffffcf23ff5fc),
        b(0xbc8b18a8b25039c4),
        b(0x3ee5a2adfa0b4bc4),
        b(0x3b8eb6d61aaaf95c),
        b(0xbf026c8826ed9e85),
        b(0x3f140473571d5383),
        b(0xbf1f057dbf365c0a),
        b(0x3f22217929fed933),
        b(0xbf207324014ddb42),
        b(0x3f1762758a56d654),
        b(0xbf09ba250c662e90),
        b(0x3ef4c25759179e3d),
        b(0xbed3e800358f1a7b),
    ], // i=54 83.812
    [
        b(0x3feffffe0bd3e852),
        b(0xbc5d7ece4ab53150),
        b(0x3edc282cd3957eda),
        b(0x3b6eb3cf4fd14280),
        b(0xbef86ad6df7ba401),
        b(0x3f0b0f313eeb65a6),
        b(0xbf156e457745d637),
        b(0x3f19ad1f65a78253),
        b(0xbf17f92ad8542929),
        b(0x3f11a5578c0d30b3),
        b(0xbf04548d876bb0a3),
        b(0x3ef19e60bf53b25a),
        b(0xbed3f1745170e2d3),
    ], // i=55 85.046
    [
        b(0x3feffffec2641a9e),
        b(0xbc8e7ba4fdaaa8c8),
        b(0x3ed22df298214423),
        b(0xbb5a9d49552152a4),
        b(0xbef00c902a4d5e27),
        b(0x3f022234eb745941),
        b(0xbf0d57a2be01db67),
        b(0x3f1200c2ffad65f1),
        b(0xbf1147585d43f49a),
        b(0x3f0a4b07aec797e9),
        b(0xbeff9d088bbeff64),
        b(0x3eed2b2be4e42422),
        b(0xbed2bb57c0cf2941),
    ], // i=56 84.87
    [
        b(0x3fefffff37d63a36),
        b(0xbc6753e3241c01b0),
        b(0x3ec74adc8f4064d3),
        b(0x3b6de8a904d5c372),
        b(0xbee4ed4228b3da96),
        b(0x3ef81918baca1979),
        b(0xbf03e81c09c29601),
        b(0x3f09004afed1bde9),
        b(0xbf08a40e183ee3fc),
        b(0x3f0359242a8b8c58),
        b(0xbef834b953bcb845),
        b(0x3ee79e345fb0b20d),
        b(0xbed0bb2d323900ce),
    ], // i=57 85.252
    [
        b(0x3fefffff82cdcf1b),
        b(0x3c8046bbe9897fd5),
        b(0x3ebd9c73698fb1dc),
        b(0x3b588de36481dfb5),
        b(0xbedb11017e7d5893),
        b(0x3eefc0dfadc2c6d6),
        b(0xbefac4e1aa499ac6),
        b(0x3f0131810ab2e2e3),
        b(0xbf01629d94abc864),
        b(0x3efc22a71036c259),
        b(0xbef244452f74de31),
        b(0x3ee2bf17664310c1),
        b(0xbeccd1b31a8349be),
    ], // i=58 84.869
    [
        b(0x3fefffffb248c39d),
        b(0x3c89b9a41713558c),
        b(0x3eb2acee2f5ecdb8),
        b(0xbb32d1692a9a105c),
        b(0xbed15cc5700a2341),
        b(0x3ee4be757b934819),
        b(0xbef1d6ab6f8cbf7c),
        b(0x3ef76c5a3035bdab),
        b(0xbef847332578dfac),
        b(0x3ef437f23f8d25ff),
        b(0xbeeb305e625a092d),
        b(0x3edd3886ff986fef),
        b(0xbec81f2189b385a2),
    ], // i=59 85.208
    [
        b(0x3fefffffd01f36af),
        b(0xbc8d41915db812ef),
        b(0x3ea75fa8dbc84bec),
        b(0x3b3a5cd79572a1a6),
        b(0xbec6186d9fc357c5),
        b(0x3edae02322e08822),
        b(0xbee79082befd50ca),
        b(0x3eef9c26e211b174),
        b(0xbef0c768235c378b),
        b(0x3eecba7164e1064f),
        b(0xbee3f75c28c31ac8),
        b(0x3ed663fcfff77e44),
        b(0xbec3a6da35f36ee6),
    ], // i=60 85.253
    [
        b(0x3fefffffe2ba0ea5),
        b(0xbc826cd7908cba2b),
        b(0x3e9d06ad6ecdf971),
        b(0xbb3020b74d9d30fb),
        b(0xbebbe46aa879edb2),
        b(0x3ed143860c49d129),
        b(0xbededabcbc3e620d),
        b(0x3ee52139c87e9c82),
        b(0xbee6f567cd982028),
        b(0x3ee42ebd266abd62),
        b(0xbedcf2f0c6adfb3e),
        b(0x3ed0e2c0ed67786c),
        b(0xbebf50cb81b9b190),
    ], // i=61 85.484
    [
        b(0x3fefffffee3cc32c),
        b(0x3c7e429188c949b8),
        b(0x3e91e1e857adc568),
        b(0x3b32439f8a1649bb),
        b(0xbeb1769ce59fb2c8),
        b(0x3ec5fe5d47560794),
        b(0xbed405da04875e51),
        b(0x3edbfc96a938083d),
        b(0xbedf19ff5e59cbe9),
        b(0x3edc0c4d50d275bf),
        b(0xbed4b9df120462ae),
        b(0x3ec916640ee35de4),
        b(0xbeb874483d99c37e),
    ], // i=62 85.73
    [
        b(0x3feffffff54dab72),
        b(0xbc8a443df643729a),
        b(0x3e85dcd669f2cd34),
        b(0xbb1ceb1ec59e0c28),
        b(0xbea5b11cbd1ee799),
        b(0x3ebbc91a6b1c1839),
        b(0xbec9c2c5d12dfa2c),
        b(0x3ed25d1e3c70364f),
        b(0xbed4dbe26c88e4f7),
        b(0x3ed347bb8350b422),
        b(0xbecd51d3280da8a0),
        b(0x3ec25ed8e5b466b5),
        b(0xbeb2b9c5d3390919),
    ], // i=63 86.036
    [
        b(0x3feffffff99b79d2),
        b(0xbc758ff1c425f8de),
        b(0x3e7a854ea14102a9),
        b(0xbb121745e4b4fcb3),
        b(0xbe9aba593e8384ae),
        b(0x3eb167c252a45678),
        b(0xbec06d78ca0424a3),
        b(0x3ec7e0f59fcfa53d),
        b(0xbecbb4d48383b847),
        b(0x3eca39f3ad9a397f),
        b(0xbec47e836879c374),
        b(0x3eba89244d14b829),
        b(0xbeac33e15a6dbe37),
    ], // i=64 86.403
    [
        b(0x3feffffffc355dfd),
        b(0x3c688cb60fd4511c),
        b(0x3e6febc107d5efab),
        b(0xbaed9ed10902067c),
        b(0xbe9055a3c70279a4),
        b(0x3ea59ff37766e9a7),
        b(0xbeb4c53adb9dcc4d),
        b(0x3ebec49242997849),
        b(0xbec23927ad6ac54f),
        b(0x3ec1a6e0676c7463),
        b(0xbebc5239f6a88a96),
        b(0x3eb2e991308bf6fa),
        b(0xbea4e276c09fe81b),
    ], // i=65 86.718
    [
        b(0x3feffffffdc4ad7a),
        b(0xbc8d75de787812d4),
        b(0x3e630f93c3699079),
        b(0xbaf8f941ab38e9da),
        b(0xbe83ce2f890bb01d),
        b(0x3e9aa5010863c83b),
        b(0xbeaa08ef1ca16360),
        b(0x3eb3a4a6af3cafac),
        b(0xbeb7be1e832218f0),
        b(0x3eb784775c30c386),
        b(0xbeb3593046482ce3),
        b(0x3eaa9d448178fbfd),
        b(0xbe9e77bb85451c65),
    ], // i=66 87.121
    [
        b(0x3feffffffeb24467),
        b(0x3c8bff89ef33d6dd),
        b(0x3e56961b8d641d07),
        b(0xbaf74a7fc97b1544),
        b(0xbe77d2510f1f969d),
        b(0x3e90476b165ac852),
        b(0xbea02d3a3b9d195e),
        b(0x3ea8db3567bef1df),
        b(0xbeaea3ef4e3a126b),
        b(0x3eaf03b0861a59ac),
        b(0xbeaa250ca467705a),
        b(0x3ea27e9995f6dfcd),
        b(0xbe95e77b673c6d74),
    ], // i=67 87.557
    [
        b(0x3fefffffff3e8892),
        b(0x3c5befbf8d294678),
        b(0x3e4a8e405e651ab7),
        b(0x3ab167a2d8cf6b18),
        b(0xbe6c6c40e5083698),
        b(0x3e83ba47a17512fd),
        b(0xbe93ee334beef6ec),
        b(0x3e9f2bf9e6c43e99),
        b(0xbea395c08ac8e281),
        b(0x3ea43ee4b521ccad),
        b(0xbea178f0deeb9b20),
        b(0x3e9964e51b0f0532),
        b(0xbe8f0cc4ecca5c2f),
    ], // i=68 87.991
    [
        b(0x3fefffffff90b2e3),
        b(0xbc7d82d94a90f1e4),
        b(0x3e3efac5187b2864),
        b(0x3acf1301ae680614),
        b(0xbe60d229044adeee),
        b(0x3e77b5bc9db47d00),
        b(0xbe88588212e670c2),
        b(0x3e935f42db1989fa),
        b(0xbe98cd98865c4ff0),
        b(0x3e9a2b8587c48078),
        b(0xbe971aa2de99af9c),
        b(0x3e913a89805c15d9),
        b(0xbe85b53ca1bcf01a),
    ], // i=69 88.463
    [
        b(0x3fefffffffc0748f),
        b(0x3c66ef7a9caef280),
        b(0x3e31edfa3c5f5ccb),
        b(0x3ac368f60e2e6cfa),
        b(0xbe53c025a6810c37),
        b(0x3e6c42f78a0989ad),
        b(0xbe7d7c6c3583c6e3),
        b(0x3e87dd6ccb5c93b4),
        b(0xbe8f1ec2f699fdcc),
        b(0x3e90bf7a04407a8c),
        b(0xbe8e3aafe6dfd4e0),
        b(0x3e871bc3a55b63f4),
        b(0xbe7df66b11724e7c),
    ], // i=70 88.939
    [
        b(0x3fefffffffdbff2a),
        b(0x3c749438981099b2),
        b(0x3e24979ac8b28928),
        b(0xbacc2f44bcf3ce52),
        b(0xbe47015eec37753a),
        b(0x3e60b487791590cf),
        b(0xbe71b44b64c3c995),
        b(0x3e7d23ff3ef8dd83),
        b(0xbe8357d673d1ccfc),
        b(0x3e853a563ce0e9e3),
        b(0xbe83921106a960f6),
        b(0x3e7ea527d318f96e),
        b(0xbe746bd6cea7103d),
    ], // i=71 89.458
    [
        b(0x3fefffffffebc1a9),
        b(0x3c7e0e5facabfab4),
        b(0x3e177756ec9f78fb),
        b(0x3aae20366d0e0306),
        b(0xbe3a9530780ca70c),
        b(0x3e53962ecb10df65),
        b(0xbe651494525dee64),
        b(0x3e71a2961b90efb0),
        b(0xbe77d35cd0b404bf),
        b(0x3e7aa596d9d73afb),
        b(0xbe791493d8d43ba2),
        b(0x3e74184505343c2d),
        b(0xbe6b7d977f1a3402),
    ], // i=72 89.993
];
// END GENERATED C_3
