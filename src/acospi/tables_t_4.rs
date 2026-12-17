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
// BEGIN GENERATED T_4 from acospi/acospi.c T (tools/tables)
pub(super) const T_4: [[f64; 8]; 40] = [
    [
        b(0x3ff14a954c3a1c3b),
        b(0xbff22274adc711fc),
        b(0xbfd5ee5cfd76c7bf),
        b(0xbfdccabd9eddd7db),
        b(0xbfdf274030a3f916),
        b(0xbfe5823a2029f70c),
        b(0xbfee2e5bd3fac846),
        b(0x3fde1ffffffed671),
    ], // i=120 64.427
    [
        b(0x3ff1386d54ba021a),
        b(0xbff22d8193b1bd46),
        b(0xbfd64579d3932aec),
        b(0xbfdd490d8e518293),
        b(0xbfe000f5cbd53864),
        b(0xbfe63b134e48c64f),
        b(0xbfef71f4ea30620d),
        b(0x3fde60000000d03e),
    ], // i=121 64.194
    [
        b(0x3ff1263a3a6de6f8),
        b(0xbff238ba679f577b),
        b(0xbfd69e16c8150fa5),
        b(0xbfddcad6cf6bf31b),
        b(0xbfe071fafd274794),
        b(0xbfe6fbb1afed0ff4),
        b(0xbff062cd246e6ac0),
        b(0x3fde9fffffff9237),
    ], // i=122 65.378
    [
        b(0x3ff113fbd1058181),
        b(0xbff2441fec425bd9),
        b(0xbfd6f83e73cf4c6d),
        b(0xbfde50377c16692a),
        b(0xbfe0e6d77af50b36),
        b(0xbfe7c47827f199fa),
        b(0xbff11515efa000e9),
        b(0x3fdedfffffffeccd),
    ], // i=123 64.334
    [
        b(0x3ff101b1eb6d0810),
        b(0xbff24fb2e9af69e9),
        b(0xbfd753fbcbbecd64),
        b(0xbfded94ef4811f51),
        b(0xbfe15fb51068e769),
        b(0xbfe895cf52da6841),
        b(0xbff1d0587127d8e0),
        b(0x3fdf2000000019d8),
    ], // i=124 64.443
    [
        b(0x3ff0ef5c5bc514ef),
        b(0xbff25b742d8df698),
        b(0xbfd7b15a2502a722),
        b(0xbfdf663def8f95d7),
        b(0xbfe1dcbfa2dfb23b),
        b(0xbfe97025e7c61ab0),
        b(0xbff295124f7c97cc),
        b(0x3fdf60000000fbd8),
    ], // i=125 64.871
    [
        b(0x3ff0dcfaf35ef7af),
        b(0xbff267648b481c97),
        b(0xbfd8106538efc8af),
        b(0xbfdff7268c174013),
        b(0xbfe25e255143683c),
        b(0xbfea53f1205d88dc),
        b(0xbff363e049e0de42),
        b(0x3fdf9fffffff2eab),
    ], // i=126 64.459
    [
        b(0x3ff0ca8d82b329d9),
        b(0xbff27384dc402fc9),
        b(0xbfd871292977235b),
        b(0xbfe0461631a75b32),
        b(0xbfe2e41695e9c902),
        b(0xbfeb41ad28de1093),
        b(0xbff43d523412b4f6),
        b(0x3fdfdfffffffda81),
    ], // i=127 64.991
    [
        b(0x3ff0b813d95feb08),
        b(0xbff27fd600031d0c),
        b(0xbfd8d3b285994611),
        b(0xbfe092ba4e089d6a),
        b(0xbfe36ec66a3deb39),
        b(0xbfec39dd98242b7c),
        b(0xbff5220c8aed571f),
        b(0x3fe01000000034e4),
    ], // i=128 64.932
    [
        b(0x3ff0a58dc620307c),
        b(0xbff28c58dc81f30c),
        b(0xbfd9380e4e3c5563),
        b(0xbfe0e192ffc2b85d),
        b(0xbfe3fe6a6d2db80d),
        b(0xbfed3d0df143b66d),
        b(0xbff612c29c4f4832),
        b(0x3fe0300000001efa),
    ], // i=129 64.567
    [
        b(0x3ff092fb16c4224c),
        b(0xbff2990e5e4ccab4),
        b(0xbfd99e49fb391779),
        b(0xbfe132b4877a78d0),
        b(0xbfe4933b0c34cf38),
        b(0xbfee4bd22f023ae7),
        b(0xbff71026c5d36295),
        b(0x3fe05000000210b2),
    ], // i=130 64.738
    [
        b(0x3ff0805b9830e811),
        b(0xbff2a5f778cb0ecc),
        b(0xbfda067380816973),
        b(0xbfe186340d59d297),
        b(0xbfe52d73aed40b89),
        b(0xbfef66c759a2a931),
        b(0xbff81b0dea82a6fb),
        b(0x3fe06fffffffe3e3),
    ], // i=131 65.907
    [
        b(0x3ff06daf164d8746),
        b(0xbff2b31526835582),
        b(0xbfda709953f5b8e5),
        b(0xbfe1dc27ad8b30b3),
        b(0xbfe5cd52e5ee0211),
        b(0xbff0474a14c9c252),
        b(0xbff93441d35ee076),
        b(0x3fe08fffffffd12b),
    ], // i=132 65.617
    [
        b(0x3ff05af55c07f3ed),
        b(0xbff2c06869553dc3),
        b(0xbfdadcca72feaa5b),
        b(0xbfe234a6850a5147),
        b(0xbfe6731a9d604edd),
        b(0xbff0e1f4daaad957),
        b(0xbffa5ca92f3e11c3),
        b(0x3fe0afffffff48e5),
    ], // i=133 64.537
    [
        b(0x3ff0482e3345ce53),
        b(0xbff2cdf24ac42f69),
        b(0xbfdb4b1668e7379c),
        b(0xbfe28fc8bf9e2256),
        b(0xbfe71f1051f5e46b),
        b(0xbff183c2173ed5aa),
        b(0xbffb953da2657c35),
        b(0x3fe0d000000047d6),
    ], // i=134 64.161
    [
        b(0x3ff0355964e22ff3),
        b(0xbff2dbb3dc3be91f),
        b(0xbfdbbb8d55408e0b),
        b(0xbfe2eda7a6735779),
        b(0xbfe7d17d4ab8c8e3),
        b(0xbff22d15d681aac4),
        b(0xbffcdf0460a07ee5),
        b(0x3fe0efffffffd1cb),
    ], // i=135 64.043
    [
        b(0x3ff02276b89f6e02),
        b(0xbff2e9ae3760d62a),
        b(0xbfdc2e3ff2e59306),
        b(0xbfe34e5dafdda504),
        b(0xbfe88aaed6c6efa7),
        b(0xbff2de5a85dbb599),
        b(0xbffe3b13364fa1ba),
        b(0x3fe110000000775e),
    ], // i=136 64.903
    [
        b(0x3ff00f85f524826d),
        b(0xbff2f7e27e5b41c0),
        b(0xbfdca33f9f187fc9),
        b(0xbfe3b2068fdda27c),
        b(0xbfe94af68f2bf43d),
        b(0xbff398016ae983e1),
        b(0xbfffaa9b4611c082),
        b(0x3fe13000000082ec),
    ], // i=137 64.618
    [
        b(0x3feff90dbfe1b273),
        b(0xbff30651dc2d07fb),
        b(0xbfdd1a9e613ebe54),
        b(0xbfe418bf49e69d5e),
        b(0xbfea12aa9df21479),
        b(0xbff45a83245eaf41),
        b(0xc0009773cb9a0206),
        b(0x3fe14ffffffff1bf),
    ], // i=138 65.699
    [
        b(0x3fefd2f27aa7a344),
        b(0xbff314fd85084a52),
        b(0xbfdd946ef2f29ee4),
        b(0xbfe482a643b6c4bd),
        b(0xbfeae2260a554cf6),
        b(0xbff5266035748eca),
        b(0xc00164a6e9adbc78),
        b(0x3fe16fffffff8e73),
    ], // i=139 64.983
    [
        b(0x3fefacb9a0c7f1f9),
        b(0xbff323e6b6aa34b6),
        b(0xbfde10c4c88907e6),
        b(0xbfe4efdb596a51b8),
        b(0xbfebb9c90a7f68b0),
        b(0xbff5fc219cf7457e),
        b(0xc0023da3ebad7332),
        b(0x3fe18fffffffefa1),
    ], // i=140 64.822
    [
        b(0x3fef8662b5ec66ac),
        b(0xbff3330eb8b9e115),
        b(0xbfde8fb41a113e7d),
        b(0xbfe5607ff2dfd8b2),
        b(0xbfec99f95b853e27),
        b(0xbff6dc597904e504),
        b(0xc00323327695a533),
        b(0x3fe1affffffffdfd),
    ], // i=141 64.605
    [
        b(0x3fef5fed3b239292),
        b(0xbff34276dd2e0208),
        b(0xbfdf1151eceb40d7),
        b(0xbfe5d4b71a996f44),
        b(0xbfed8322a010da43),
        b(0xbff7c7a3b8ea772c),
        b(0xc004162f93f2d7fe),
        b(0x3fe1d0000000076e),
    ], // i=142 64.87
    [
        b(0x3fef3958aecdee06),
        b(0xbff3522080b5339e),
        b(0xbfdf95b41dd8e655),
        b(0xbfe64ca5961633c6),
        b(0xbfee75b6c64d7ba6),
        b(0xbff8bea6de0f2030),
        b(0xc0051781037f109c),
        b(0x3fe1effffffff385),
    ], // i=143 65.216
    [
        b(0x3fef12a48c87c719),
        b(0xbff3620d0b246484),
        b(0xbfe00e78b5d6cfce),
        b(0xbfe6c871ffd95c1a),
        b(0xbfef722e7589c3a3),
        b(0xbff9c214cdb2ebd2),
        b(0xc00628281f5ebe8c),
        b(0x3fe20fffffff6fd7),
    ], // i=144 64.963
    [
        b(0x3feeebd04d10716b),
        b(0xbff3723defeb8854),
        b(0xbfe05390c15332ce),
        b(0xbfe74844e33f62e5),
        b(0xbff03c84c256fd27),
        b(0xbffad2abb5072b7b),
        b(0xc007492fc525c9d4),
        b(0x3fe22fffffffa3af),
    ], // i=145 64.67
    [
        b(0x3feec4db6635e82a),
        b(0xbff382b4ae8de57f),
        b(0xbfe09a2e842dac87),
        b(0xbfe7cc48da2d65fa),
        b(0xbff0c567bccd8972),
        b(0xbffbf13701381eb3),
        b(0xc0087bc1a64a3032),
        b(0x3fe250000000731a),
    ], // i=146 64.379
    [
        b(0x3fee9dc54abd0050),
        b(0xbff39372d321827b),
        b(0xbfe0e25ed438dd44),
        b(0xbfe854aaacd98fa9),
        b(0xbff154080976fdae),
        b(0xbffd1e906db3965b),
        b(0xc009c1185c2b850b),
        b(0x3fe26fffffffd2dd),
    ], // i=147 64.919
    [
        b(0x3fee768d6a3f6aa7),
        b(0xbff3a479f6d917e1),
        b(0xbfe12c2f111adae7),
        b(0xbfe8e19973f0cf06),
        b(0xbff1e8b1ee701bca),
        b(0xbffe5ba12ae6d533),
        b(0xc00b1a8df3f6e3c9),
        b(0x3fe2900000009734),
    ], // i=148 65.602
    [
        b(0x3fee4f33311af921),
        b(0xbff3b5cbc08d1f65),
        b(0xbfe177ad2b620b41),
        b(0xbfe97346bce79372),
        b(0xbff283b668ee1280),
        b(0xbfffa9631f3b6360),
        b(0xc00c898a9ed2e92d),
        b(0x3fe2b00000023be6),
    ], // i=149 64.303
    [
        b(0x3fee27b6085689c7),
        b(0xbff3c769e5500aef),
        b(0xbfe1c4e7ac1b3cc3),
        b(0xbfea09e6b104801a),
        b(0xbff3256b8403fece),
        b(0xc000847122da6093),
        b(0xc00e0fb01c9aaec2),
        b(0x3fe2d00000004ca8),
    ], // i=150 64.45
    [
        b(0x3fee001555734d6b),
        b(0xbff3d9562912adad),
        b(0xbfe213edbd060431),
        b(0xbfeaa5b03f878ac9),
        b(0xbff3ce2cb72f8163),
        b(0xc0013d9f16dc4c10),
        b(0xc00faea329e25c5a),
        b(0x3fe2f0000000b0b0),
    ], // i=151 64.97
    [
        b(0x3fedd8507a66ae67),
        b(0xbff3eb925f3e4a1c),
        b(0xbfe264cf30f9734b),
        b(0xbfeb46dd4a410de4),
        b(0xbff47e5b4bb39c98),
        b(0xc00200d5ce8c3c3b),
        b(0xc010b4226cc2dbc7),
        b(0x3fe3100000000544),
    ], // i=152 64.552
    [
        b(0x3fedb066d56827a9),
        b(0xbff3fe206b6a9169),
        b(0xbfe2b79c8d285425),
        b(0xbfebedaad61d7190),
        b(0xbff5365ecb80ae04),
        b(0xc002cebb2d96224c),
        b(0xc0119f45d94fc17e),
        b(0x3fe3300000009770),
    ], // i=153 64.377
    [
        b(0x3fed8857c0de3146),
        b(0xbff41102420e572b),
        b(0xbfe30c6712ba9a45),
        b(0xbfec9a593ec95d5f),
        b(0xbff5f6a578b54c8b),
        b(0xc003a8019331375b),
        b(0xc01299d36982ccd5),
        b(0x3fe34fffffff260d),
    ], // i=154 64.385
    [
        b(0x3fed6022932d59a5),
        b(0xbff42439e94764e5),
        b(0xbfe36340c942832d),
        b(0xbfed4d2c6eb21436),
        b(0xbff6bfa4d00a99fc),
        b(0xc0048d68eda08746),
        b(0xc013a4f93d334639),
        b(0x3fe36ffffffe695d),
    ], // i=155 64.399
    [
        b(0x3fed37c69e9de86f),
        b(0xbff437c979a1cb4a),
        b(0xbfe3bc3c89ad6790),
        b(0xbfee066c1adeb714),
        b(0xbff791da160c712b),
        b(0xc0057fbfe7fb537b),
        b(0xc014c1fc0685f65f),
        b(0x3fe38fffffff4905),
    ], // i=156 64.453
    [
        b(0x3fed0f433136c977),
        b(0xbff44bb31eeeb01e),
        b(0xbfe4176e0a017767),
        b(0xbfeec6640388cb3b),
        b(0xbff86dcaf0bdc21a),
        b(0xc0067fe535c4181d),
        b(0xc015f245c59dbd0f),
        b(0x3fe3b00000006762),
    ], // i=157 64.434
    [
        b(0x3fece6979492226e),
        b(0xbff45ff91929871b),
        b(0xbfe474e9e9ef2f32),
        b(0xbfef8d6439ce453a),
        b(0xbff954060f1b1f3e),
        b(0xc0078ec8ff8dce62),
        b(0xc017375783647c67),
        b(0x3fe3d00000014dc2),
    ], // i=158 64.663
    [
        b(0x3fecbdc30db7524c),
        b(0xbff4749dbd66b9a8),
        b(0xbfe4d4c5c02bb463),
        b(0xbff02de0b55bb9c4),
        b(0xbffa4523df3bb35d),
        b(0xc008ad6e73fe9a5e),
        b(0xc01892d6ae0c3ec3),
        b(0x3fe3efffffffdc7f),
    ], // i=159 64.674
];
// END GENERATED T_4
