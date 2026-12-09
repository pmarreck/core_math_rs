// Correctly-rounded sine function for binary64 value.
//
// Copyright (c) 2026 Paul Zimmermann and Alexei Sibidanov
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
// ExNative translated these tables into Rust from src/binary64/sin/sin.c of CORE-MATH at the pinned revision 4531625f19bbc37c122cb3a6d3084c00db98a70a.
// Source map: `PS` is `PS` (lines 158-164), `PC` is `PC` (lines 171-177), `S1U` is `S1u` (lines 618-652), `S2U` is `S2u` (lines 657-722) and `C2U` is `C2u` (lines 732-797) of sin.c; the C writes each entry `U128(low, high)`, here the 128-bit value.

//! The tables of the accurate path of `cr_sin`, in fixed point with 128 fractional bits.

/// The degree-7 polynomial approximating sin(2 pi/8 x) for 0 <= x < 2^-11: coefficients of degree 1, 3, 5 are
/// `PS[i]/2^128`, that of degree 7 `PS[3]/2^64`; the signs of degrees 3 and 7 are implicit.
// BEGIN GENERATED PS from sin/sin.c PS (tools/tables)
pub(super) const PS: [u128; 4] = [
    // little-endian format
    0xc90fdaa22168c234_c4c6628b80dbed80, // degree 1
    0x14abbce625be52be_abb8e5506ca45b03, // degree 3, implicit - sign
    0x00a335e33bad570e_044c54995bb97635, // degree 5
    0x0000000000000000_000265a5999d06c4, // degree 7, implicit - sign
];
// END GENERATED PS

/// The degree-8 polynomial approximating cos(2 pi/8 x) for 0 <= x < 2^-11: coefficients are `PC[i]/2^128`, except
/// degree 8, `PC[4]/2^64`; the signs of degrees 2 and 6 are implicit.
// BEGIN GENERATED PC from sin/sin.c PC (tools/tables)
pub(super) const PC: [u128; 5] = [
    0xffffffffffffffff_ffffffffffffffff, // degree 0
    0x4ef4f326f9177969_2b71366cbcf0b096, // degree 2, implicit - sign
    0x040f07c206d6b0ec_d4c9076e3db78fed, // degree 4
    0x00155d3c7e3cbef9_eec6962368fb7c41, // degree 6, implicit - sign
    0x0000000000000000_00003c3e845b5510, // degree 8
];
// END GENERATED PC

/// `S1U[i]/2^128` approximates sin(pi i/2^6) for 0 <= i <= 32 (the last entry is capped to 2^128 - 1).
// BEGIN GENERATED S1U from sin/sin.c S1u (tools/tables)
pub(super) const S1U: [u128; 33] = [
    0x0000000000000000_0000000000000000,
    0x0c8fb2f886ec09f3_76a17954b2b7c517,
    0x1917a6bc29b42be1_d8e72d912977ee71,
    0x259020dd1cc27444_c002a2684781f080,
    0x31f17078d34c156c_9732300393f33614,
    0x3e33f2f642be355e_90887712e9dc9663,
    0x4a5018bb567c16a2_d725d3b9ed35fbaa,
    0x563e69d6ac7f73f8_408fca9cc277fc1f,
    0x61f78a9abaa58b46_98916152cf7eee1c,
    0x6d744027857300ad_9b165cba0c171818,
    0x78ad74e01bd8ec78_362474f1a105878f,
    0x839c3cc917ff6cb4_bfd79717f2880abf,
    0x8e39d9cd73464364_bba4cfecbff54867,
    0x987fbfe70b81a708_19cec845ac87a5c6,
    0xa267992848eeb0c0_3b5167ee359a234e,
    0xabeb49a46764fd15_1becda8089c1a94c,
    0xb504f333f9de6484_597d89b3754abe9f,
    0xbdaef913557d76f0_ac85320f528d6d5d,
    0xc5e40358a8ba05a7_43da25d99267326b,
    0xcd9f023f9c3a059e_23af31db7179a4aa,
    0xd4db3148750d1819_f630e8b6dac83e69,
    0xdb941a28cb71ec87_2c19b63253da43fc,
    0xe1c5978c05ed8691_f4e8a8372f8c5810,
    0xe76bd7a1e63b9786_125129529d48a92f,
    0xec835e79946a3145_7e610231ac1d6181,
    0xf1090827b43725fd_67127db35b287316,
    0xf4fa0ab6316ed2ec_163c5c7f03b718c5,
    0xf853f7dc9186b952_c7adc6b4988891bb,
    0xfb14be7fbae58156_2172a361fd2a722f,
    0xfd3aabf84528b50b_eae6bd951c1dabbe,
    0xfec46d1e89292cf0_41390efdc726e9ef,
    0xffb10f1bcb6bef1d_421e8edaaf59453e,
    0xffffffffffffffff_ffffffffffffffff,
];
// END GENERATED S1U

