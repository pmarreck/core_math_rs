// Correctly-rounded true gamma function for binary64 value.
//
// Copyright (c) 2024 Alexei Sibidanov <sibid@uvic.ca>.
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
// ExNative translated these tables into Rust from src/binary64/tgamma/tgamma.c of CORE-MATH at the revision pinned in flake.nix.

//! The inputs whose rounding the accurate path cannot decide: `db[][3]`, the argument and the two parts of its result.

use crate::b;

/// The inputs whose rounding the accurate path cannot decide: `db[][3]`, the argument and the two parts of its result.
// BEGIN GENERATED DB from tgamma/tgamma.c db (tools/tables)
pub(super) const DB: [[f64; 3]; 57] = [
    // NOTE: The first entry of the db table contains a subnormal value.
    // This can lead to incorrect computations on non-IEEE-754-compliant
    // platforms with DAZ (denormals are zero), as the value will be flushed
    // to zero before the addition. Therefore, this case must be handled
    // separately on such platforms.
    [
        b(0xc0648ba8e27d09ad),
        b(0x82f0b34f909c5c92),
        b(0x0000100000000000),
    ],
    [
        b(0xc061fe464bbe8b7a),
        b(0x0c5f6e94380a86bf),
        b(0x08f0000000000000),
    ],
    [
        b(0xc05dfe438a574b34),
        b(0x16fe0efc1ffa409e),
        b(0x1390000000000000),
    ],
    [
        b(0xc05c008ed7e2be92),
        b(0x9a82820dd1286d5e),
        b(0x9720000000000000),
    ],
    [
        b(0xc05bcc2b6af0ebae),
        b(0x1a95742e6ca2fe43),
        b(0x9730000000000000),
    ],
    [
        b(0xc052c0358d14dace),
        b(0x29bc8e82e0e0a4f6),
        b(0x2650000000000000),
    ],
    [
        b(0xc04f126edde91b5b),
        b(0xae4f4cdd1a52b2e3),
        b(0xaae0000000000000),
    ],
    [
        b(0xc04d97de88bda2df),
        b(0x2f62227eb4f08b21),
        b(0x2c00000000000000),
    ],
    [
        b(0xc04ce749a6427fdd),
        b(0x2fe30d786820381f),
        b(0xac80000000000000),
    ],
    [
        b(0xc04ccb10c3d47943),
        b(0x2feb9e53a96c9939),
        b(0xac80000000000000),
    ],
    [
        b(0xc04c9cc11aba9632),
        b(0x301644a102fa86b0),
        b(0x2cb0000000000000),
    ],
    [
        b(0xc04b93b0669b1556),
        b(0x30e03a95aab1bc81),
        b(0x2d80000000000000),
    ],
    [
        b(0xc0467893c596ef0c),
        b(0xb491bd662d0bc936),
        b(0x3130000000000000),
    ],
    [
        b(0xc03ae39c32c36e42),
        b(0xba582b46d1babd86),
        b(0xb6f0000000000000),
    ],
    [
        b(0xc038d5826734a060),
        b(0xbaeae95b301e8bf3),
        b(0x3780000000000000),
    ],
    [
        b(0xc03849b47bda8526),
        b(0xbb08c2973252464c),
        b(0x37a0000000000000),
    ],
    [
        b(0xc030ba2acf2de6b2),
        b(0xbd1ca9739fd7435e),
        b(0xb9b0000000000000),
    ],
    [
        b(0xc02f49bb1a25a54e),
        b(0x3d5fbf8e7755e967),
        b(0x39f0000000000000),
    ],
    [
        b(0xc029057ede749837),
        b(0xbe1eb68bf9d04126),
        b(0x3ab0000000000000),
    ],
    [
        b(0xc0265509f6aed026),
        b(0x3e7c3791f14051e1),
        b(0x3b10000000000000),
    ],
    [
        b(0xc025f353a2d26238),
        b(0xbeb20e6a9093e033),
        b(0x3b50000000000000),
    ],
    [
        b(0xc023be29766cccac),
        b(0x3ec8fad89ade334b),
        b(0x3b60000000000000),
    ],
    [
        b(0xc01e33cfdfb73bcd),
        b(0x3f2abe0430abe7de),
        b(0xbbc0000000000000),
    ],
    [
        b(0xc01e11a9d07e14aa),
        b(0x3f2c58ee82102e50),
        b(0x3bc0000000000000),
    ],
    [
        b(0xc019945148859d80),
        b(0xbf61d4187d2d1e32),
        b(0x3c00000000000000),
    ],
    [
        b(0xc013fc07c80057fd),
        b(0xc0014fd6b28fb843),
        b(0xbca0000000000000),
    ],
    [
        b(0xc00ca5042fd026be),
        b(0x3fcfe72b07f8530a),
        b(0x3c60000000000000),
    ],
    [
        b(0xc004f977a4a186e9),
        b(0xbfec7082ecde156a),
        b(0xbc80000000000000),
    ],
    [
        b(0xc002db99b79dfe45),
        b(0xbff394da6c1b5e01),
        b(0x3c90000000000000),
    ],
    [
        b(0xbffd71c18bba5e34),
        b(0x400e1e710f476c6b),
        b(0x3ca0000000000000),
    ],
    [
        b(0xbff9b4cf5c6b37ed),
        b(0x400285a86b08aca2),
        b(0x3ca0000000000000),
    ],
    [
        b(0xbff4c20c91b866ff),
        b(0x400ad49175ae3fa8),
        b(0x3ca0000000000000),
    ],
    [
        b(0xbff3dea2db193059),
        b(0x40102d76ec3da035),
        b(0xbcb0000000000000),
    ],
    [
        b(0xbff2147794f4b43b),
        b(0x401dcaa532ea5c3b),
        b(0xbcb0000000000000),
    ],
    [
        b(0xbfef4180137777f0),
        b(0xc045bab35ff72e22),
        b(0xbce0000000000000),
    ],
    [
        b(0xbfe89c1327cd62e6),
        b(0xc01481a01786e770),
        b(0x3cb0000000000000),
    ],
    [
        b(0xbfe74a9509402866),
        b(0xc012378573c2914e),
        b(0x3cb0000000000000),
    ],
    [
        b(0xbfe0aa724e38e0c9),
        b(0xc00c648650a45953),
        b(0x3ca0000000000000),
    ],
    [
        b(0xbfdee9a5ac162dc1),
        b(0xc00c69d8a8fa985e),
        b(0x3ca0000000000000),
    ],
    [
        b(0xbfdde31773767db1),
        b(0xc00c883c55f5d3a2),
        b(0xbca0000000000000),
    ],
    [
        b(0xbfd0e17b51a5c1cb),
        b(0xc012de378f77ff2d),
        b(0x3cb0000000000000),
    ],
    [
        b(0x3fdc05aa42cb27fe),
        b(0x40002f80f15c9486),
        b(0x3ca0000000000000),
    ],
    [
        b(0x3fe38828fbbe1340),
        b(0x3ff774353be6bfa6),
        b(0xbc90000000000000),
    ],
    [
        b(0x3fe5f35406cd1260),
        b(0x3ff522440edb9679),
        b(0xbc90000000000000),
    ],
    [
        b(0x3ff09ef8f46ee74b),
        b(0x3fef5443da4bc3be),
        b(0xbc80000000000000),
    ],
    [
        b(0x3ff0a9070c11f0c7),
        b(0x3fef4a2abf00601a),
        b(0xbc80000000000000),
    ],
    [
        b(0x3ff94fcb07ab7f61),
        b(0x3fec88182e08d193),
        b(0xbc80000000000000),
    ],
    [
        b(0x3ffbca8ea6404514),
        b(0x3fed512dc4822b38),
        b(0xbc80000000000000),
    ],
    [
        b(0x3ffe0c9a45452d7c),
        b(0x3fee8acd192e461e),
        b(0x3c80000000000000),
    ],
    [
        b(0x400616cd9ea484ab),
        b(0x3ff9f85cce39e731),
        b(0x3c90000000000000),
    ],
    [
        b(0x401a1d899263d9a1),
        b(0x4072f2fb8e4d1274),
        b(0x3d10000000000000),
    ],
    [
        b(0x401b163c719149af),
        b(0x407d76e1ede08821),
        b(0xbd10000000000000),
    ],
    [
        b(0x40543714b74fe055),
        b(0x588ecc3784ce1ff0),
        b(0x5520000000000000),
    ],
    [
        b(0x405676921a72fecf),
        b(0x5c276e0e21ee3989),
        b(0x58c0000000000000),
    ],
    [
        b(0x405f3505ba057812),
        b(0x6ae068712884fb42),
        b(0x6780000000000000),
    ],
    [
        b(0x406303ed951d4340),
        b(0x76ffb70d4503e49b),
        b(0xf390000000000000),
    ],
    [
        b(0x4063a0b358e9e93b),
        b(0x79381a5fa517374f),
        b(0x75d0000000000000),
    ],
];
// END GENERATED DB

