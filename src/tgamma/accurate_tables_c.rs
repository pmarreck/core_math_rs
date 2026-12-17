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

//! The coefficients of the leading terms of the accurate path (branch 16).

use crate::b;

/// The coefficients of the leading terms of the accurate path (branch 16).
// BEGIN GENERATED CH_16 from tgamma/tgamma.c ch (tools/tables)
pub(super) const CH_16: [f64; 11] = [
    b(0x3ff2e19000000000),
    b(0x3ffa2d2000000000),
    b(0x3ff24ae000000000),
    b(0x3fe12d2000000000),
    b(0x3fc85f0000000000),
    b(0x3fabdc0000000000),
    b(0x3f8ab80000000000),
    b(0x3f66200000000000),
    b(0x3f40000000000000),
    b(0x3f14000000000000),
    b(0x3ef0000000000000),
];
// END GENERATED CH_16

/// The double-double coefficients of the trailing terms of the accurate path (branch 16).
// BEGIN GENERATED CL_16 from tgamma/tgamma.c cl (tools/tables)
pub(super) const CL_16: [[f64; 2]; 29] = [
    [b(0x3e6d0981002b8dcd), b(0xbb00ae8574151114)],
    [b(0x3ec21706a4d09ab8), b(0xbb532b74543eb2be)],
    [b(0x3ed3e8095f4cb656), b(0x3b7bc796acd28761)],
    [b(0x3ed30787fd8e4581), b(0xbb5bd47cf783c039)],
    [b(0x3ed88d7d37321610), b(0xbb720b483cf2643c)],
    [b(0x3ed29e7fefe96787), b(0xbb7298d41fe9bdcc)],
    [b(0x3ec397a3e61f6195), b(0x3b64349a3f7a0168)],
    [b(0xbeb61f8b334d0636), b(0x3b3d10573aa993ac)],
    [b(0x3ecd0cf2ec845cf3), b(0x3b4fb20051e9ebe6)],
    [b(0x3ed000599df4de2b), b(0x3b64d947d89b02cb)],
    [b(0xbecce4c3c64cf0d2), b(0x3b6cc1a5d2dcc154)],
    [b(0x3ebab9d3e2c45b3e), b(0x3b581ef343d36f1f)],
    [b(0x3e8a92575df4eb3b), b(0xbb1fb6784e2f7401)],
    [b(0x3e58842770eab9c5), b(0x3af7b4dc0b29de35)],
    [b(0x3e251ce1cfb60d71), b(0xbab452ce054d3324)],
    [b(0x3df10e17b81bf75e), b(0xba969bfe10efa7f7)],
    [b(0x3db9f556d989db8b), b(0x3a56f1687badbf46)],
    [b(0x3d82ae585ff0ac32), b(0x3a29d8eaa07598e9)],
    [b(0x3d4982eddb5fb2ca), b(0xb9ecde9b5613dc57)],
    [b(0x3d1093c09caa4734), b(0x399fe61a1d516c3e)],
    [b(0x3cd48e5fa5f33d0e), b(0xb959aca6f48cc057)],
    [b(0x3c9861601359014f), b(0x393bdbb28174b55b)],
    [b(0x3c5bb79265fb1f49), b(0x38d9bf33a9bfde0e)],
    [b(0x3c1e4376fea4f434), b(0xb87a0590b281c112)],
    [b(0x3bdfcb050fe822ab), b(0x38306b1825b5f657)],
    [b(0x3ba0173552d965ef), b(0xb7edfebaea36ba1f)],
    [b(0x3b5f79f2fdba95fa), b(0x37f2387fbe549d20)],
    [b(0x3b1e6141ae71b61d), b(0xb7be48646743a55a)],
    [b(0x3adabf8c29cb5e1f), b(0xb74b878f169701f0)],
];
// END GENERATED CL_16

/// The coefficients of the leading terms of the accurate path (branch 8).
// BEGIN GENERATED CH_8 from tgamma/tgamma.c ch (tools/tables)
pub(super) const CH_8: [f64; 10] = [
    b(0x3feb693000000000),
    b(0x3fec823000000000),
    b(0x3fde818000000000),
    b(0x3fc64d8000000000),
    b(0x3fa8fe0000000000),
    b(0x3f86d80000000000),
    b(0x3f61b00000000000),
    b(0x3f38000000000000),
    b(0x3f0c000000000000),
    b(0x3ee0000000000000),
];
// END GENERATED CH_8

