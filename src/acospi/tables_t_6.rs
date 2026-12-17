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
// BEGIN GENERATED T_6 from acospi/acospi.c T (tools/tables)
pub(super) const T_6: [[f64; 8]; 40] = [
    [
        b(0x3ff70ebb2f6e1063),
        b(0xbfc0b6f0aaba1958),
        b(0x3fa0a6b1f2269a99),
        b(0xbf86126d23682ca7),
        b(0x3f70c5352c06ae07),
        b(0xbf5b9d0fa3003b57),
        b(0x3fe910000000210e),
        b(0x0000000000000000),
    ], // i=200 67.086
    [
        b(0x3ff70ca4d66233ae),
        b(0xbfc0aea1731de627),
        b(0x3fa09630ab979518),
        b(0xbf85f10521c1b030),
        b(0x3f70a2dd99306652),
        b(0xbf5b5599f23eee8c),
        b(0x3fe9300000002ee8),
        b(0x0000000000000000),
    ], // i=201 67.344
    [
        b(0x3ff70a8f86b98b80),
        b(0xbfc0a65a75e5e42f),
        b(0x3fa085c8595ea73c),
        b(0xbf85cfe17644d710),
        b(0x3f7080decd700a23),
        b(0xbf5b0f03bf5ff7d7),
        b(0x3fe94fffffffb9a7),
        b(0x0000000000000000),
    ], // i=202 66.677
    [
        b(0x3ff7087b3f6d7d50),
        b(0xbfc09e1ba6a459b4),
        b(0x3fa07578c87cdba6),
        b(0xbf85af0170783f1f),
        b(0x3f705f37b3589c31),
        b(0xbf5ac949d6dc2bc7),
        b(0x3fe970000000060e),
        b(0x0000000000000000),
    ], // i=203 67.396
    [
        b(0x3ff70667ff7922dc),
        b(0xbfc095e4f9058abf),
        b(0x3fa06541c678040b),
        b(0xbf858e64620bc027),
        b(0x3f703de739bfc68d),
        b(0xbf5a8469126fb4af),
        b(0x3fe98fffffffef0b),
        b(0x0000000000000000),
    ], // i=204 66.631
    [
        b(0x3ff70455c5d9026e),
        b(0xbfc08db660ce6793),
        b(0x3fa055232157043d),
        b(0xbf856e099ecc4d3f),
        b(0x3f701cec52ee141e),
        b(0xbf5a405e5924f077),
        b(0x3fe9b0000000043e),
        b(0x0000000000000000),
    ], // i=205 67.752
    [
        b(0x3ff70244918b34fc),
        b(0xbfc0858fd1dcefa9),
        b(0x3fa0451ca7a1816c),
        b(0xbf854df07c9ec259),
        b(0x3f6ff88bea8b557f),
        b(0xbf59fd269eea7691),
        b(0x3fe9d00000000f12),
        b(0x0000000000000000),
    ], // i=206 66.994
    [
        b(0x3ff70034618f5379),
        b(0xbfc07d714027b41c),
        b(0x3fa0352e285dd990),
        b(0xbf852e185377503b),
        b(0x3f6fb7e6360fe01e),
        b(0xbf59babee4b4029d),
        b(0x3fe9f000000002e0),
        b(0x0000000000000000),
    ], // i=207 67.239
    [
        b(0x3ff6fe2534e65ee6),
        b(0xbfc0755a9fbd46d7),
        b(0x3fa02557730efacb),
        b(0xbf850e807d50c06a),
        b(0x3f6f77e5841a33d9),
        b(0xbf59792437a8083a),
        b(0x3fea100000014200),
        b(0x0000000000000000),
    ], // i=208 66.531
    [
        b(0x3ff6fc170a932b07),
        b(0xbfc06d4be4c5ab01),
        b(0x3fa0159857b62acf),
        b(0xbf84ef28562ba57a),
        b(0x3f6f3887d73c6525),
        b(0xbf593853b12e12c9),
        b(0x3fea2ffffffff323),
        b(0x0000000000000000),
    ], // i=209 66.755
    [
        b(0x3ff6fa09e1997e16),
        b(0xbfc06545037eb32d),
        b(0x3fa005f0a6cae6ad),
        b(0xbf84d00f3bf9e2ed),
        b(0x3f6ef9cb3a437170),
        b(0xbf58f84a76f8707f),
        b(0x3fea5000000073de),
        b(0x0000000000000000),
    ], // i=210 66.42
    [
        b(0x3ff6f7fdb8ff0e27),
        b(0xbfc05d45f03fb1dd),
        b(0x3f9fecc062822f40),
        b(0xbf84b1348ea6d3e2),
        b(0x3f6ebbadbe1c07f7),
        b(0xbf58b905ba6835ad),
        b(0x3fea6fffffffc25b),
        b(0x0000000000000000),
    ], // i=211 67.332
    [
        b(0x3ff6f5f28fcab6a7),
        b(0xbfc0554e9f762fd0),
        b(0x3f9fcdcd910353a2),
        b(0xbf849297b0046b7c),
        b(0x3f6e7e2d7b06bab5),
        b(0xbf587a82b8778d77),
        b(0x3fea8fffffffa327),
        b(0x0000000000000000),
    ], // i=212 67.17
    [
        b(0x3ff6f3e86504d97d),
        b(0xbfc04d5f05a73871),
        b(0x3f9faf087cd83668),
        b(0xbf84743803ca3da0),
        b(0x3f6e4148902cd102),
        b(0xbf583cbeb986ff65),
        b(0x3feab000000089e6),
        b(0x0000000000000000),
    ], // i=213 67.462
    [
        b(0x3ff6f1df37b7785f),
        b(0xbfc04577176f8be7),
        b(0x3f9f9070caabc668),
        b(0xbf845614ef904aac),
        b(0x3f6e04fd2364b74d),
        b(0xbf57ffb7114af63d),
        b(0x3feacfffffffda2f),
        b(0x0000000000000000),
    ], // i=214 66.907
    [
        b(0x3ff6efd706edaac7),
        b(0xbfc03d96c98157d8),
        b(0x3f9f7206200a2bf4),
        b(0xbf84382ddac07b1d),
        b(0x3f6dc94960f33bd0),
        b(0xbf57c3691e339aec),
        b(0x3feaf00000003316),
        b(0x0000000000000000),
    ], // i=215 66.689
    [
        b(0x3ff6edcfd1b440ab),
        b(0xbfc035be10a6812a),
        b(0x3f9f53c82367c3e9),
        b(0xbf841a822e999fbb),
        b(0x3f6d8e2b7c04364b),
        b(0xbf5787d249add6d1),
        b(0x3feb0fffffff4577),
        b(0x0000000000000000),
    ], // i=216 66.811
    [
        b(0x3ff6ebc9971913b1),
        b(0xbfc02dece1bdd100),
        b(0x3f9f35b67c145f23),
        b(0xbf83fd11561f1845),
        b(0x3f6d53a1adf0498f),
        b(0xbf574cf007c9f96b),
        b(0x3feb300000006976),
        b(0x0000000000000000),
    ], // i=217 67.247
    [
        b(0x3ff6e9c4562bce7a),
        b(0xbfc0262331bdca46),
        b(0x3f9f17d0d2445aea),
        b(0xbf83dfdabe1dfd74),
        b(0x3f6d19aa36805fba),
        b(0xbf5712bfd6c485d2),
        b(0x3feb5000000028f8),
        b(0x0000000000000000),
    ], // i=218 67.03
    [
        b(0x3ff6e7c00dfd2646),
        b(0xbfc01e60f5b17ea7),
        b(0x3f9efa16cf02a351),
        b(0xbf83c2ddd51bba8a),
        b(0x3f6ce0435b62894e),
        b(0xbf56d93f3f1f0543),
        b(0x3feb700000005200),
        b(0x0000000000000000),
    ], // i=219 67.149
    [
        b(0x3ff6e5bcbd9f4ee0),
        b(0xbfc016a622ba2236),
        b(0x3f9edc881c34feee),
        b(0xbf83a61a0b56a123),
        b(0x3f6ca76b68d0ce06),
        b(0xbf56a06bd3b3a140),
        b(0x3feb90000000a39c),
        b(0x0000000000000000),
    ], // i=220 67.338
    [
        b(0x3ff6e3ba6425edef),
        b(0xbfc00ef2ae0eae10),
        b(0x3f9ebf246498e5a4),
        b(0xbf83898ed2bf3c2a),
        b(0x3f6c6f20b0de6a64),
        b(0xbf56684330da1d9b),
        b(0x3febafffffff683b),
        b(0x0000000000000000),
    ], // i=221 68.184
    [
        b(0x3ff6e1b900a5a905),
        b(0xbfc007468cfa00ed),
        b(0x3f9ea1eb53baa2ce),
        b(0xbf836d3b9eec2e4f),
        b(0x3f6c37618b84c80a),
        b(0xbf5630c2fc9fc550),
        b(0x3febd00000006378),
        b(0x0000000000000000),
    ], // i=222 69.345
    [
        b(0x3ff6dfb89234e8dd),
        b(0xbfbfff4369bb4117),
        b(0x3f9e84dc95fe24ad),
        b(0xbf83511fe51f47fc),
        b(0x3f6c002c56995215),
        b(0xbf55f9e8e6e511e0),
        b(0x3febf000000080d4),
        b(0x0000000000000000),
    ], // i=223 67.658
    [
        b(0x3ff6ddb917eb3508),
        b(0xbfbff008365e33e6),
        b(0x3f9e67f7d8934c9f),
        b(0xbf83353b1c36c67b),
        b(0x3f6bc97f75825b5c),
        b(0xbf55c3b2a877b81e),
        b(0x3fec0fffffffe3c1),
        b(0x0000000000000000),
    ], // i=224 68.43
    [
        b(0x3ff6dbba90e13891),
        b(0xbfbfe0db6aefd6a9),
        b(0x3f9e4b3cc973faa2),
        b(0xbf83198cbca81b7f),
        b(0x3f6b9359519013d6),
        b(0xbf558e1e0376e6c0),
        b(0x3fec300000017b40),
        b(0x0000000000000000),
    ], // i=225 66.926
    [
        b(0x3ff6d9bcfc31739c),
        b(0xbfbfd1bcf2affcda),
        b(0x3f9e2eab176bcc6c),
        b(0xbf82fe14408413aa),
        b(0x3f6b5db859b6eef1),
        b(0xbf555928c33413ad),
        b(0x3fec4fffffffb533),
        b(0x0000000000000000),
    ], // i=226 67.063
    [
        b(0x3ff6d7c058f6fabf),
        b(0xbfbfc2acb9017990),
        b(0x3f9e12427203e2eb),
        b(0xbf82e2d123601c35),
        b(0x3f6b289b01dad580),
        b(0xbf5524d0bb7aa9b4),
        b(0x3fec70000000725c),
        b(0x0000000000000000),
    ], // i=227 69.83
    [
        b(0x3ff6d5c4a64eb89b),
        b(0xbfbfb3aaa9735b61),
        b(0x3f9df6028992c1e8),
        b(0xbf82c7c2e26255f4),
        b(0x3f6af3ffc3d936e3),
        b(0xbf54f113c93cd1f2),
        b(0x3fec90000000af00),
        b(0x0000000000000000),
    ], // i=228 66.688
    [
        b(0x3ff6d3c9e356adc1),
        b(0xbfbfa4b6afbae969),
        b(0x3f9dd9eb0f2f62aa),
        b(0xbf82ace8fc3200bd),
        b(0x3f6abfe51e903de0),
        b(0xbf54bdefd185a769),
        b(0x3fecb000000069d4),
        b(0x0000000000000000),
    ], // i=229 66.781
    [
        b(0x3ff6d1d00f2e3d2a),
        b(0xbfbf95d0b7b5983a),
        b(0x3f9dbdfbb4b3590e),
        b(0xbf829242f0f670cc),
        b(0x3f6a8c49961d706d),
        b(0xbf548b62c1fbb358),
        b(0x3feccffffffdab99),
        b(0x0000000000000000),
    ], // i=230 66.632
    [
        b(0x3ff6cfd728f57671),
        b(0xbfbf86f8ad63635f),
        b(0x3f9da2342caeb86d),
        b(0xbf8277d0424876f2),
        b(0x3f6a592bb3bbc436),
        b(0xbf54596a9079e557),
        b(0x3fecefffffffe2d1),
        b(0x0000000000000000),
    ], // i=231 67.801
    [
        b(0x3ff6cddf2fce8cdd),
        b(0xbfbf782e7cf189da),
        b(0x3f9d86942a7aaf4b),
        b(0xbf825d9073411a53),
        b(0x3f6a268a06075d58),
        b(0xbf5428053afdd730),
        b(0x3fed0ffffffffcb7),
        b(0x0000000000000000),
    ], // i=232 66.661
    [
        b(0x3ff6cbe822dc67a3),
        b(0xbfbf697212af6f8e),
        b(0x3f9d6b1b622336bd),
        b(0xbf82438308615e39),
        b(0x3f69f4632000f065),
        b(0xbf53f730c759eb2c),
        b(0x3fed2fffffff8613),
        b(0x0000000000000000),
    ], // i=233 68.561
    [
        b(0x3ff6c9f201432a22),
        b(0xbfbf5ac35b125683),
        b(0x3f9d4fc9886c99f3),
        b(0xbf8229a78794a279),
        b(0x3f69c2b59a1fbc59),
        b(0xbf53c6eb43676924),
        b(0x3fed4fffffffe829),
        b(0x0000000000000000),
    ], // i=234 67.111
    [
        b(0x3ff6c7fcca286aaf),
        b(0xbfbf4c2242b6adcc),
        b(0x3f9d349e52d4717a),
        b(0xbf820ffd782eafb8),
        b(0x3f69918011615bc1),
        b(0xbf539732c46b55d7),
        b(0x3fed6ffffffec17b),
        b(0x0000000000000000),
    ], // i=235 67.524
    [
        b(0x3ff6c6087cb29418),
        b(0xbfbf3d8eb65b2754),
        b(0x3f9d19997787148a),
        b(0xbf81f68462dee925),
        b(0x3f6960c12776bf74),
        b(0xbf5368056757a8e7),
        b(0x3fed8fffffffdc37),
        b(0x0000000000000000),
    ], // i=236 68.433
    [
        b(0x3ff6c4151809b324),
        b(0xbfbf2f08a2e66ea4),
        b(0x3f9cfebaad68cd8a),
        b(0xbf81dd3bd1b6361e),
        b(0x3f69307783279516),
        b(0xbf53396150c35ce0),
        b(0x3fedafffffffe8af),
        b(0x0000000000000000),
    ], // i=237 67.074
    [
        b(0x3ff6c2229b56bc1e),
        b(0xbfbf208ff561717c),
        b(0x3f9ce401ac09dcb7),
        b(0xbf81c4235018f579),
        b(0x3f6900a1cf371299),
        b(0xbf530b44abfbe7b8),
        b(0x3fedd00000004228),
        b(0x0000000000000000),
    ], // i=238 67.507
    [
        b(0x3ff6c03105c3fb8b),
        b(0xbfbf12249afa616c),
        b(0x3f9cc96e2baaac6a),
        b(0xbf81ab3a6ac04284),
        b(0x3f68d13ebb845160),
        b(0xbf52ddadac03227d),
        b(0x3fedefffffff9323),
        b(0x0000000000000000),
    ], // i=239 67.417
];
// END GENERATED T_6
