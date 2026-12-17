// Correctly-rounded natural logarithm of the gamma function for binary64 value.
//
// Copyright (c) 2025 Alexei Sibidanov <sibid@uvic.ca>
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
// ExNative translated these tables into Rust from src/binary64/lgamma/lgamma.c of CORE-MATH at the revision pinned in flake.nix.

//! The center of the expansion 1 around a root of lgamma, as a triple-double.

use crate::b;

/// The center of the expansion 1 around a root of lgamma, as a triple-double.
// BEGIN GENERATED X0_1 from lgamma/lgamma.c x0 (tools/tables)
pub(super) const X0_1: [f64; 3] = [
    b(0x4003a7fc9600f86c),
    b(0x3c855f64f98af8d0),
    b(0x391c4b0cd201366a),
];
// END GENERATED X0_1

/// The double-double coefficients of the expansion 1 around a root of lgamma.
// BEGIN GENERATED ROOT_C_1 from lgamma/lgamma.c c (tools/tables)
pub(super) const ROOT_C_1: [[f64; 2]; 26] = [
    [b(0x3ff83fe966af535f), b(0xbc8775909a36a68c)],
    [b(0x3fe36eebb002f55d), b(0xbc88d4b2124a39f8)],
    [b(0x3f9694a6058a7858), b(0xbc21d8c8b9b4d80e)],
    [b(0x3f91718d7ca09e5b), b(0x3c383195b07fd250)],
    [b(0x3f57339fe04b2764), b(0xbbf48648f4a4bf9e)],
    [b(0x3f48d32f682aa0bd), b(0xbbd90953dadfba01)],
    [b(0x3f1809f04ee6e0fa), b(0xbbb6100a3d177e7c)],
    [b(0x3f048eaa81657361), b(0x3b942b86f83f623d)],
    [b(0x3ed9297adb2def5a), b(0xbb60c295492288fd)],
    [b(0x3ec286fb8cbaebb5), b(0xbb2ebf1f6a584b62)],
    [b(0x3e9a92e0a5de4bc9), b(0xbb3688db240a9a82)],
    [b(0x3e81a9d4d8c6284e), b(0x3b108624c7186639)],
    [b(0x3e5c4cd2594e91c9), b(0x3aea225e59cfef5d)],
    [b(0x3e418737ec8e68aa), b(0x3ad6421ab9e4c553)],
    [b(0x3e1e6028795be5c1), b(0xbabb4bd2f36bb0dd)],
    [b(0x3e01eacaeb800afd), b(0xba8cedc75cbd8cc4)],
    [b(0x3de06bce9e1f6b90), b(0xba80fb524fda64eb)],
    [b(0x3dc2bb110a516b79), b(0x3a52d7a224941f92)],
    [b(0x3da1e0024589b848), b(0x3a31a84fa416703d)],
    [b(0x3d83ec6ebb4ba730), b(0xba1eb9cd73c631d9)],
    [b(0x3d63936af34a0150), b(0xba083b442df73674)],
    [b(0x3d457d4ece262198), b(0x39e20b160178fca3)],
    [b(0x3d25b530d802ffff), b(0x3978bb2ee582dbd1)],
    [b(0x3d07c323d20053d0), b(0xb9832d5dd28cac13)],
    [b(0x3ce6131339e2b76a), b(0x3974422b26549563)],
    [b(0x3cbb4f6aaa0d8886), b(0x395796e66ee63a34)],
];
// END GENERATED ROOT_C_1

/// The center of the expansion 2 around a root of lgamma, as a triple-double.
// BEGIN GENERATED X0_2 from lgamma/lgamma.c x0 (tools/tables)
pub(super) const X0_2: [f64; 3] = [
    b(0x4005fb410a1bd901),
    b(0xbc9a19a96d2e6f85),
    b(0xb93140b4ff4b7d60),
];
// END GENERATED X0_2

