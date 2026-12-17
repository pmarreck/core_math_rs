// Correctly-rounded binary64 asinpi function.
//
// Copyright (c) 2022-2025 Alexei Sibidanov and Paul Zimmermann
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
// ExNative translated these tables into Rust from src/binary64/asinpi/asinpi.c of CORE-MATH at the revision pinned in flake.nix.

//! The tables of the port of asinpi/asinpi.c.

use crate::b;

/// The table `s` of asinpi/asinpi.c.
// BEGIN GENERATED ACC_S from asinpi/asinpi.c s (tools/tables)
pub(super) const ACC_S: [u128; 63] = [
    0x0648557de8d99f7e_4e29cf6e5fed0679,
    0x0c8fb2f886ec09f3_76a17954b2b7c517,
    0x12d52092ce19f5cc_beeeae8129a786b9,
    0x1917a6bc29b42be1_d8e72d912977ee71,
    0x1f564e56a9730e34_4e08e535cadaf147,
    0x259020dd1cc27444_c002a2684781f080,
    0x2bc42889167f8ca9_8ffbbceed62c7c43,
    0x31f17078d34c156c_9732300393f33614,
    0x381704d4fc9ec5f9_43af186b79b2a0f3,
    0x3e33f2f642be355e_90887712e9dc9663,
    0x4447498ac7d9dd82_4c20ab7aa99a2183,
    0x4a5018bb567c16a2_d725d3b9ed35fbaa,
    0x504d72505d98050c_97c4afa25181e605,
    0x563e69d6ac7f73f8_408fca9cc277fc1f,
    0x5c2214c3e9167abb_4e61f79b3a36f1dc,
    0x61f78a9abaa58b46_98916152cf7eee1c,
    0x67bde50ea3b628b6_d409485edd56b172,
    0x6d744027857300ad_9b165cba0c171818,
    0x7319ba64c711785a_1439670dfe3d68e6,
    0x78ad74e01bd8ec78_362474f1a105878f,
    0x7e2e936fe26ae7ed_13e03e4889485c69,
    0x839c3cc917ff6cb4_bfd79717f2880abf,
    0x88f59aa0da591421_b892ca8361d8c84c,
    0x8e39d9cd73464364_bba4cfecbff54867,
    0x93682a66e896f544_b17821911e71c16e,
    0x987fbfe70b81a708_19cec845ac87a5c6,
    0x9d7fd1490285c9e3_e25e39549638ae68,
    0xa267992848eeb0c0_3b5167ee359a234e,
    0xa73655df1f2f489e_149f6e75993468a3,
    0xabeb49a46764fd15_1becda8089c1a94c,
    0xb085baa8e966f6da_e4cad00d5c94bcd2,
    0xb504f333f9de6484_597d89b3754abe9f,
    0xb96841bf7ffcb21a_9de1e3b22b8bf4db,
    0xbdaef913557d76f0_ac85320f528d6d5d,
    0xc1d8705ffcbb6e90_bdf0715cb8b20bd7,
    0xc5e40358a8ba05a7_43da25d99267326b,
    0xc9d1124c931fda7a_8335241be1693225,
    0xcd9f023f9c3a059e_23af31db7179a4aa,
    0xd14d3d02313c0eed_744fea20e8abef92,
    0xd4db3148750d1819_f630e8b6dac83e69,
    0xd84852c0a80ffcdb_24b9fe00663574a4,
    0xdb941a28cb71ec87_2c19b63253da43fc,
    0xdebe05637ca94cfb_4b19aa71fec3ae6d,
    0xe1c5978c05ed8691_f4e8a8372f8c5810,
    0xe4aa5909a08fa7b4_122785ae67f5515d,
    0xe76bd7a1e63b9786_125129529d48a92f,
    0xea09a68a6e49cd62_15ad45b4a1b5e823,
    0xec835e79946a3145_7e610231ac1d6181,
    0xeed89db66611e307_86f8c20fb664b01b,
    0xf1090827b43725fd_67127db35b287316,
    0xf314476247088f74_a5486bdc455d56a2,
    0xf4fa0ab6316ed2ec_163c5c7f03b718c5,
    0xf6ba073b424b19e8_2c791f59cc1ffc23,
    0xf853f7dc9186b952_c7adc6b4988891bb,
    0xf9c79d63272c4628_4504ae08d19b2980,
    0xfb14be7fbae58156_2172a361fd2a722f,
    0xfc3b27d38a5d49ab_256778ffcb5c1769,
    0xfd3aabf84528b50b_eae6bd951c1dabbe,
    0xfe1323870cfe9a3d_90cd1d959db674ef,
    0xfec46d1e89292cf0_41390efdc726e9ef,
    0xff4e6d680c41d0a9_0f668633f1ab858a,
    0xffb10f1bcb6bef1d_421e8edaaf59453e,
    0xffec4304266865d9_5657552366961732,
];
// END GENERATED ACC_S

/// The table `b` of asinpi/asinpi.c.
// BEGIN GENERATED PASIN_B from asinpi/asinpi.c b (tools/tables)
pub(super) const PASIN_B: [u64; 4] = [
    0x5ba2e8ba2e8ad9b7,
    0x0004713b13b29079,
    0x000000393331e196,
    0x0000000002f5c315,
];
// END GENERATED PASIN_B

/// The table `ch` of asinpi/asinpi.c.
// BEGIN GENERATED PASIN_CH from asinpi/asinpi.c ch (tools/tables)
pub(super) const PASIN_CH: [u128; 4] = [
    0x0002aaaaaaaaaaaa_aaaaaaaaaaaaaaa5, // +1
    0x0000001333333333_3333333333333484, // +1
    0x0000000000b6db6d_b6db6db6db6da950, // +1
    0x00000000000007c7_1c71c71c71c76217, // +1
];
// END GENERATED PASIN_CH

/// The table `ch` of asinpi/asinpi.c.
// BEGIN GENERATED ACC_CH from asinpi/asinpi.c ch (tools/tables)
pub(super) const ACC_CH: [f64; 4] = [
    b(0x404ffb77e06e54aa),
    b(0xc043b200d87cc0fe),
    b(0x40379457faf679e3),
    b(0xc01dc7d5a91dfb7e),
];
// END GENERATED ACC_CH