/// The double-double coefficients of the fast path for |x| < 1/4.
// BEGIN GENERATED CC_FAST from tgamma/tgamma.c cc (tools/tables)
pub(super) const CC_FAST: [[f64; 2]; 5] = [
    [b(0xbfe2788cfc6fb619), b(0x3c566d81dd231575)],
    [b(0x3fefa658c23b1578), b(0x3c7dded15c22e35e)],
    [b(0xbfed0a118f324b60), b(0xbc8bb37df476a7cc)],
    [b(0x3fef6a51055097c6), b(0xbc830eee7e7c5482)],
    [b(0xbfef6c80ec38bc47), b(0xbc722885891ee90d)],
];
// END GENERATED CC_FAST

/// The double coefficients of the fast path for |x| < 1/4.
// BEGIN GENERATED C_FAST from tgamma/tgamma.c c (tools/tables)
pub(super) const C_FAST: [f64; 16] = [
    b(0x3fefc7e0a6e9c2c9),
    b(0xbfefdf3f15764246),
    b(0x3feff07b5af9892c),
    b(0xbfeff803d8f584c4),
    b(0x3feffc07f59b072b),
    b(0xbfeffe00e422ee2e),
    b(0x3fefff102b561602),
    b(0xbfefff9cb7b72f3b),
    b(0x3feffdcb35bbec92),
    b(0xbfeffcc551b96878),
    b(0x3ff013dde0ace169),
    b(0xbff01baffd0f7e86),
    b(0x3fee15c8c643ed7a),
    b(0xbfeda0418fdfaac3),
    b(0x3ff665b8c5abe550),
    b(0xbff721c7bc0d07c0),
];
// END GENERATED C_FAST

