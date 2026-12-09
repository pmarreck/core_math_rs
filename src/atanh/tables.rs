// Correctly-rounded inverse hyperbolic tangent function for binary64.
//
// Copyright (c) 2023-2025 Alexei Sibidanov <sibid@uvic.ca>.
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
// ExNative translated these tables into Rust from src/binary64/atanh/atanh.c of CORE-MATH at the pinned revision 4531625f19bbc37c122cb3a6d3084c00db98a70a.
// Source map: `B` is `B` (atanh.c lines 229-235), `R1` is `r1` (lines 236-244), `R2` is `r2` (lines 245-253), `L1` is `l1` (lines 254-271) and `L2` is `l2` (lines 272-289).

//! The tables of the fast path of `cr_atanh`.

use crate::b;

/// The coefficients (`c0` and `c1` of the C's struct, in that order) of the
/// linear approximation of the reciprocal that selects `j`.
// BEGIN GENERATED B from atanh/atanh.c B (tools/tables)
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
// BEGIN GENERATED R1 from atanh/atanh.c r1 (tools/tables)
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
// BEGIN GENERATED R2 from atanh/atanh.c r2 (tools/tables)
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
// BEGIN GENERATED L1 from atanh/atanh.c l1 (tools/tables)
pub(super) const L1: [[f64; 2]; 33] = [
    [b(0x0000000000000000), b(0x0000000000000000)],
    [b(0xbe4532c1269e2038), b(0x3f862e5000000000)],
    [b(0x3e4ce42d81b54e84), b(0x3f962e3c00000000)],
    [b(0xbe525826f815ec3d), b(0x3fa0a2ac00000000)],
    [b(0x3e50db1b1e7cee11), b(0x3fa62e4a00000000)],
    [b(0xbe51f3a8c6c95003), b(0x3fabb9dc00000000)],
    [b(0xbe5774cd4fb8c30d), b(0x3fb0a2b200000000)],
    [b(0x3e2452e56c030a0a), b(0x3fb3687f00000000)],
    [b(0x3e36b63c4966a79a), b(0x3fb62e4100000000)],
    [b(0xbe3b20a21ccb525e), b(0x3fb8f40a00000000)],
    [b(0x3e54006cfb3d8f85), b(0x3fbbb9d100000000)],
    [b(0xbe5cdb026b310c41), b(0x3fbe7f9b00000000)],
    [b(0xbe569124fdc0f16d), b(0x3fc0a2b080000000)],
    [b(0xbe5084656cdc2727), b(0x3fc2059580000000)],
    [b(0xbe5376fa8b0357fd), b(0x3fc3687c00000000)],
    [b(0x3e3e56ae55a47b4a), b(0x3fc4cb5e80000000)],
    [b(0x3e5070ff8834eeb4), b(0x3fc62e4400000000)],
    [b(0x3e5623516109f4fe), b(0x3fc7912900000000)],
    [b(0xbe2ec656b95fbdac), b(0x3fc8f40b00000000)],
    [b(0x3e3f0ca2e729f510), b(0x3fca56ed80000000)],
    [b(0xbe57d260a858354a), b(0x3fcbb9d680000000)],
    [b(0x3e4e7279075503d3), b(0x3fcd1cb900000000)],
    [b(0x3e439e1a0a503873), b(0x3fce7f9d00000000)],
    [b(0x3e5cd86d7b87c3d6), b(0x3fcfe27d80000000)],
    [b(0x3e5060ab88de341e), b(0x3fd0a2b240000000)],
    [b(0x3e320a860d3f9390), b(0x3fd1542440000000)],
    [b(0xbe4dacee95fc2f10), b(0x3fd2059740000000)],
    [b(0x3e545de3a86e0aca), b(0x3fd2b70700000000)],
    [b(0x3e4c164cbfb991af), b(0x3fd3687b00000000)],
    [b(0x3e5d3f66b24225ef), b(0x3fd419ec40000000)],
    [b(0x3e5fc023efa144ba), b(0x3fd4cb5f80000000)],
    [b(0x3e3086a8af6f26c0), b(0x3fd57cd280000000)],
    [b(0xbe105c610ca86c39), b(0x3fd62e4300000000)],
];
// END GENERATED L1

/// Logarithms of the second reduction factors, as a double-double (low part
/// first, as in the C).
// BEGIN GENERATED L2 from atanh/atanh.c l2 (tools/tables)
pub(super) const L2: [[f64; 2]; 33] = [
    [b(0x0000000000000000), b(0x0000000000000000)],
    [b(0xbe337e152a129e4e), b(0x3f36320000000000)],
    [b(0xbe53f6c916b8be9c), b(0x3f46300000000000)],
    [b(0x3e520505936739d5), b(0x3f50a24000000000)],
    [b(0xbe523e2e8cb541ba), b(0x3f562dc000000000)],
    [b(0xbdfacb7983ac4f5e), b(0x3f5bba0000000000)],
    [b(0x3e36f7c7689c63ae), b(0x3f60a2a000000000)],
    [b(0x3e1f5ca695b4c58b), b(0x3f6368c000000000)],
    [b(0xbe4c6c18bd953226), b(0x3f662e6000000000)],
    [b(0x3e57a516c34846bd), b(0x3f68f46000000000)],
    [b(0xbe4f3b83dd8b8530), b(0x3f6bba0000000000)],
    [b(0xbe0c3459046e4e57), b(0x3f6e800000000000)],
    [b(0x3d9b5c7e34cb79f6), b(0x3f70a2c000000000)],
    [b(0xbe42487e9af9a692), b(0x3f7205c000000000)],
    [b(0x3e5f21bbc4ad79ce), b(0x3f73687000000000)],
    [b(0xbe2550ffc857b731), b(0x3f74cb7000000000)],
    [b(0x3e487458ec1b7b34), b(0x3f762e2000000000)],
    [b(0x3e5103d4fe83ee81), b(0x3f77911000000000)],
    [b(0x3e4810483d3b398c), b(0x3f78f44000000000)],
    [b(0xbe42085cb340608e), b(0x3f7a573000000000)],
    [b(0x3e512698a119c42f), b(0x3f7bb9d000000000)],
    [b(0xbe5edb8c172b4c33), b(0x3f7d1cc000000000)],
    [b(0xbe58b55b87a5e238), b(0x3f7e7fe000000000)],
    [b(0x3e5be5e17763f78a), b(0x3f7fe2b000000000)],
    [b(0xbe1c2d496790073e), b(0x3f80a2a800000000)],
    [b(0x3e56542f523abeec), b(0x3f81541000000000)],
    [b(0xbe5b7fdbe5b193f8), b(0x3f8205a000000000)],
    [b(0x3e5fa4d42fe30c7c), b(0x3f82b70000000000)],
    [b(0x3e50d46ad04adc86), b(0x3f83688800000000)],
    [b(0xbe51c22d02d17c4c), b(0x3f8419f000000000)],
    [b(0x3e1a7d1e330dccce), b(0x3f84cb7000000000)],
    [b(0x3e0187025e656ba3), b(0x3f857cd000000000)],
    [b(0xbe4532c1269e2038), b(0x3f862e5000000000)],
];
// END GENERATED L2