/// The double-double coefficients of the expansion 2 around a root of lgamma.
// BEGIN GENERATED ROOT_C_2 from lgamma/lgamma.c c (tools/tables)
pub(super) const ROOT_C_2: [[f64; 2]; 27] = [
    [b(0xbffea12da904b18c), b(0xbc9220130f99b2cb)],
    [b(0x3fe3267f3c265a52), b(0xbc81c630ff19db83)],
    [b(0xbfb4185ac30c8bf2), b(0x3c4f161263693e12)],
    [b(0x3f8f504accc9f19b), b(0xbc1eacc0226c7208)],
    [b(0xbf68588458207eac), b(0x3c04b51668f3dff4)],
    [b(0x3f44373f7cc709b3), b(0xbbd2474e20e777ae)],
    [b(0xbf212239bdd6c013), b(0x3ba46df69aa3032c)],
    [b(0x3efdba65e27421c4), b(0x3b836bfe12004625)],
    [b(0xbeda2d2504d7e987), b(0x3b4a6b6dfe9fa6f4)],
    [b(0x3eb7581739ee6087), b(0xbb223100aff1ab78)],
    [b(0xbe9506c65fad6188), b(0xbb217d1749eb738f)],
    [b(0x3e7318ef724f7814), b(0xbad6517edf27abc2)],
    [b(0xbe517767260d9825), b(0xbad03e683dfe1d87)],
    [b(0x3e3011e34454ade3), b(0xbad2a844fd6e7622)],
    [b(0xbe0db8b9e6b1e0e1), b(0xbaaf73094d7d4e40)],
    [b(0x3deb9bab1fca3210), b(0xba789b7151db3448)],
    [b(0xbdc9bed46f4d0aa2), b(0xba51af984f4b8e40)],
    [b(0x3da81780d4242119), b(0xba47576147eed5dc)],
    [b(0xbd869d3ce15a3f87), b(0x3a29823fc1b6be9e)],
    [b(0x3d65494a34ce8470), b(0xba00ec96907a37b4)],
    [b(0xbd44160eccd5982e), b(0x39d2b4a92d7b0c76)],
    [b(0x3d22fe0a640fb1a0), b(0xb95b1f41cf9689ed)],
    [b(0xbd01ff8659402df5), b(0x397511b4097b0fcc)],
    [b(0x3ce1357a3e9e1cf1), b(0xb95bda0e37acdd97)],
    [b(0xbcc0b145c5c5b9ab), b(0xb96b52b4002dbc0c)],
    [b(0x3c9dc1888c7036ca), b(0x3922a69b093c9a8b)],
    [b(0xbc7060b52b5d6f68), b(0x391d17de397a2b10)],
];
// END GENERATED ROOT_C_2

/// The center of the expansion 3 around a root of lgamma, as a triple-double.
// BEGIN GENERATED X0_3 from lgamma/lgamma.c x0 (tools/tables)
pub(super) const X0_3: [f64; 3] = [
    b(0x4009260dbc9e59af),
    b(0x3caf717cd335a7b3),
    b(0x394d32a2a65bfd63),
];
// END GENERATED X0_3

/// The double-double coefficients of the expansion 3 around a root of lgamma.
// BEGIN GENERATED ROOT_C_3 from lgamma/lgamma.c c (tools/tables)
pub(super) const ROOT_C_3: [[f64; 2]; 20] = [
    [b(0x401f20a65f2fac55), b(0xbca1d258e4b0beb5)],
    [b(0x3fd9d4d2977150ef), b(0x3c7a04089578ae88)],
    [b(0x3f9c1137124d5c5b), b(0x3c2d6c922d2512d6)],
    [b(0x3f6267203d776b0e), b(0xbc0aa6081d790e05)],
    [b(0x3f299a6337da39dd), b(0x3bb49aeda9400147)],
    [b(0x3ef293c3f78d3bdb), b(0x3b6ee59e48e8b181)],
    [b(0x3ebbb97aa0b71e45), b(0xbb1592602ea73795)],
    [b(0x3e851ea3345f5349), b(0x3b0ef9552f50f84e)],
    [b(0x3e5057f65c64b210), b(0xbaf36ca6c4396475)],
    [b(0x3e199c8650e3a4f9), b(0x3ab7d3b9d2266a10)],
    [b(0x3de44520c3a4f841), b(0x3a68c284070d32df)],
    [b(0x3db02d221961d8b5), b(0xba50d56a1938ace2)],
    [b(0x3d79ffcd97899d22), b(0xba0d6040c8c03da8)],
    [b(0x3d450494b6c20faa), b(0xb9e644c84757ab17)],
    [b(0x3d1113fe94711cb9), b(0xb9bf7b0588af7045)],
    [b(0x3cdbe09d37bab523), b(0x3950f8dbcb173a93)],
    [b(0x3ca6d6b80656d502), b(0xb919e5c21b32eb00)],
    [b(0x3c72ca70c7ef211e), b(0x3906511b75c60833)],
    [b(0x3c3f9264b4df26e4), b(0xb86aefcabcc01fd2)],
    [b(0x3c09262efb579250), b(0xb8a1196c645b5736)],
];
// END GENERATED ROOT_C_3