/// The double-double coefficients of the trailing terms of the accurate path (branch 8).
// BEGIN GENERATED CL_8 from tgamma/tgamma.c cl (tools/tables)
pub(super) const CL_8: [[f64; 2]; 28] = [
    [b(0x3ec088c57e431647), b(0xbb46a4eee248922d)],
    [b(0x3ec77c5c5a44df36), b(0x3b6147a9a4751800)],
    [b(0xbebabecfde1c8f8a), b(0x3b5c281ee34fa516)],
    [b(0xbec92dc5889bed4b), b(0xbb6c4504cb1edff4)],
    [b(0x3ebdb335a996d732), b(0x3b46a943d5a3ee38)],
    [b(0x3eb7d4ad16dfb134), b(0x3b5b25308daf92e2)],
    [b(0x3ecae97800b1ad43), b(0xbb2e6e6adfab5a3f)],
    [b(0xbeb26020530152b5), b(0xbb4cb5914ec236ed)],
    [b(0x3eb6aa2ec6fc1505), b(0xbaf91abbe5fc37f3)],
    [b(0xbe8e955794a75596), b(0xbb2a281d8cdf613b)],
    [b(0x3eae9b94b4bfa21d), b(0x3b470c89842b623c)],
    [b(0x3e7bc5163ea8ae61), b(0x3b05f2b0982db0e4)],
    [b(0x3e475ca101176aee), b(0xbae3d3c8d67b88cd)],
    [b(0x3e1256e01de80a6e), b(0x3a901efb0d1aa0b1)],
    [b(0x3ddb03432c85360d), b(0xba750127b61d0b1b)],
    [b(0x3da2c0022103ca4c), b(0xba157d736f96e2f0)],
    [b(0x3d68a17e736845f7), b(0x3a0052304d4cb211)],
    [b(0x3d2eb988d0d47704), b(0x39b56226ee7f42a3)],
    [b(0x3cf240d0d29d0683), b(0xb99e50b4b998bd92)],
    [b(0x3cb4b6fc0ddc8c34), b(0x3952eddf425d81f1)],
    [b(0x3c76823099fef7bc), b(0xb8fbfa709d41ba52)],
    [b(0x3c37781aa77eece5), b(0xb8dd720fbe73365b)],
    [b(0x3bf78751cb3ea19f), b(0xb86d54b4d612a2dc)],
    [b(0x3bb6b88eb9b19162), b(0x3844849c0581dc04)],
    [b(0x3b752a72ee02366d), b(0x37f70c849e5bb724)],
    [b(0x3b3310c036e064af), b(0x37c8ab237479da58)],
    [b(0x3af0ea2926b068d3), b(0x3785dbacb91566f6)],
    [b(0x3aabd1a2274b9631), b(0xb734e61e72cd6369)],
];
// END GENERATED CL_8

/// The coefficients of the leading terms of the accurate path (branch 0).
// BEGIN GENERATED CH_0 from tgamma/tgamma.c ch (tools/tables)
pub(super) const CH_0: [f64; 9] = [
    b(0x3ff7437000000000),
    b(0x3ff027b000000000),
    b(0x3fd9548000000000),
    b(0x3fbc558000000000),
    b(0x3f991a0000000000),
    b(0x3f72900000000000),
    b(0x3f47c00000000000),
    b(0x3f1a000000000000),
    b(0x3ef0000000000000),
];
// END GENERATED CH_0

/// The double-double coefficients of the trailing terms of the accurate path (branch 0).
// BEGIN GENERATED CL_0 from tgamma/tgamma.c cl (tools/tables)
pub(super) const CL_0: [[f64; 2]; 26] = [
    [b(0x3ebe7866c657d7e3), b(0xbb5e572c42467bbe)],
    [b(0xbecf681f0f0dd1b2), b(0x3b5214781d931745)],
    [b(0x3ec92b4ede711c8c), b(0xbb4d65c1a367e3ff)],
    [b(0xbea33d0927c13c96), b(0x3b46a79242c63d17)],
    [b(0xbec197f189c3d621), b(0xbb54f1a82289c68f)],
    [b(0xbe97452ecb747727), b(0x3b36005a038b51ac)],
    [b(0xbea51f567dba1e03), b(0x3b217ebe5a14f803)],
    [b(0x3eca5b7e360e27cd), b(0xbb10546204d2b0e6)],
    [b(0xbec2e38e31f63f02), b(0x3b48cc3e369580e9)],
    [b(0x3eb944636ddfd4a1), b(0xbb5cd9abdb0154f7)],
    [b(0x3e858a8314ece20b), b(0x3b288bf6bd13a465)],
    [b(0x3e510884c52a7f12), b(0x3aebc0b448873f4a)],
    [b(0x3e192952062e7eb5), b(0xba9e0b1ce596988a)],
    [b(0x3de172851a4b0c8c), b(0x3a8a5176b6c6c8fc)],
    [b(0x3da6d6671a30ee9a), b(0x3a4e8d5ed2fcfc0e)],
    [b(0x3d6c4e504af0c100), b(0xba0abb82f7703a39)],
    [b(0x3d30b03339bb39c0), b(0xb9c1c99c30af694a)],
    [b(0x3cf2bef701d4a3c5), b(0x399fdee26eac0983)],
    [b(0x3cb42b6f1065ebca), b(0x3942f930bac677fa)],
    [b(0x3c74be839a1e033a), b(0xb9188d939a249a33)],
    [b(0x3c3498c43c164711), b(0xb8d23998cec39776)],
    [b(0x3bf382547c29f33a), b(0xb894738c89c6e5ae)],
    [b(0x3bb21e8ce6614723), b(0xb8577e521e4ba2df)],
    [b(0x3b6f7692bdf0619c), b(0x380d7caee4bdb637)],
    [b(0x3b2cc5367db7cbfc), b(0x37c5edbeed0867be)],
    [b(0x3ae514eb3bdaa622), b(0xb772d38f68d85701)],
];
// END GENERATED CL_0
