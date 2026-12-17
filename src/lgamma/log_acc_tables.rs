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

//! The corrections of the index of as_logd_accurate.

use crate::b;

/// The corrections of the index of as_logd_accurate.
// BEGIN GENERATED B_ACC from lgamma/lgamma.c B (tools/tables)
pub(super) const B_ACC: [(u16, i16); 32] = [
    (301, 27565),
    (7189, 24786),
    (13383, 22167),
    (18923, 19696),
    (23845, 17361),
    (28184, 15150),
    (31969, 13054),
    (35231, 11064),
    (37996, 9173),
    (40288, 7372),
    (42129, 5657),
    (43542, 4020),
    (44546, 2457),
    (45160, 962),
    (45399, -468),
    (45281, -1838),
    (44821, -3151),
    (44032, -4412),
    (42929, -5622),
    (41522, -6786),
    (39825, -7905),
    (37848, -8982),
    (35602, -10020),
    (33097, -11020),
    (30341, -11985),
    (27345, -12916),
    (24115, -13816),
    (20661, -14685),
    (16989, -15526),
    (13107, -16339),
    (9022, -17126),
    (4740, -17889),
];
// END GENERATED B_ACC

/// The first factors of as_logd_accurate.
// BEGIN GENERATED R1_ACC from lgamma/lgamma.c r1 (tools/tables)
pub(super) const R1_ACC: [f64; 33] = [
    b(0x3ff0000000000000),
    b(0x3fef508000000000),
    b(0x3feea4a000000000),
    b(0x3fedfca000000000),
    b(0x3fed582000000000),
    b(0x3fecb72000000000),
    b(0x3fec19a000000000),
    b(0x3feb7f8000000000),
    b(0x3feae8a000000000),
    b(0x3fea550000000000),
    b(0x3fe9c4a000000000),
    b(0x3fe9374000000000),
    b(0x3fe8ace000000000),
    b(0x3fe8258000000000),
    b(0x3fe7a12000000000),
    b(0x3fe71f8000000000),
    b(0x3fe6a0a000000000),
    b(0x3fe6248000000000),
    b(0x3fe5ab0000000000),
    b(0x3fe5342000000000),
    b(0x3fe4bfe000000000),
    b(0x3fe44e0000000000),
    b(0x3fe3dea000000000),
    b(0x3fe371a000000000),
    b(0x3fe3070000000000),
    b(0x3fe29ea000000000),
    b(0x3fe2388000000000),
    b(0x3fe1d48000000000),
    b(0x3fe172c000000000),
    b(0x3fe1130000000000),
    b(0x3fe0b56000000000),
    b(0x3fe059c000000000),
    b(0x3fe0000000000000),
];
// END GENERATED R1_ACC

/// The second factors of as_logd_accurate.
// BEGIN GENERATED R2_ACC from lgamma/lgamma.c r2 (tools/tables)
pub(super) const R2_ACC: [f64; 33] = [
    b(0x3ff0000000000000),
    b(0x3feffa7000000000),
    b(0x3feff4f000000000),
    b(0x3fefef6000000000),
    b(0x3fefe9e000000000),
    b(0x3fefe45000000000),
    b(0x3fefded000000000),
    b(0x3fefd94000000000),
    b(0x3fefd3c000000000),
    b(0x3fefce4000000000),
    b(0x3fefc8c000000000),
    b(0x3fefc34000000000),
    b(0x3fefbdc000000000),
    b(0x3fefb84000000000),
    b(0x3fefb2c000000000),
    b(0x3fefad4000000000),
    b(0x3fefa7c000000000),
    b(0x3fefa24000000000),
    b(0x3fef9cd000000000),
    b(0x3fef975000000000),
    b(0x3fef91e000000000),
    b(0x3fef8c6000000000),
    b(0x3fef86f000000000),
    b(0x3fef817000000000),
    b(0x3fef7c0000000000),
    b(0x3fef769000000000),
    b(0x3fef711000000000),
    b(0x3fef6ba000000000),
    b(0x3fef663000000000),
    b(0x3fef60c000000000),
    b(0x3fef5b5000000000),
    b(0x3fef55e000000000),
    b(0x3fef507000000000),
];
// END GENERATED R2_ACC