/// The center of the expansion 4 around a root of lgamma, as a triple-double.
// BEGIN GENERATED X0_4 from lgamma/lgamma.c x0 (tools/tables)
pub(super) const X0_4: [f64; 3] = [
    b(0x400fa471547c2fe5),
    b(0x3c770d4561291237),
    b(0xb909e6fadbbc171a),
];
// END GENERATED X0_4

/// The double-double coefficients of the expansion 4 around a root of lgamma.
// BEGIN GENERATED ROOT_C_4 from lgamma/lgamma.c c (tools/tables)
pub(super) const ROOT_C_4: [[f64; 2]; 20] = [
    [b(0xc034b99d966c5647), b(0x3cd9cba2450b0003)],
    [b(0x3fef76deae0436be), b(0xbc85af99a1af2d4b)],
    [b(0xbfad25359d4b2f38), b(0x3c310c02bb27b3e8)],
    [b(0x3f6e8f829f141aa5), b(0x3be4b3ff24054d7d)],
    [b(0xbf3116f7806d26d3), b(0xbbba2efbebc9bc45)],
    [b(0x3ef3e8f3ab9fc1f4), b(0x3b9e3a4940cdb9f6)],
    [b(0xbeb7dbbe062ffd9e), b(0xbb52986222077472)],
    [b(0x3e7d2f76de7bd027), b(0xbb16c0ccf4d8669c)],
    [b(0xbe42225fe4f84932), b(0x3ada38a5afc8eeba)],
    [b(0x3e06d12ae1936ba4), b(0xba9de21fabe64230)],
    [b(0xbdccffc2a8f6492d), b(0x3a464881462031d6)],
    [b(0x3d9294e1bdd838bc), b(0x3a3dcbb67f373f7d)],
    [b(0xbd57fab625b2f2ff), b(0xb9be8527e1dc6098)],
    [b(0x3d1f211abe57d760), b(0x399d65f8610deeee)],
    [b(0xbce44f2a05f33c9d), b(0x3953fb27bfc54f94)],
    [b(0x3caa9e4622460be6), b(0x3942f5912b9785c0)],
    [b(0xbc7182776b50f5cf), b(0xb91d30d2e8d300a5)],
    [b(0x3c3722b65d64ddc0), b(0xb8d0ee84a196d89c)],
    [b(0xbbff31305b4f263e), b(0x38940fbdbf9d128a)],
    [b(0x3bc3db9842b31607), b(0x385ee1ac155bab3a)],
];
// END GENERATED ROOT_C_4

/// The center of the expansion 5 around a root of lgamma, as a triple-double.
// BEGIN GENERATED X0_5 from lgamma/lgamma.c x0 (tools/tables)
pub(super) const X0_5: [f64; 3] = [
    b(0x4010284e78599581),
    b(0xbcae78c1e9e43cfe),
    b(0x3932ac17bfd6be92),
];
// END GENERATED X0_5