/// The double-double coefficients of the central fast path.
// BEGIN GENERATED CC_MID from tgamma/tgamma.c cc (tools/tables)
pub(super) const CC_MID: [[f64; 2]; 18] = [
    [b(0x400a96390899a074), b(0xbc56e95430fab070)],
    [b(0x400d545472146024), b(0x3c7c07f9774e12b3)],
    [b(0x400491ad1cb98836), b(0x3ca51e26c4cfd792)],
    [b(0x3ff4a0b6a8230929), b(0x3c9c1c6993b10594)],
    [b(0x3fe0e5d232b95859), b(0x3c7d4248748dd78b)],
    [b(0x3fc71d1672129fee), b(0x3c43b47c61245ee6)],
    [b(0x3fabd2afde7e4816), b(0xbc325466b734902d)],
    [b(0x3f8d8376e1031a16), b(0x3c22cd76af7fbb20)],
    [b(0x3f6c9e94992c88c1), b(0x3bf5d7be78c93d16)],
    [b(0x3f490ba7276a0c19), b(0xbbd6cad258076bb3)],
    [b(0x3f249cfed9d63c8b), b(0x3b50a8ada0cff18d)],
    [b(0x3efec018849c245b), b(0x3b9cea7c4e5e9d4f)],
    [b(0x3ed65e5a18d31c17), b(0x3b712fc2f27069ec)],
    [b(0x3eaca1890add8727), b(0x3b469c0fe53eb0fa)],
    [b(0x3e8378b3b91f9033), b(0xbb1d62590f524392)],
    [b(0x3e5432cdb3640fca), b(0xbae33987f0b3b6b6)],
    [b(0x3e2f239fc9cf2155), b(0xbac8a95d04bfb2e4)],
    [b(0x3dee3ea4e1366932), b(0xba25c950f5465458)],
];
// END GENERATED CC_MID

/// The double coefficients of the central fast path.
// BEGIN GENERATED C_MID from tgamma/tgamma.c c (tools/tables)
pub(super) const C_MID: [f64; 18] = [
    b(0x400a96390899a074),
    b(0x400d545472146024),
    b(0x400491ad1cb98836),
    b(0x3ff4a0b6a8230929),
    b(0x3fe0e5d232b95859),
    b(0x3fc71d1672129fee),
    b(0x3fabd2afde7e4816),
    b(0x3f8d8376e1031a16),
    b(0x3f6c9e94992c88c1),
    b(0x3f490ba7276a0c19),
    b(0x3f249cfed9d63c8b),
    b(0x3efec018849c245b),
    b(0x3ed65e5a18d31c17),
    b(0x3eaca1890add8727),
    b(0x3e8378b3b91f9033),
    b(0x3e5432cdb3640fca),
    b(0x3e2f239fc9cf2155),
    b(0x3dee3ea4e1366932),
];
// END GENERATED C_MID

/// The signs of the underflow of the largest negative arguments.
// BEGIN GENERATED SGN from tgamma/tgamma.c sgn (tools/tables)
pub(super) const SGN: [f64; 2] = [b(0x0010000000000000), b(0x8010000000000000)];
// END GENERATED SGN