/// The triple-double logarithms of the first factors.
// BEGIN GENERATED H1 from lgamma/lgamma.c h1 (tools/tables)
pub(super) const H1: [[f64; 3]; 33] = [
    [
        b(0x0000000000000000),
        b(0x0000000000000000),
        b(0x0000000000000000),
    ],
    [
        b(0x3a07052459b95dfc),
        b(0x3d4d79103c4a36a4),
        b(0x3f962d07ab330000),
    ],
    [
        b(0x39c6eaee7553baa0),
        b(0x3d460a6d2eec1732),
        b(0x3fa62f483cea8000),
    ],
    [
        b(0x3a0a79804e7ea455),
        b(0x3d4aff57187d0cec),
        b(0x3fb0a26721424000),
    ],
    [
        b(0x3a03d01ad8f4bdb1),
        b(0x3d3ce59eff0ea320),
        b(0x3fb62e04bbff4000),
    ],
    [
        b(0x39e28aff4e83414b),
        b(0x3d4ce4dabff41cb0),
        b(0x3fbbb9db70628000),
    ],
    [
        b(0x39f947079fb56ea3),
        b(0x3d4ea4a9a604b4f2),
        b(0x3fc0a29f69b3a000),
    ],
    [
        b(0x3a0071b8f347abdc),
        b(0x3d32c19d77faa108),
        b(0x3fc368507da56000),
    ],
    [
        b(0x3a060dc9eae5e8c7),
        b(0x3d4c4966a79a05a8),
        b(0x3fc62e4116b62000),
    ],
    [
        b(0x3a019de1930ac389),
        b(0x3d45c485c4e03992),
        b(0x3fc8f41d5687c000),
    ],
    [
        b(0x3a038f75cf02d618),
        b(0x3ce65d0f52581680),
        b(0x3fcbb98bc4cfe000),
    ],
    [
        b(0x39c66d0ece8cc055),
        b(0x3d28f9d65f27e3c0),
        b(0x3fce7f71f08a2000),
    ],
    [
        b(0x39e110c0a2d0d02a),
        b(0x3d247c39e44eb9a0),
        b(0x3fd0a2bfe2c34000),
    ],
    [
        b(0x3a0c2e1c7624937c),
        b(0x3d4b63f119c1f42a),
        b(0x3fd205afe0326000),
    ],
    [
        b(0x39d80a68afc2eec0),
        b(0x3cf3f550ad3d7d80),
        b(0x3fd3685b588de000),
    ],
    [
        b(0x3a02cb8203dc0bb6),
        b(0x3d254f1c1b010eb8),
        b(0x3fd4cb42e1931000),
    ],
    [
        b(0x3a0e234ee6f272d2),
        b(0x3d47a19402da833c),
        b(0x3fd62e3e78ba8000),
    ],
    [
        b(0x39f3d19c1b2c67cb),
        b(0x3d4ab4dd3a073c68),
        b(0x3fd7912364693000),
    ],
    [
        b(0x3a062e1c0308ab55),
        b(0x3d343eab5348b948),
        b(0x3fd8f42299671000),
    ],
    [
        b(0x3a09b5e4e30c5f0f),
        b(0x3d375e0d1f440f44),
        b(0x3fda5711c7ddd000),
    ],
    [
        b(0x39c32ba52f147867),
        b(0x3d47c137ea48eb80),
        b(0x3fdbb9c3ceb13000),
    ],
    [
        b(0x3a032f3b1a0f392d),
        b(0x3d4262668c70ef16),
        b(0x3fdd1cd255af9000),
    ],
    [
        b(0x39f078661f35a007),
        b(0x3d0fbd140d90f480),
        b(0x3fde7fb0670e7000),
    ],
    [
        b(0x39f0a4b6082eb02f),
        b(0x3d402645a4111858),
        b(0x3fdfe2980eb8e000),
    ],
    [
        b(0x3a08f3673c008d9d),
        b(0x3d3e8b3aa8e4433c),
        b(0x3fe0a2aef34ce000),
    ],
    [
        b(0x39fe4109a84a717e),
        b(0x3d419ffc0cd9f620),
        b(0x3fe15420d493f000),
    ],
    [
        b(0x39fb400798743957),
        b(0x3d2e931a04b652c0),
        b(0x3fe2058ca7909000),
    ],
    [
        b(0x39f3046edc6794a0),
        b(0x3d415f84c828d642),
        b(0x3fe2b7156ff0e000),
    ],
    [
        b(0x3a05cb5072b4b776),
        b(0x3d30bc055d518094),
        b(0x3fe3686c6201e000),
    ],
    [
        b(0x39e051804915de87),
        b(0x3d367aee28cdc41c),
        b(0x3fe419f01cd27800),
    ],
    [
        b(0x39d748ebb6888301),
        b(0x3d2b14eee637d048),
        b(0x3fe4cb504d6b9800),
    ],
    [
        b(0x39e55098cdd851ed),
        b(0x3d431f7136ef3f30),
        b(0x3fe57cb333b90800),
    ],
    [
        b(0x398f97b57a079a19),
        b(0x3d2ef35793c76730),
        b(0x3fe62e42fefa3800),
    ],
];
// END GENERATED H1