/// `S2U[i]/2^128` approximates sin(pi i/2^12) for 0 <= i < 64.
// BEGIN GENERATED S2U from sin/sin.c S2u (tools/tables)
pub(super) const S2U: [u128; 64] = [
    0x0000000000000000_0000000000000000,
    0x003243f655d966c0_c3b0abf2b35a62f8,
    0x006487eabb991cb6_11ad1d7b5620834a,
    0x0096cbdb41258434_c4a32c4560d01e70,
    0x00c90fc5f66525d2_57480f7956b64707,
    0x00fb53a8eb3ec385_328421cf8014d698,
    0x012d97822f996bc4_f96857b5aa8f6208,
    0x015fdb4fd35c8caa_d230a30592f25049,
    0x01921f0fe6700711_ab967fe6b7a9b037,
    0x01c462c078bc41b6_7db6e69ab68f0d10,
    0x01f6a65f9a2a3c58_85cede1f0314607b,
    0x0228e9eb5aa3a2d9_7c11ebc1b33cafb5,
    0x025b2d61ca12e05d_c2dd9c015a46e767,
    0x028d70c0f863326c_8e8d6151676ae94d,
    0x02bfb406f580bc10_053205a54588f0ab,
    0x02f1f731d15898f5_556febf4862da970,
    0x03243a3f9bd8f08c_c3c75f41b6ce7aa8,
    0x03567d2e64f10929_ad8a2d0c1a9e3a8c,
    0x0388bffc3c915b22_80c1c97a65cf2291,
    0x03bb02a732aba3f0_a8493bf9c07f7765,
    0x03ed452d5732f950_6b5e1380c7e6bddb,
    0x041f878cba1bdc60_bfeba221fb9d05be,
    0x0451c9c36b5c4cc3_0ed3c01c030008bb,
    0x04840bcf7aebdbba_e97857207bc589da,
    0x04b64daef8c3bf4d_afc8f71b8eb233ee,
    0x04e88f5ff4dee562_2617b65f5a2a8f5a,
    0x051ad0e07f3a06df_f9f89fb65be2a455,
    0x054d122ea7d3bacf_356ef187634a531d,
    0x057f53487eac8977_9fab71e43d71e2b7,
    0x05b1942c13c6ff80_0a9f1c1238fd05d5,
    0x05e3d4d77727c10d_8ca56cd8d54b97f0,
    0x06161548b8d59ce2_a58993a76b3f4ffe,
    0x0648557de8d99f7e_4e29cf6e5fed0679,
    0x067a9575173f263a_f1fc3edb7a0f1757,
    0x06acd52c5413f26d_51b86c83422cbab4,
    0x06df14a1af683c83_4e68e062eb177e2d,
    0x071153d3394ec722_9c28010f1c93a252,
    0x074392bf01dcf247_5bcb8fd41cb1096f,
    0x0775d163192ace62_9ac20c033d7f5cc3,
    0x07a80fbd8f532f78_b8654aa824578975,
    0x07da4dcc7473c03f_b00590e675e4e556,
    0x080c8b8dd8ad153d_46f0804dae5f13ba,
    0x083ec8ffcc22bfe5_1db725856ff8c284,
    0x087106205efb61b6_a3f67ad05a5be69e,
    0x08a342eda160bf5a_ede5b1068d174bea,
    0x08d57f65a37fd3c2_6aed92d34c17df54,
    0x0907bb867588e342_7c8c5732d89e910b,
    0x0939f74e27af8eb2_ecc93966728e412d,
    0x096c32baca2ae68b_437b2dd49d5fca3c,
    0x099e6dca6d357dff_f9a60c93317892c4,
    0x09d0a87b210d7e1f_8a318ba775fd7b04,
    0x0a02e2caf5f4b8ef_5f3d645e787b94f2,
    0x0a351cb7fc30bc88_9b56007d16d4ad5a,
    0x0a675640440ae634_bdcd0d6bb4b9cd3e,
    0x0a998f61ddd0758a_217954ed6093c44c,
    0x0acbc81ad9d29f88_55213c653bfb79b7,
    0x0afe00694866a1b4_4cd34d2751c2e1da,
    0x0b30384b39e5d534_6b7029d39efd7682,
    0x0b626fbebeadc1ec_63a95642f565102f,
    0x0b94a6c1e7203198_efb8391d83d6da18,
    0x0bc6dd52c3a342eb_5f10bfca3d646401,
    0x0bf9136f64a17ca4_f9530f050886d756,
    0x0c2b4915da89e0b2_35bfac0f965612e2,
    0x0c5d7e4435cfff45_c6718c1dfd2aa612,
];
// END GENERATED S2U

