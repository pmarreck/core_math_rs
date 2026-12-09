// Correctly-rounded power function for two binary64 values.
//
// Copyright (c) 2022, 2023 CERN and Inria
// Authors: Tom Hubrecht and Paul Zimmermann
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
// ExNative translated these tables into Rust from src/binary64/pow/dint.h of CORE-MATH at the pinned revision 4531625f19bbc37c122cb3a6d3084c00db98a70a.
// Source map: `M_ONE`, `LOG2`, `LOG2_INV` and `ZERO` are dint.h lines 133-148 (`ONE`, which `cr_pow` does not use, is left out). `T1_2` is the table `T1_2` of dint.h (lines 1078-1143). `T2_2` is the table `T2_2` of dint.h (lines 1148-1213). `P_2` is the table `P_2` of dint.h (lines 1223-1233). `Q_2` is the table `Q_2` of dint.h (lines 1243-1252).

//! The constants and tables of the second iteration of `cr_pow` (`dint.h`). `T1_2[i]` approximates 2^(i/64).

use super::dint::{Dint, d};

/// `M_ONE`: a representation of -1.
pub(super) const M_ONE: Dint = d(0x8000000000000000, 0x0, 0, 0x1);

/// `LOG2`: an approximation of log(2) to nearest, with absolute error bounded by 2^-129.97.
pub(super) const LOG2: Dint = d(0xb17217f7d1cf79ab, 0xc9e3b39803f2f6af, -1, 0x0);

/// `LOG2_INV` approximates 2^12/log(2), with absolute error < 2^-52.96.
pub(super) const LOG2_INV: Dint = d(0xb8aa3b295c17f0bc, 0x0, 12, 0x0);

/// `ZERO`: a representation of 0, which ensures that `dint_tod(ZERO) = 0`.
pub(super) const ZERO: Dint = d(0x0, 0x0, -1076, 0x0);

