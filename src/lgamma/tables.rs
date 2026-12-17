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

//! The upper bounds of the intervals of the piecewise approximation (bits of |x| shifted).

use crate::b;

/// The upper bounds of the intervals of the piecewise approximation (bits of |x| shifted).
// BEGIN GENERATED UBRD from lgamma/lgamma.c ubrd (tools/tables)
pub(super) const UBRD: [u32; 20] = [
    0x1ff0000, 0x1ff146c, 0x1ff2b7b, 0x1ff4532, 0x1ff614c, 0x1ff8310, 0x1ff93f7, 0x1ffa880,
    0x1ffc05e, 0x1ffdb73, 0x1fff8a5, 0x2001147, 0x2002703, 0x20041ac, 0x200622a, 0x20084d9,
    0x2009ce7, 0x200ba2c, 0x200ddd7, 0x20104ba,
];
// END GENERATED UBRD

/// The offsets of the intervals of the piecewise approximation.
// BEGIN GENERATED OFFS from lgamma/lgamma.c offs (tools/tables)
pub(super) const OFFS: [f64; 19] = [
    b(0x3fe146cd80000000),
    b(0x3fe3fe8980000000),
    b(0x3fe70aea80000000),
    b(0x3fea67fc00000000),
    b(0x3fee76db80000000),
    b(0x3ff1708380000000),
    b(0x3ff3c78a80000000),
    b(0x3ff68df200000000),
    b(0x3ff9bd1400000000),
    b(0x3ffd418680000000),
    b(0x4000d9a640000000),
    b(0x400384b800000000),
    b(0x40068b0600000000),
    b(0x400a3d6d00000000),
    b(0x400ebdd900000000),
    b(0x40121c1000000000),
    b(0x4015713680000000),
    b(0x4019803e80000000),
    b(0x401e74cc80000000),
];
// END GENERATED OFFS

/// The low-order coefficients `cl[19][8]` of the piecewise approximation.
// BEGIN GENERATED CL from lgamma/lgamma.c cl (tools/tables)
pub(super) const CL: [[f64; 8]; 19] = [
    [
        b(0xc0118ad63ca097e9),
        b(0x401af8e15b715c51),
        b(0xc0256213b7191ba4),
        b(0x403151f165a9425f),
        b(0xc03c826426e4b7cd),
        b(0x4047c313095e4b75),
        b(0xc0544f3d7d848e78),
        b(0x40613384c97ea99d),
    ],
    [
        b(0xc000f58e76c8d235),
        b(0x40067c3f6b7124f6),
        b(0xc00ec78d7d8185a3),
        b(0x401588d6487de574),
        b(0xc01e9fbe8564220d),
        b(0x40260dd913b80b5e),
        b(0xc030465db7c895a6),
        b(0x4037ca34d903fc30),
    ],
    [
        b(0xbff0c505555a86b2),
        b(0x3ff33d3a22d1bb51),
        b(0xbff6d2a2457f05d4),
        b(0x3ffbb1c77fad8b03),
        b(0xc00115210a553746),
        b(0x400558e305fd6940),
        b(0xc00b4f9a0654679f),
        b(0x4011489e269cbf39),
    ],
    [
        b(0xbfe1170ead9585ba),
        b(0x3fe10c67b04495d7),
        b(0xbfe19de3af9dd349),
        b(0x3fe2a34cd6e66472),
        b(0xbfe40e2f93066eb8),
        b(0x3fe5ddc21a559735),
        b(0xbfe860a742d837aa),
        b(0x3feace7238771e7f),
    ],
    [
        b(0xbfcbe31df8f7d605),
        b(0x3fc8e33a32c94cf7),
        b(0xbfc6c62efd534bf3),
        b(0x3fc53719e404a7d6),
        b(0xbfc4074d1d083331),
        b(0x3fc31c6c5226f2b3),
        b(0xbfc2b062b8eedd9f),
        b(0x3fc219431f82fbfc),
    ],
    [
        b(0xbfc168e45409b785),
        b(0x3fba04e5759477f0),
        b(0xbfb43c620bb1d77f),
        b(0x3fb027d79414ff7d),
        b(0xbfaa46afc0776356),
        b(0x3fa5a92c3ddb75f5),
        b(0xbfa23d37b3b3e3b6),
        b(0x3f9f66a6169fe8ef),
    ],
    [
        b(0xbfb2db051283fb7a),
        b(0x3fa8afce072c9222),
        b(0xbfa0dcc84e49a658),
        b(0x3f97af09a263459b),
        b(0xbf90f51524188551),
        b(0x3f88a1f8bbd73d04),
        b(0xbf824e389a08ab23),
        b(0x3f7b5c2228d32783),
    ],
    [
        b(0xbfa3fbb4a9e75e6d),
        b(0x3f96c40332da72c0),
        b(0xbf8b235e2a6ed724),
        b(0x3f80a9023dcf81a5),
        b(0xbf74e128ec28e27a),
        b(0x3f6a90e4421d59e7),
        b(0xbf614e6becdb3889),
        b(0x3f568e6a1727f763),
    ],
    [
        b(0xbf95365e61675f08),
        b(0x3f84fd143859dc2c),
        b(0xbf75cb1d911bcabb),
        b(0x3f675a869d793508),
        b(0xbf59941834996ea5),
        b(0x3f4c782075b40e2c),
        b(0xbf403ab2e70c9df2),
        b(0x3f326c9636a06719),
    ],
    [
        b(0xbf87145b3bd2da75),
        b(0x3f73e6749a0fe630),
        b(0xbf620ea7ae3d0208),
        b(0x3f50f17a25bb48f3),
        b(0xbf4045c4de3c2101),
        b(0x3f2fcc9430345441),
        b(0xbf1fccc917990854),
        b(0x3f0f41fbb5026b50),
    ],
    [
        b(0x3f6253f3fc844189),
        b(0xbf4cadf5cc04da1b),
        b(0x3f373e9dbf6ed988),
        b(0xbf234f75abb9acfd),
        b(0x3f105502104fc072),
        b(0xbefc015daee9145b),
        b(0x3ee8af9ccda4578c),
        b(0xbed5b973bad98b6b),
    ],
    [
        b(0xbf67f80bfa6d705e),
        b(0x3f4e416c7e5d3bb3),
        b(0xbf34361a69711e0f),
        b(0x3f1c0beed7451d56),
        b(0xbf03fc0c220552b8),
        b(0x3eed09a0850c9ad6),
        b(0xbed5b403dca46450),
        b(0x3ec07c1349c4989a),
    ],
    [
        b(0xbf58bd8d36b6b680),
        b(0x3f3ab590101636b6),
        b(0xbf1e980083cba776),
        b(0x3f023c1bb53d55c4),
        b(0xbee65be06922ac50),
        b(0x3ecbfd7d06279b09),
        b(0xbeb2127a54c7c981),
        b(0x3e979ae1f9c24de8),
    ],
    [
        b(0xbf48db1211cc179c),
        b(0x3f26c24488bdc8e9),
        b(0xbf062882b2ca3c96),
        b(0x3ee67e36a9a5f89c),
        b(0xbec785b8294e4cf2),
        b(0x3ea925c40ccc4611),
        b(0xbe8bccb0b78110bc),
        b(0x3e6f05d365676624),
    ],
    [
        b(0xbf3879379df4c28c),
        b(0x3f12e193030ccfd1),
        b(0xbeef0900c0b3c1fc),
        b(0x3ecaa304a80f3ce4),
        b(0xbea795cdc082b2df),
        b(0x3e856025546a45a8),
        b(0xbe64137abecddaa9),
        b(0x3e4303d852294977),
    ],
    [
        b(0xbf27b7a8dbd38635),
        b(0x3efeab932219e072),
        b(0xbed528291d0efb42),
        b(0x3eae86163ded7066),
        b(0xbe86be3b6446506a),
        b(0x3e615d4d64fd204a),
        b(0xbe3b8820763832ef),
        b(0x3e15ff781e6e4e19),
    ],
    [
        b(0xbf16b1f37f261621),
        b(0x3ee87d88455d6443),
        b(0xbebc3a69901a7d7c),
        b(0x3e9107e1d8456499),
        b(0xbe653f4b8e0d8be8),
        b(0x3e3b3016ba9fadff),
        b(0xbe12175c3eb445d8),
        b(0x3de841e8df7f84e7),
    ],
    [
        b(0xbf057cce7fdc9fe7),
        b(0x3ed347c6b65ace16),
        b(0xbea27eb9df26d911),
        b(0x3e7296c0dcf0b476),
        b(0xbe4354fd38659786),
        b(0x3e14a2dbe1c4af19),
        b(0xbde6f1651636db10),
        b(0x3db9b1457d56445a),
    ],
    [
        b(0xbef423d487c99e54),
        b(0x3ebdf4d1f34022a3),
        b(0xbe87d54e9cd7e7ea),
        b(0x3e53e131c44c6382),
        b(0xbe212afb6bfa8c14),
        b(0x3dee7412bd9ebd87),
        b(0xbdbc2ab005ebc13b),
        b(0x3d8a3bbacb6ee6b7),
    ],
];
// END GENERATED CL

