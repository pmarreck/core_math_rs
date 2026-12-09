// Correctly-rounded inverse hyperbolic cosine function for the
//   binary64 floating point format.
//
// Copyright (c) 2023 Alexei Sibidanov.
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
// ExNative translated these tables into Rust from src/binary64/acosh/acosh.c of CORE-MATH at the pinned revision 4531625f19bbc37c122cb3a6d3084c00db98a70a.
// Source map: `B` is `B` (acosh.c lines 134-140), `R1` is `r1` (lines 142-150), `R2` is `r2` (lines 152-160), `L1` is `l1` (lines 162-179) and `L2` is `l2` (lines 181-198).

//! The tables of the fast path of `cr_acosh`.

use crate::b;

/// The coefficients (`c0` and `c1` of the C's struct, in that order) of the
/// linear approximation of the reciprocal that selects `j`.
// BEGIN GENERATED B from acosh/acosh.c B (tools/tables)
pub(super) const B: [(u16, i16); 32] = [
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
// END GENERATED B

/// The first reduction factors: multiples of 2^-5 times 0.5 and so on.
// BEGIN GENERATED R1 from acosh/acosh.c r1 (tools/tables)
pub(super) const R1: [f64; 33] = [
    b(0x3ff0000000000000),
    b(0x3fef507600000000),
    b(0x3feea4b000000000),
    b(0x3fedfc9800000000),
    b(0x3fed581800000000),
    b(0x3fecb72000000000),
    b(0x3fec199c00000000),
    b(0x3feb7f7600000000),
    b(0x3feae8a000000000),
    b(0x3fea550400000000),
    b(0x3fe9c49200000000),
    b(0x3fe9373800000000),
    b(0x3fe8ace600000000),
    b(0x3fe8258a00000000),
    b(0x3fe7a11400000000),
    b(0x3fe71f7600000000),
    b(0x3fe6a09e00000000),
    b(0x3fe6247e00000000),
    b(0x3fe5ab0800000000),
    b(0x3fe5342c00000000),
    b(0x3fe4bfda00000000),
    b(0x3fe44e0800000000),
    b(0x3fe3dea600000000),
    b(0x3fe371a800000000),
    b(0x3fe306fe00000000),
    b(0x3fe29e9e00000000),
    b(0x3fe2387a00000000),
    b(0x3fe1d48800000000),
    b(0x3fe172b800000000),
    b(0x3fe1130200000000),
    b(0x3fe0b55800000000),
    b(0x3fe059b000000000),
    b(0x3fe0000000000000),
];
// END GENERATED R1

/// The second reduction factors.
// BEGIN GENERATED R2 from acosh/acosh.c r2 (tools/tables)
pub(super) const R2: [f64; 33] = [
    b(0x3ff0000000000000),
    b(0x3feffa7400000000),
    b(0x3feff4ea00000000),
    b(0x3fefef6200000000),
    b(0x3fefe9da00000000),
    b(0x3fefe45200000000),
    b(0x3fefdecc00000000),
    b(0x3fefd94600000000),
    b(0x3fefd3c200000000),
    b(0x3fefce3e00000000),
    b(0x3fefc8bc00000000),
    b(0x3fefc33a00000000),
    b(0x3fefbdba00000000),
    b(0x3fefb83a00000000),
    b(0x3fefb2bc00000000),
    b(0x3fefad3e00000000),
    b(0x3fefa7c200000000),
    b(0x3fefa24600000000),
    b(0x3fef9cca00000000),
    b(0x3fef975000000000),
    b(0x3fef91d800000000),
    b(0x3fef8c6000000000),
    b(0x3fef86e800000000),
    b(0x3fef817200000000),
    b(0x3fef7bfe00000000),
    b(0x3fef768a00000000),
    b(0x3fef711600000000),
    b(0x3fef6ba400000000),
    b(0x3fef663200000000),
    b(0x3fef60c200000000),
    b(0x3fef5b5200000000),
    b(0x3fef55e400000000),
    b(0x3fef507600000000),
];
// END GENERATED R2

/// Logarithms of the first reduction factors, as a double-double (low part
/// first, as in the C).
// BEGIN GENERATED L1 from acosh/acosh.c l1 (tools/tables)
pub(super) const L1: [[f64; 2]; 33] = [
    [b(0x0000000000000000), b(0x0000000000000000)],
    [b(0xbd1269e2038315b3), b(0x3f962e4eacd40000)],
    [b(0xbd23f2558bddfc47), b(0x3fa62e3ce7218000)],
    [b(0x3d207ea13c34efb5), b(0x3fb0a2ab6d3ec000)],
    [b(0x3d38f3e77084d3ba), b(0x3fb62e4a86d8c000)],
    [b(0xbd18d92a005f1a7e), b(0x3fbbb9db7062c000)],
    [b(0x3d358239e799bfe5), b(0x3fc0a2b1a22cc000)],
    [b(0xbd3a93fcf5f593b7), b(0x3fc3687f0a298000)],
    [b(0xbd1db4cac32fd2b5), b(0x3fc62e4116b64000)],
    [b(0xbd10e65a92ee0f3b), b(0x3fc8f409e4df6000)],
    [b(0xbd38261383d475f1), b(0x3fcbb9d15001c000)],
    [b(0xbd3359886207513b), b(0x3fce7f9a8c940000)],
    [b(0x3d3811f87496ceb7), b(0x3fd0a2b052ddb000)],
    [b(0x3d34991ec6cb435c), b(0x3fd205955ef73000)],
    [b(0xbd34581abfeb8927), b(0x3fd3687bd9121000)],
    [b(0x3d3cab48f6942703), b(0x3fd4cb5e8f2b5000)],
    [b(0xbd0df2c452fde132), b(0x3fd62e4420e20000)],
    [b(0x3d26109f4fdb74bd), b(0x3fd791292c46a000)],
    [b(0xbd36b95fbdac7696), b(0x3fd8f40af84e7000)],
    [b(0x3d17394fa880cbda), b(0x3fda56ed8f865000)],
    [b(0xbd150b06a94eccab), b(0x3fdbb9d6505b4000)],
    [b(0xbd3be2abf0b38989), b(0x3fdd1cb91e728000)],
    [b(0xbd37d6bf1e34da04), b(0x3fde7f9d139e2000)],
    [b(0xbd3423c1e14de6ed), b(0x3fdfe27db9b0e000)],
    [b(0x3d3c46f1a0efbbc2), b(0x3fe0a2b25060a800)],
    [b(0x3d2834fe4e3e6018), b(0x3fe154244482a000)],
    [b(0x3d16a03d0f02b650), b(0x3fe2059731298800)],
    [b(0x3d3d437056526f30), b(0x3fe2b707145de000)],
    [b(0xbd2a0233728405c5), b(0x3fe3687b0e0b2800)],
    [b(0xbd24dbdda10d2bf1), b(0x3fe419ec5d3f6800)],
    [b(0x3d3f7d0a25d154f2), b(0x3fe4cb5f9fc02000)],
    [b(0x3d315ede4d803b18), b(0x3fe57cd28421a800)],
    [b(0x3d2ef35793c76730), b(0x3fe62e42fefa3800)],
];
// END GENERATED L1

/// Logarithms of the second reduction factors, as a double-double (low part
/// first, as in the C).
// BEGIN GENERATED L2 from acosh/acosh.c l2 (tools/tables)
pub(super) const L2: [[f64; 2]; 33] = [
    [b(0x0000000000000000), b(0x0000000000000000)],
    [b(0x3d35abdac3638e99), b(0x3f4631ec81e00000)],
    [b(0xbd216b8be9bbe239), b(0x3f562fd812700000)],
    [b(0xbd3364c6315542eb), b(0x3f60a25205080000)],
    [b(0x3d2734abe459c900), b(0x3f662dadc1d00000)],
    [b(0x3d30cf8a761431bf), b(0x3f6bb9ff94d00000)],
    [b(0x3d2da2718eb78708), b(0x3f70a2a2def80000)],
    [b(0x3d334ada62c59b93), b(0x3f7368c0fae40000)],
    [b(0x3d3d09ab376682d4), b(0x3f762e58e4f80000)],
    [b(0xbd23cb7b94329211), b(0x3f78f46bd28c0000)],
    [b(0xbd2eec5c297c41d0), b(0x3f7bb9f831200000)],
    [b(0xbd36411b9395d150), b(0x3f7e7fff8f300000)],
    [b(0xbd31c0e59a43053c), b(0x3f80a2c0006e0000)],
    [b(0x3d16506596e077b6), b(0x3f8205bdb6f00000)],
    [b(0x3d3e256bce6faa27), b(0x3f836877c86e0000)],
    [b(0x3ccbd42467b0c8d1), b(0x3f84cb6f55780000)],
    [b(0xbd3c4f92132ff0f0), b(0x3f862e230e8c0000)],
    [b(0xbd380be08bfab390), b(0x3f87911440f60000)],
    [b(0xbd3f0b1319ceb1f7), b(0x3f88f443020a0000)],
    [b(0x3d2a65fcfb8de99b), b(0x3f8a572dbef40000)],
    [b(0x3d14233885d3779c), b(0x3f8bb9d449a60000)],
    [b(0x3d3f46a59e646edb), b(0x3f8d1cb8491c0000)],
    [b(0xbd3c3d2f11c11446), b(0x3f8e7fd9d2aa0000)],
    [b(0x3d27763f78a1e0cc), b(0x3f8fe2b6f9780000)],
    [b(0x3d3b4c37fc60c043), b(0x3f90a2a7c7a50000)],
    [b(0xbd15b8a822859be3), b(0x3f915412ca860000)],
    [b(0xbd3f2d8c9fc06400), b(0x3f92059c90050000)],
    [b(0xbd3e80e79c20378d), b(0x3f92b703f49b0000)],
    [b(0x3d368256e4329bdb), b(0x3f93688a1a8d0000)],
    [b(0x3d37e9741da248c3), b(0x3f9419edc7ba0000)],
    [b(0x3d2e330dccce602b), b(0x3f94cb7034fa0000)],
    [b(0x3ce2f32b5d18eefb), b(0x3f957cd011870000)],
    [b(0xbd1269e2038315b3), b(0x3f962e4eacd40000)],
];
// END GENERATED L2