/// The double-double coefficients of the expansion 5 around a root of lgamma.
// BEGIN GENERATED ROOT_C_5 from lgamma/lgamma.c c (tools/tables)
pub(super) const ROOT_C_5: [[f64; 2]; 24] = [
    [b(0x403aca5cf4921642), b(0x3cca46a2e0d8fdfd)],
    [b(0x40044415cd813f8e), b(0x3c7afdc2672876f4)],
    [b(0x3fd559b11b2a9c7c), b(0x3c617b8ada982c18)],
    [b(0x3fa96d18e21aebdb), b(0xbc1c2f2da6bea629)],
    [b(0x3f80261eb5732e40), b(0x3c23910ed6591782)],
    [b(0x3f555e3dbf99eb3d), b(0xbbfe2d04c05513dc)],
    [b(0x3f2d14fe49c4e437), b(0xbbcd3009aa4e3bb9)],
    [b(0x3f0433dce282da6e), b(0xbb96a33c9bb3cb85)],
    [b(0x3edc8399c7588ccf), b(0x3b66b47c3c6f3b7a)],
    [b(0x3eb45fbe666d9415), b(0x3b49aaef873df6f7)],
    [b(0x3e8d68d794caf0cf), b(0xbaf62f893b4b1c92)],
    [b(0x3e656729dc75d1c6), b(0xbb09e28ba9f5e686)],
    [b(0x3e3f5ec3352af509), b(0x3ad63d11f1c09f18)],
    [b(0x3e17205756353fb8), b(0xbaae4315fc28841b)],
    [b(0x3df122e7755f935b), b(0x3a5e94449e4ce532)],
    [b(0x3dc982503f30184c), b(0x3a6db16eb0f7f6e4)],
    [b(0x3da30f8c448c65bc), b(0xba0ba5e1bf8c5346)],
    [b(0x3d7c957f8be0461c), b(0x3a078aa87d33801b)],
    [b(0x3d557fe1f7e3454f), b(0xb9f61a8ccec45dca)],
    [b(0x3d3035fcc6efbe53), b(0x39d454e6ac634253)],
    [b(0x3d087856bbe691ed), b(0xb9692c14fb552740)],
    [b(0x3ce2b877971688d2), b(0x397c72aa6bdd8e43)],
    [b(0x3cbe30abef69866b), b(0x3944e95354428576)],
    [b(0x3c93f5a80dfa357e), b(0x393dc7c678b87e2e)],
];
// END GENERATED ROOT_C_5

/// The center of the expansion 6 around a root of lgamma, as a triple-double.
// BEGIN GENERATED X0_6 from lgamma/lgamma.c x0 (tools/tables)
pub(super) const X0_6: [f64; 3] = [
    b(0x4013f7577a6eeafd),
    b(0xbca5de5eab7f12cf),
    b(0x3914075f5e0494a2),
];
// END GENERATED X0_6

/// The double-double coefficients of the expansion 6 around a root of lgamma.
// BEGIN GENERATED ROOT_C_6 from lgamma/lgamma.c c (tools/tables)
pub(super) const ROOT_C_6: [[f64; 2]; 19] = [
    [b(0xc05d224a3ef9e41f), b(0xbcf9be272a13bcb6)],
    [b(0x401b533c678a3956), b(0xbca37da6a2b62e3c)],
    [b(0xbfe0d3f7fee65d34), b(0x3c8e68bf720db9be)],
    [b(0x3fa752a6f5ac2726), b(0xbc116f2fc46d2a34)],
    [b(0xbf713d5d163bd3f7), b(0xbc1813df737e6e21)],
    [b(0x3f3a8c5c53458ca5), b(0x3bd02a507fa1273d)],
    [b(0xbf05068b3ed69409), b(0xbb78fc69d833eb31)],
    [b(0x3ed0ffa575ea7fe3), b(0x3b4ab6c92ac78cc4)],
    [b(0xbe9bec12dd78a230), b(0x3b381392cb5ee3a0)],
    [b(0x3e67382570f0b3c5), b(0x3b06c165015a71c3)],
    [b(0xbe3380ebf6161cce), b(0xbacefc3933cb1d2c)],
    [b(0x3e0084de43d1a947), b(0xbaa1fca46f4984d6)],
    [b(0xbdcc2d90dead7a34), b(0x3a6b9c200207dd00)],
    [b(0x3d982d0afe1a76a0), b(0xba2958789fbe4df9)],
    [b(0xbd64d93cbb2d04c5), b(0xba0411bc9bf3a7cc)],
    [b(0x3d320ea504f0c629), b(0xb9b1c1a63ab9dadd)],
    [b(0xbcff6cb7ebb79bc2), b(0x395f2f3b682d06fe)],
    [b(0x3ccbe565af661ea4), b(0x393b54b6ecaea8d5)],
    [b(0xbc978510a36bad6c), b(0xb926935e8745afe8)],
];
// END GENERATED ROOT_C_6