/// The coefficients of the fast path for |x| < 1/32.
// BEGIN GENERATED C0_SMALL from lgamma/lgamma.c c0 (tools/tables)
pub(super) const C0_SMALL: [[f64; 2]; 4] = [
    [b(0xbfe2788cfc6fb619), b(0x3c56cb9a4ff7c53b)],
    [b(0x3fea51a6625307d3), b(0x3c718722054895e9)],
    [b(0xbfd9a4d55beab2d7), b(0xbc074ded0474fe66)],
    [b(0x3fd151322ac7d848), b(0x3c7825b3df1d5722)],
];
// END GENERATED C0_SMALL

/// The low coefficients of the fast path for |x| < 1/32.
// BEGIN GENERATED Q_SMALL from lgamma/lgamma.c q (tools/tables)
pub(super) const Q_SMALL: [f64; 8] = [
    b(0xbfca8b9c17aa5d3d),
    b(0x3fc5b40cb100b9bf),
    b(0xbfc2703a1e13bcbc),
    b(0x3fc010b36b6afdc1),
    b(0xbfbc8062dd09ec62),
    b(0x3fb9a018c7345316),
    b(0xbfb7578ea8068cc4),
    b(0x3fb566b51c990008),
];
// END GENERATED Q_SMALL

/// The leading coefficients of the asymptotic expansion of the fast path.
// BEGIN GENERATED ASYM_C from lgamma/lgamma.c c (tools/tables)
pub(super) const ASYM_C: [[f64; 2]; 2] = [
    [b(0x3fdacfe390c97d6a), b(0xbc51d9792ced423a)],
    [b(0x3fb55555555554c1), b(0xbc40143af34001bd)],
];
// END GENERATED ASYM_C

/// The trailing coefficients of the asymptotic expansion of the fast path.
// BEGIN GENERATED ASYM_Q from lgamma/lgamma.c q (tools/tables)
pub(super) const ASYM_Q: [f64; 5] = [
    b(0xbf66c16c1697de08),
    b(0x3f4a019f47b230fd),
    b(0xbf4380aab821e42e),
    b(0x3f4b617d2c5b5b66),
    b(0xbf5a7fd66a05ccfc),
];
// END GENERATED ASYM_Q