/// `C2U[i]/2^128` approximates cos(pi i/2^12) for 0 <= i < 64.
// BEGIN GENERATED C2U from sin/sin.c C2u (tools/tables)
pub(super) const C2U: [u128; 64] = [
    0xffffffffffffffff_ffffffffffffffff,
    0xfffffb10b0d19f76_491a703231e0a12e,
    0xffffec42c3773235_ec9e2e75cb525f2c,
    0xffffd3963882d553_6276b75b91de105e,
    0xffffb10b10e80e95_3031437d7eccb9df,
    0xffff84a14dfbcc6a_858425d8b397dee6,
    0xffff4e58f17465de_177338053fd93920,
    0xffff0e31fd699a85_3a11d60588d8b96e,
    0xfffec42c7454926b_38e310779edfec68,
    0xfffe7048590fddf8_edd8e1034213f22b,
    0xfffe1285aed775d8_96f351efc65556cf,
    0xfffdaae47948bad5_ea80aedd6a19710f,
    0xfffd3964bc6275ba_69fff9ae0dedb047,
    0xfffcbe067c84d725_f3a703b987eca44a,
    0xfffc38c9be717763_928db07a0e70ba36,
    0xfffba9ae874b563a_8d800bed6653dcba,
    0xfffb10b4dc96dabb_b47903f7a19f8ee2,
    0xfffa6ddcc439d30a_ecc7b9244a48eb19,
    0xfff9c126447b7424_fbe18032d0016082,
    0xfff90a91640459a1_90e2d2eaf6da4d1e,
    0xfff84a1e29de8571_8cc193c5d508e13f,
    0xfff77fcc9d755f99_89332d07a713477e,
    0xfff6ab9cc695b5e8_9e4938f661aa140c,
    0xfff5cd8ead6dbbab_66c785e86dfbb75f,
    0xfff4e5a25a8d095b_43366df666fd54ff,
    0xfff3f3d7d6e49c49_dbb49f29fa872a83,
    0xfff2f82f2bc6d648_e08b96133ecce0bd,
    0xfff1f2a862e77d4e_098a31bcda3def20,
    0xfff0e343865bbb13_5428ed0647c9e5d1,
    0xffefca00a09a1cb3_807b6e7a4a723dae,
    0xffeea6dfbc7a9242_ccf344c647917821,
    0xffed79e0e5366e63_f0f7cb05bde024f1,
    0xffec4304266865d9_5657552366961732,
    0xffeb02498c0c8f12_9195e99fbca2f10a,
    0xffe9b7b1228061b6_191df31aaa6f7f45,
    0xffe8633af682b627_3b57790bf77b6b2d,
    0xffe704e71533c508_53aa9423bb0adc21,
    0xffe59cb58c1526b9_3e71f7d99688082a,
    0xffe42aa66909d2d2_0be28fbec7cfb8a6,
    0xffe2aeb9ba561f99_f1ed54343fe7be24,
    0xffe128ef8e9fc17a_7d209f32d42d864e,
    0xffdf9947f4edca6f_008e6ee05573d420,
    0xffddffc2fca8a970_44bd28b8d85b530a,
    0xffdc5c60b59a29dc_75a8951fc304b914,
    0xffdaaf212fed72db_4fd8f038449ec436,
    0xffd8f8047c2f06be_8c9611f0b1d8f023,
    0xffd7370aab4cc25e_8d3cd437dc7fa9d2,
    0xffd56c33ce95dc73_45bd035edb0a65f5,
    0xffd3977ff7bae4e9_664649b4d541b9c5,
    0xffd1b8ef38cdc433_c42aac754bedcfde,
    0xffcfd081a441ba99_01fd552bf146b4a6,
    0xffcdde374ceb5f7d_76f487bb853a6989,
    0xffcbe2104600a0a9_5595ca3f421ae09c,
    0xffc9dc0ca318c18b_11b369083a7a62e5,
    0xffc7cc2c782c5a76_05c2a6019679e41f,
    0xffc5b26fd99557dd_579207cfe424dcb7,
    0xffc38ed6dc0ef98b_1c676208aa3be545,
    0xffc1616194b5d1d3_bc8d54e81d94f831,
    0xffbf2a101907c4c5_965827f33d906c7c,
    0xffbce8e27ee40754_e0aa07fcb29eef39,
    0xffba9dd8dc8b1e83_ccfed60a91097c48,
    0xffb848f3489ede86_e907d9a298ab1feb,
    0xffb5ea31da2269e5_bfdfce09aea7ac02,
    0xffb38194a87a3097_badfe70a1ef51116,
];
// END GENERATED C2U