/// The triple-double logarithms of the second factors.
// BEGIN GENERATED H2 from lgamma/lgamma.c h2 (tools/tables)
pub(super) const H2: [[f64; 3]; 33] = [
    [
        b(0x0000000000000000),
        b(0x0000000000000000),
        b(0x0000000000000000),
    ],
    [
        b(0x3a04826401258afc),
        b(0x3d2959cb60314e00),
        b(0x3f4641ef49600000),
    ],
    [
        b(0x3a09c71d4cdcb54b),
        b(0x3d4ad196c55762e2),
        b(0x3f5623d3e9d00000),
    ],
    [
        b(0x39f012c2a9a87c83),
        b(0x3d4ff2b108feba50),
        b(0x3f60a4530f780000),
    ],
    [
        b(0x3a0437bb5bf9fc34),
        b(0x3d0a0ebe451dd000),
        b(0x3f6627a998600000),
    ],
    [
        b(0x39f1c54e00c02c66),
        b(0x3d34bb13f9da5614),
        b(0x3f6bbc0151400000),
    ],
    [
        b(0x3a0b959e749a5ea5),
        b(0x3d4dc290b3b6d866),
        b(0x3f70a0a0c9ac0000),
    ],
    [
        b(0x3a09d74597e3c084),
        b(0x3ce69917e8794b00),
        b(0x3f736bc4a1080000),
    ],
    [
        b(0x39dee2ae1f36e35a),
        b(0x3d3e6e2779227a9c),
        b(0x3f762f5a48dc0000),
    ],
    [
        b(0x3a06236c8dcf0cfd),
        b(0x3d27957bd470d7f0),
        b(0x3f78f36a42140000),
    ],
    [
        b(0x3a0a291a656020e5),
        b(0x3d3f3dc8bec8e520),
        b(0x3f7bb7f4b6fc0000),
    ],
    [
        b(0x3a0a34920afb6399),
        b(0x3d2daecfcc1ed628),
        b(0x3f7e7cf9d2000000),
    ],
    [
        b(0x3a07b470c6ab05c6),
        b(0x3d489c1ef0d1fa32),
        b(0x3f80a13cdecc0000),
    ],
    [
        b(0x3a02c071f819920f),
        b(0x3d4f42f11c88426e),
        b(0x3f82043a522e0000),
    ],
    [
        b(0x3a03d45aed9f22a0),
        b(0x3d316027ed551c38),
        b(0x3f836775587c0000),
    ],
    [
        b(0x3a0c4ec608241822),
        b(0x3d43eb9c6490ee9e),
        b(0x3f84caee07120000),
    ],
    [
        b(0x3a05c705f1ca65ef),
        b(0x3d42314335cde020),
        b(0x3f862ea4735e0000),
    ],
    [
        b(0x39fc6e86fe6c904c),
        b(0x3d2db123d91c0e60),
        b(0x3f879298b2d60000),
    ],
    [
        b(0x3a0cf83c85a09c0d),
        b(0x3d49d64d0bb600a6),
        b(0x3f88f2be4d0c0000),
    ],
    [
        b(0x39f8a899399986f8),
        b(0x3d2a65fcfb8de998),
        b(0x3f8a572dbef40000),
    ],
    [
        b(0x39a75dd2d25f587c),
        b(0x3ce1f00e23e91000),
        b(0x3f8bb7cd4f620000),
    ],
    [
        b(0x3a066dc5826a7f9d),
        b(0x3d3f46a59e646ed8),
        b(0x3f8d1cb8491c0000),
    ],
    [
        b(0x3a00bdd376e8742a),
        b(0x3d432f0ae0ed1704),
        b(0x3f8e7dd224580000),
    ],
    [
        b(0x3a03bcc642260db7),
        b(0x3d4eaf0228334e7e),
        b(0x3f8fe338fba40000),
    ],
    [
        b(0x3a0fe76520a42aec),
        b(0x3d40d2df0be17626),
        b(0x3f90a266bb500000),
    ],
    [
        b(0x39e3f0eff67b7e50),
        b(0x3d24cd65e25ac960),
        b(0x3f91534f83c10000),
    ],
    [
        b(0x39c824751a1e6c5b),
        b(0x3d477a03278f66f6),
        b(0x3f92065ff8cc0000),
    ],
    [
        b(0x3a0506cfc4639acc),
        b(0x3d4c2b724f5646e6),
        b(0x3f92b78651040000),
    ],
    [
        b(0x39ca7ac1fdfa37e0),
        b(0x3d2b0f9caa516828),
        b(0x3f9368cb540e0000),
    ],
    [
        b(0x39fb61c029607481),
        b(0x3d4811b4962f1cf2),
        b(0x3f941a2f0c880000),
    ],
    [
        b(0x39e2879f319383ad),
        b(0x3d0b49027b5e6de0),
        b(0x3f94cbb1851a0000),
    ],
    [
        b(0x39ef27f4e668c317),
        b(0x3d2a61095835a298),
        b(0x3f957d52c86d0000),
    ],
    [
        b(0x39fc301f232c0e74),
        b(0x3d4b6fc11defa4a8),
        b(0x3f962f12e1320000),
    ],
];
// END GENERATED H2

/// The coefficients of as_logd_accurate.
// BEGIN GENERATED LOGA_C from lgamma/lgamma.c c (tools/tables)
pub(super) const LOGA_C: [[f64; 2]; 9] = [
    [b(0x3ff0000000000000), b(0x389a193d7f59d80a)],
    [b(0xbfe0000000000000), b(0x39c8c7d7a8733406)],
    [b(0x3fd5555555555555), b(0x3c755555554f571d)],
    [b(0xbfd0000000000000), b(0xbb6e516b5d7b8c15)],
    [b(0x3fc999999999999a), b(0xbc697f2898534175)],
    [b(0xbfc55555555554b5), b(0xbc43834d62d64ec4)],
    [b(0x3fc249249248dbdc), b(0xbc58aa032979ebed)],
    [b(0xbfc000004e71581b), b(0x3c62e7f17d1c0e63)],
    [b(0x3fbc71e5ec7051f6), b(0x3c5217ec3dcb2f03)],
];
// END GENERATED LOGA_C