/// The center of the expansion 7 around a root of lgamma, as a triple-double.
// BEGIN GENERATED X0_7 from lgamma/lgamma.c x0 (tools/tables)
pub(super) const X0_7: [f64; 3] = [
    b(0x4014086a57f0b6d9),
    b(0x3c895262b72ca9ca),
    b(0x392bd98d5e0861aa),
];
// END GENERATED X0_7

/// The double-double coefficients of the expansion 7 around a root of lgamma.
// BEGIN GENERATED ROOT_C_7 from lgamma/lgamma.c c (tools/tables)
pub(super) const ROOT_C_7: [[f64; 2]; 19] = [
    [b(0x405ed72e0829ae02), b(0xbcdfdc1859ae9c53)],
    [b(0x401cecc32ec22f9b), b(0x3cab6ecc779b86fc)],
    [b(0x3fe253d8563f7264), b(0xbc85cd273fbd9f05)],
    [b(0x3faa225df2da6e63), b(0xbc4fe9d0b1b4c660)],
    [b(0x3f73e01773762671), b(0xbc1f0e1184c71c78)],
    [b(0x3f3f7d8d5bdcb186), b(0xbbdd3eb6b34618fb)],
    [b(0x3f09a8d00c77a92c), b(0xbb9107ec223e7938)],
    [b(0x3ed557fd8c490b43), b(0x3b7d8ff4f1780ac1)],
    [b(0x3ea209221a624132), b(0xbb4990b9a98394af)],
    [b(0x3e6edc98d3bbeedf), b(0x3b058dea3f0bc5b9)],
    [b(0x3e3aabd28e6c9a81), b(0xbadda694af0e0ff0)],
    [b(0x3e073de2dd1cfd61), b(0x3aa4f223cad85a45)],
    [b(0x3dd4651832f82e2e), b(0x3a398ad9bf65ef61)],
    [b(0x3da200d84be7e1fc), b(0xba25a13d3eb64f54)],
    [b(0x3d6ff278dbfe5630), b(0x39b7119b25262c2d)],
    [b(0x3d3c77e7644c5411), b(0x39cc21cc9e02459c)],
    [b(0x3d097c73d128923a), b(0xb99155bb925610d9)],
    [b(0x3cd74798cd59653b), b(0xb9790790da400208)],
    [b(0x3ca436d37cbd1ac2), b(0x39434f1a6c134053)],
];
// END GENERATED ROOT_C_7

/// The center of the expansion 8 around a root of lgamma, as a triple-double.
// BEGIN GENERATED X0_8 from lgamma/lgamma.c x0 (tools/tables)
pub(super) const X0_8: [f64; 3] = [
    b(0x4017fe92f591f40d),
    b(0x3cb7dd4ed62cbd32),
    b(0xb932071c071a2146),
];
// END GENERATED X0_8