// BEGIN GENERATED T1_2 from pow/dint.h T1_2 (tools/tables)
pub(super) const T1_2: [Dint; 64] = [
    d(0x8000000000000000, 0x0, 0, 0x0),
    d(0x8164d1f3bc030773, 0x7be56527bd14def5, 0, 0x0),
    d(0x82cd8698ac2ba1d7, 0x3e2a475b46520bff, 0, 0x0),
    d(0x843a28c3acde4046, 0x1af92eca13fd1582, 0, 0x0),
    d(0x85aac367cc487b14, 0xc5c95b8c2154c1b2, 0, 0x0),
    d(0x871f61969e8d1010, 0x3a1727c57b52a956, 0, 0x0),
    d(0x88980e8092da8527, 0x5df8d76c98c67563, 0, 0x0),
    d(0x8a14d575496efd9a, 0x80ca1d92c3680c2, 0, 0x0),
    d(0x8b95c1e3ea8bd6e6, 0xfbe4628758a53c90, 0, 0x0),
    d(0x8d1adf5b7e5ba9e5, 0xb4c7b4968e41ad36, 0, 0x0),
    d(0x8ea4398b45cd53c0, 0x2dc0144c8783d4c6, 0, 0x0),
    d(0x9031dc431466b1dc, 0x775814a8494e87e2, 0, 0x0),
    d(0x91c3d373ab11c336, 0xfd6d8e0ae5ac9d8, 0, 0x0),
    d(0x935a2b2f13e6e92b, 0xd339940e9d924ee7, 0, 0x0),
    d(0x94f4efa8fef70961, 0x2e8afad12551de54, 0, 0x0),
    d(0x96942d3720185a00, 0x48ea9b683a9c22c5, 0, 0x0),
    d(0x9837f0518db8a96f, 0x46ad23182e42f6f6, 0, 0x0),
    d(0x99e0459320b7fa64, 0xe43086cb34b5fcaf, 0, 0x0),
    d(0x9b8d39b9d54e5538, 0xa2a817a2a3cc3f1f, 0, 0x0),
    d(0x9d3ed9a72cffb750, 0xde494cf050e99b0b, 0, 0x0),
    d(0x9ef5326091a111ad, 0xa0911f09ebb9fdd1, 0, 0x0),
    d(0xa0b0510fb9714fc2, 0x192dc79edb0fd9a9, 0, 0x0),
    d(0xa27043030c496818, 0x9b7a04ef80cfdea8, 0, 0x0),
    d(0xa43515ae09e6809e, 0xd1db4831781e1ef, 0, 0x0),
    d(0xa5fed6a9b15138ea, 0x1cbd7f621710701b, 0, 0x0),
    d(0xa7cd93b4e9653569, 0x9ec5b4d5039f72af, 0, 0x0),
    d(0xa9a15ab4ea7c0ef8, 0x541e24ec3531fa73, 0, 0x0),
    d(0xab7a39b5a93ed337, 0x658023b2759e0079, 0, 0x0),
    d(0xad583eea42a14ac6, 0x4980a8c8f59a2ec4, 0, 0x0),
    d(0xaf3b78ad690a4374, 0xdf26101ccbb35033, 0, 0x0),
    d(0xb123f581d2ac258f, 0x87d037e96d215d8e, 0, 0x0),
    d(0xb311c412a9112489, 0x3ecf14dc798a519c, 0, 0x0),
    d(0xb504f333f9de6484, 0x597d89b3754abe9f, 0, 0x0),
    d(0xb6fd91e328d17791, 0x7165f0ddd541a5a, 0, 0x0),
    d(0xb8fbaf4762fb9ee9, 0x1b879778566b65a2, 0, 0x0),
    d(0xbaff5ab2133e45fb, 0x74d519d24593838c, 0, 0x0),
    d(0xbd08a39f580c36be, 0xa8811fb66d0faf7a, 0, 0x0),
    d(0xbf1799b67a731082, 0xe815d0abcbf0b851, 0, 0x0),
    d(0xc12c4cca66709456, 0x7c457d59a50087b5, 0, 0x0),
    d(0xc346ccda24976407, 0x20ec856128b83a42, 0, 0x0),
    d(0xc5672a115506dadd, 0x3e2ad0c964dd9f37, 0, 0x0),
    d(0xc78d74c8abb9b15c, 0xc13a2e3976c0277e, 0, 0x0),
    d(0xc9b9bd866e2f27a2, 0x80e1f92a0511697e, 0, 0x0),
    d(0xcbec14fef2727c5c, 0xf4907c8f45ebf6dd, 0, 0x0),
    d(0xce248c151f8480e3, 0xe235838f95f2c6ed, 0, 0x0),
    d(0xd06333daef2b2594, 0xd6d45c6559a4d502, 0, 0x0),
    d(0xd2a81d91f12ae45a, 0x12248e57c3de4028, 0, 0x0),
    d(0xd4f35aabcfedfa1f, 0x5921deffa6262c5b, 0, 0x0),
    d(0xd744fccad69d6af4, 0x39a68bb9902d3fde, 0, 0x0),
    d(0xd99d15c278afd7b5, 0xfe873deca3e12bac, 0, 0x0),
    d(0xdbfbb797daf23755, 0x3d840d5a9e29aa64, 0, 0x0),
    d(0xde60f4825e0e9123, 0xdd07a2d9e8466859, 0, 0x0),
    d(0xe0ccdeec2a94e111, 0x65895048dd333ca, 0, 0x0),
    d(0xe33f8972be8a5a51, 0x9bfe90795980eed, 0, 0x0),
    d(0xe5b906e77c8348a8, 0x1e5e8f4a4edbb0ed, 0, 0x0),
    d(0xe8396a503c4bdc68, 0x791790d0ac70c7de, 0, 0x0),
    d(0xeac0c6e7dd24392e, 0xd02d75b3706e54fb, 0, 0x0),
    d(0xed4f301ed9942b84, 0x600d2db6a64bfb12, 0, 0x0),
    d(0xefe4b99bdcdaf5cb, 0x46561cf6948db913, 0, 0x0),
    d(0xf281773c59ffb139, 0xe8980a9cc8f47a4b, 0, 0x0),
    d(0xf5257d152486cc2c, 0x7b9d0c7aed980fc3, 0, 0x0),
    d(0xf7d0df730ad13bb8, 0xfe90d496d60fb6eb, 0, 0x0),
    d(0xfa83b2db722a033a, 0x7c25bb14315d7fcd, 0, 0x0),
    d(0xfd3e0c0cf486c174, 0x853f3a5931e0ee03, 0, 0x0),
];
// END GENERATED T1_2