/// The double-double coefficients of the expansion 8 around a root of lgamma.
// BEGIN GENERATED ROOT_C_8 from lgamma/lgamma.c c (tools/tables)
pub(super) const ROOT_C_8: [[f64; 2]; 24] = [
    [b(0xc08661f6a43a5e12), b(0xbd20c437b83bc0dd)],
    [b(0x404f79dcb794f26f), b(0xbcbada8018ade6ef)],
    [b(0xc01d6e8088a19ffe), b(0xbca2c08708631269)],
    [b(0x3feef5d308dbfc97), b(0x3c587cd5c0d349fa)],
    [b(0xbfc15ea6b0ab529e), b(0x3bd4ac7004538519)],
    [b(0x3f944d54e9fe2397), b(0x3c1f1ca84e1a96c0)],
    [b(0xbf68684e40cebb3d), b(0xbbf19803482caec7)],
    [b(0x3f3df44c1d81c723), b(0xbbc0ed2e1ad825e8)],
    [b(0xbf12ac3053f4ee18), b(0xbbbfe50dd710dd6b)],
    [b(0x3ee79226ae04a847), b(0xbb4379839e0000d6)],
    [b(0xbebe0dffb5f77ccb), b(0x3b5a4015df3482b4)],
    [b(0x3e935217890708e7), b(0x3b12875bd051d55e)],
    [b(0xbe6903aa9af5cf03), b(0xbaca619f5e70dc34)],
    [b(0x3e404a103323cd6a), b(0x3aca260aa452be23)],
    [b(0xbe1552efc1ecd295), b(0xbab88a83f178c250)],
    [b(0x3dec0a12b600b141), b(0xba6c3732154b52ac)],
    [b(0xbdc281ce75ae916f), b(0xba6a96d8e0798081)],
    [b(0x3d988411a65d3af4), b(0xba30e8c83eb281a9)],
    [b(0xbd7049e79a4b5baa), b(0xba164caa9cfd44a2)],
    [b(0x3d45b0f16f419f7b), b(0x39974e160750d876)],
    [b(0xbd1ce70ccad93bc1), b(0x39b1b340ff57e754)],
    [b(0x3cf3a7c53f75547f), b(0xb9988a8d5ad25f3f)],
    [b(0xbccc41c8d3e4c2c9), b(0x396e4dd9e959c88b)],
    [b(0x3c9f82da393ec32a), b(0xb8c65c64b7f7e325)],
];
// END GENERATED ROOT_C_8

/// The center of the expansion 9 around a root of lgamma, as a triple-double.
// BEGIN GENERATED X0_9 from lgamma/lgamma.c x0 (tools/tables)
pub(super) const X0_9: [f64; 3] = [
    b(0x4018016b25897c8d),
    b(0xbc927e0f49a4ba72),
    b(0x39172e1ab15a4d03),
];
// END GENERATED X0_9

/// The double-double coefficients of the expansion 9 around a root of lgamma.
// BEGIN GENERATED ROOT_C_9 from lgamma/lgamma.c c (tools/tables)
pub(super) const ROOT_C_9: [[f64; 2]; 24] = [
    [b(0x40869de49e3af2aa), b(0x3d0954b690943afc)],
    [b(0x404fce23484cfd10), b(0x3ce8266e7580f08c)],
    [b(0x401de503a3c37c40), b(0x3ca9fa7459d62427)],
    [b(0x3fef9c7b52558abb), b(0x3c8b6896749474c1)],
    [b(0x3fc1d3d50714416a), b(0x3c556020c7693337)],
    [b(0x3f94f21e2fb9e060), b(0x3c39e1cfc6a7c130)],
    [b(0x3f69500994cd8a9e), b(0xbc0ce1777b097bd6)],
    [b(0x3f3f3a2c23c19d79), b(0xbb9972494ba4cd4d)],
    [b(0x3f139152652eb3aa), b(0x3ba8f85c4250ca80)],
    [b(0x3ee8d45f8be891de), b(0x3b841e12761b265a)],
    [b(0x3ebfd3214a702b29), b(0xbb5140076f8887f9)],
    [b(0x3e9490b476815d46), b(0xbae3c92eb9376d39)],
    [b(0x3e6ac3b965280088), b(0xbad468539ffe88b5)],
    [b(0x3e41851c43c40d43), b(0xbad6918e4fb64554)],
    [b(0x3e170dfb529f2c5a), b(0xbabb5dfdc2a8890d)],
    [b(0x3dee791ef4ef8602), b(0x3a5b20188eabd9e6)],
    [b(0x3dc437e60f850abe), b(0x3a6b5786abafa12e)],
    [b(0x3d9aec29bcf6c8c1), b(0x3a3774aed905f5cf)],
    [b(0x3d71fb22834000f1), b(0x3a0705349812bcba)],
    [b(0x3d4811ce4ec7b869), b(0x39c8be5e35bce704)],
    [b(0x3d201e72b00fd763), b(0x39cc8c867f1090e3)],
    [b(0x3cf60a0a9eee14d8), b(0x395ed307bf965e72)],
    [b(0x3ccfdce60428ba59), b(0x395268eaf9e15016)],
    [b(0x3ca1dcf4e3ac0033), b(0x393bdbdd62565840)],
];
// END GENERATED ROOT_C_9