/// `T2_2[i]` approximates 2^(i/2^12).
// BEGIN GENERATED T2_2 from pow/dint.h T2_2 (tools/tables)
pub(super) const T2_2: [Dint; 64] = [
    d(0x8000000000000000, 0x0, 0, 0x0),
    d(0x80058baf7fee3b5d, 0x1c718b38e549cb93, 0, 0x0),
    d(0x800b179c82028fd0, 0x945e54e2ae18f2f0, 0, 0x0),
    d(0x8010a3c708e73282, 0x2b96d62d51c15a07, 0, 0x0),
    d(0x8016302f17467628, 0x3690dfe44d11d008, 0, 0x0),
    d(0x801bbcd4afcacb08, 0xe23a986bd3e626f0, 0, 0x0),
    d(0x802149b7d51ebefb, 0x7bdbadbc888aeb29, 0, 0x0),
    d(0x8026d6d889ecfd69, 0xb904bbfb40d3a2b7, 0, 0x0),
    d(0x802c6436d0e04f50, 0xff8ce94a6797b3ce, 0, 0x0),
    d(0x8031f1d2aca39b43, 0xad9db772901d96b6, 0, 0x0),
    d(0x80377fac1fe1e56a, 0x61cd0bffd7cfc683, 0, 0x0),
    d(0x803d0dc32d464f85, 0x43456f71b96affd4, 0, 0x0),
    d(0x80429c17d77c18ed, 0x49fc841afba9c3c6, 0, 0x0),
    d(0x80482aaa212e9e95, 0x86f7b54f6c45c85e, 0, 0x0),
    d(0x804db97a0d095b0c, 0x6c9f1f7d1efcfe68, 0, 0x0),
    d(0x805348879db7e67d, 0x171eb1ceef1d1f28, 0, 0x0),
    d(0x8058d7d2d5e5f6b0, 0x94d589f608ee4aa2, 0, 0x0),
    d(0x805e675bb83f5f0f, 0x2ed38ab8472b2144, 0, 0x0),
    d(0x8063f722477010a1, 0xb1652de1378af1a1, 0, 0x0),
    d(0x8069872686241a12, 0xb4ad9233a0390cad, 0, 0x0),
    d(0x806f17687707a7af, 0xe54ec5f966eb1872, 0, 0x0),
    d(0x8074a7e81cc7036b, 0x4d204ecfc11f4aab, 0, 0x0),
    d(0x807a38a57a0e94dc, 0x9bf3ef4d9be2d1e4, 0, 0x0),
    d(0x807fc9a0918ae142, 0x7068ab2230585d13, 0, 0x0),
    d(0x80855ad965e88b83, 0xa0cc0a49c10ea66b, 0, 0x0),
    d(0x808aec4ff9d45430, 0x84099bf6830f2768, 0, 0x0),
    d(0x80907e044ffb1984, 0x3aa8b9cbbc65a8ab, 0, 0x0),
    d(0x80960ff66b09d765, 0xf7d88c0928ba3947, 0, 0x0),
    d(0x809ba2264dada76a, 0x4a8a4f44bb703db6, 0, 0x0),
    d(0x80a13493fa93c0d4, 0x6699dc50dd96b774, 0, 0x0),
    d(0x80a6c73f74697897, 0x6e0472ed4ccfa2e0, 0, 0x0),
    d(0x80ac5a28bddc4157, 0xba2dc7e0c72e51ba, 0, 0x0),
    d(0x80b1ed4fd999ab6c, 0x25335719b6e6fd20, 0, 0x0),
    d(0x80b780b4ca4f64df, 0x534dfa7417846aa4, 0, 0x0),
    d(0x80bd145792ab3970, 0xfc41c5c2d5336ccc, 0, 0x0),
    d(0x80c2a838355b1297, 0x34dc28baed8f3fde, 0, 0x0),
    d(0x80c83c56b50cf77f, 0xb880575ea03548c1, 0, 0x0),
    d(0x80cdd0b3146f0d11, 0x32c1f98704428c71, 0, 0x0),
    d(0x80d3654d562f95ec, 0x890e222a5eb95372, 0, 0x0),
    d(0x80d8fa257cfcf26e, 0x24628efd9ca9d59b, 0, 0x0),
    d(0x80de8f3b8b85a0af, 0x3b13310f5ad57fb1, 0, 0x0),
    d(0x80e4248f84783c87, 0x1a9dfefaeb616564, 0, 0x0),
    d(0x80e9ba216a837f8c, 0x718d1151d109bf98, 0, 0x0),
    d(0x80ef4ff140564116, 0x996709da2e25f04c, 0, 0x0),
    d(0x80f4e5ff089f763e, 0xe0adc640acaa6b0b, 0, 0x0),
    d(0x80fa7c4ac60e31e1, 0xd4eb5edc6b341283, 0, 0x0),
    d(0x810012d47b51a4a0, 0x8ccd7223820719e3, 0, 0x0),
    d(0x8105a99c2b191ce1, 0xf24ebd6eb9ca4292, 0, 0x0),
    d(0x810b40a1d81406d4, 0xcef03ab14a66550, 0, 0x0),
    d(0x8110d7e584f1ec6d, 0x4bf94297d1519822, 0, 0x0),
    d(0x81166f673462756d, 0xd0d8372f966cf15e, 0, 0x0),
    d(0x811c0726e9156760, 0xb97931db7b7be2ec, 0, 0x0),
    d(0x81219f24a5baa59d, 0x6abd3b0eab9c7048, 0, 0x0),
    d(0x812737606d023148, 0xdaf888e96508151a, 0, 0x0),
    d(0x812ccfda419c2956, 0xdc8046821f46122e, 0, 0x0),
    d(0x813268922638ca8b, 0x6846ad73a8d9027f, 0, 0x0),
    d(0x813801881d886f7b, 0xe885724f14131287, 0, 0x0),
    d(0x813d9abc2a3b9090, 0x83768490519df895, 0, 0x0),
    d(0x8143342e4f02c405, 0x661b22b45e25de18, 0, 0x0),
    d(0x8148cdde8e8ebdec, 0xf11430fef78c6ee, 0, 0x0),
    d(0x814e67cceb90502c, 0x99775205944eadc4, 0, 0x0),
    d(0x815401f968b86a87, 0x7de463a40d18261, 0, 0x0),
    d(0x81599c6408b81a94, 0x8f4a0b6748df7960, 0, 0x0),
    d(0x815f370cce408bc8, 0xe2404468cfe5ab9f, 0, 0x0),
];
// END GENERATED T2_2

/// The polynomial `P_2`: degree 9 (zero constant coefficient), approximating log(1+z) for |z| < 0.0001221, largest degree first.
// BEGIN GENERATED P_2 from pow/dint.h P_2 (tools/tables)
pub(super) const P_2: [Dint; 9] = [
    d(0xe38e3954a09e560e, 0x0, -4, 0x0),
    d(0x800000399d09d767, 0x0, -3, 0x1),
    d(0x9249249249248676, 0x0, -3, 0x0),
    d(0xaaaaaaaaaaaa9fdd, 0x0, -3, 0x1),
    d(0xcccccccccccccccc, 0xcccdc5fe0ef93b8d, -3, 0x0),
    d(0x8000000000000000, 0x600135b960d8, -2, 0x1),
    d(0xaaaaaaaaaaaaaaaa, 0xaaaaaaaaaaa77b5e, -2, 0x0),
    d(0xffffffffffffffff, 0xfffffffffffe33ca, -2, 0x1),
    d(0x8000000000000000, 0x0, 0, 0x0),
];
// END GENERATED P_2

/// The polynomial `Q_2`: degree 7, approximating exp(z) for |z| < 0.00016923, largest degree first.
// BEGIN GENERATED Q_2 from pow/dint.h Q_2 (tools/tables)
pub(super) const Q_2: [Dint; 8] = [
    d(0xd00d00cd98416862, 0x0, -13, 0x0),
    d(0xb60b60b932146a54, 0x0, -10, 0x0),
    d(0x8888888888888897, 0x0, -7, 0x0),
    d(0xaaaaaaaaaaaaaaa3, 0x0, -5, 0x0),
    d(0xaaaaaaaaaaaaaaaa, 0xaaaaaa6a1e0776ae, -3, 0x0),
    d(0x8000000000000000, 0xc06f3cd29, -1, 0x0),
    d(0x8000000000000000, 0x88, 0, 0x0),
    d(0xffffffffffffffff, 0xffffffffffffffd0, -1, 0x0),
];
// END GENERATED Q_2
