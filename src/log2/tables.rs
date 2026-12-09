// Correctly rounded base-2 logarithm of binary64 values.
//
// Copyright (c) 2023-2026 Alexei Sibidanov <sibid@uvic.ca>.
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
// ExNative translated these tables into Rust from src/binary64/log2/log2.c of CORE-MATH at the pinned revision 4531625f19bbc37c122cb3a6d3084c00db98a70a.

//! The tables of the fast path of `cr_log2`.

use crate::b;

/// The C's `struct {ushort c0; short c1;}` as (`c0`, `c1`).
// BEGIN GENERATED B from log2/log2.c B (tools/tables)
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

// BEGIN GENERATED R1 from log2/log2.c r1 (tools/tables)
pub(super) const R1: [f64; 33] = [
    b(0x3ff7154800000000),
    b(0x3ff696af49200000),
    b(0x3ff61ab3fb680000),
    b(0x3ff5a18441680000),
    b(0x3ff52adadb480000),
    b(0x3ff4b6b7c9080000),
    b(0x3ff4451b0aa80000),
    b(0x3ff3d5ed8ae00000),
    b(0x3ff3691834680000),
    b(0x3ff2fe9b07400000),
    b(0x3ff2967603680000),
    b(0x3ff2307afe500000),
    b(0x3ff1cca9f7f80000),
    b(0x3ff16b02f0600000),
    b(0x3ff10b85e7880000),
    b(0x3ff0ae04b2e00000),
    b(0x3ff0527f52680000),
    b(0x3feff1eb8c400000),
    b(0x3fef42a1f1800000),
    b(0x3fee9721d4900000),
    b(0x3fedef6b35700000),
    b(0x3fed4b21bf000000),
    b(0x3fecaa739bd00000),
    b(0x3fec0d32a1500000),
    b(0x3feb735ecf800000),
    b(0x3feadcc9fbd00000),
    b(0x3fea497426400000),
    b(0x3fe9b92f24400000),
    b(0x3fe92c2920600000),
    b(0x3fe8a205c5800000),
    b(0x3fe81af33e300000),
    b(0x3fe796c35fe00000),
    b(0x3fe7154800000000),
];
// END GENERATED R1

// BEGIN GENERATED R2 from log2/log2.c r2 (tools/tables)
pub(super) const R2: [f64; 33] = [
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
// END GENERATED R2

// BEGIN GENERATED L1 from log2/log2.c l1 (tools/tables)
pub(super) const L1: [[f64; 2]; 33] = [
    [b(0x0000000000000000), b(0x0000000000000000)],
    [b(0x3e51435edc775b51), b(0x3f9ffe3800000000)],
    [b(0x3e5c8f1cbf9e4073), b(0x3fb000bc00000000)],
    [b(0xbe57bf30fa53957b), b(0x3fb7ff9400000000)],
    [b(0x3e4674d30b6276ed), b(0x3fbfffa600000000)],
    [b(0x3e399fcf0d796ace), b(0x3fc4000580000000)],
    [b(0xbe55ffd8b92706d2), b(0x3fc7ffe500000000)],
    [b(0x3e5bef90bc5a116d), b(0x3fcbffc300000000)],
    [b(0x3e5fca73b3d53f0d), b(0x3fcffffd00000000)],
    [b(0xbe441024e560e04e), b(0x3fd2000d00000000)],
    [b(0x3e5484024fad8461), b(0x3fd3ffcc00000000)],
    [b(0x3e52d9ab90ba7694), b(0x3fd5ffe180000000)],
    [b(0xbe52c998ea30ba7b), b(0x3fd80013c0000000)],
    [b(0xbe475fc8682f918e), b(0x3fda0024c0000000)],
    [b(0xbe5f02f268a85fb8), b(0x3fdbffd300000000)],
    [b(0xbe450030ea7fae4b), b(0x3fddffd7c0000000)],
    [b(0xbe3bffb8da5b849d), b(0x3fdffff980000000)],
    [b(0x3e3f71993ff95475), b(0x3fe0fffd40000000)],
    [b(0x3e288028e67f78fa), b(0x3fe20010c0000000)],
    [b(0x3e5f915f5a0b4e89), b(0x3fe30018a0000000)],
    [b(0x3e1c2fe288f968f8), b(0x3fe3fff480000000)],
    [b(0x3e57375a75ae0837), b(0x3fe5001300000000)],
    [b(0x3e291e48be920323), b(0x3fe6000ea0000000)],
    [b(0x3e2ee7bc0d39a3db), b(0x3fe7001120000000)],
    [b(0xbe2899e2ac5f778c), b(0x3fe7fffb40000000)],
    [b(0x3e5f1f20176130a7), b(0x3fe8fffae0000000)],
    [b(0x3e403fc59d34a4f3), b(0x3fe9fff1e0000000)],
    [b(0xbdf68722010e4653), b(0x3feb0012a0000000)],
    [b(0xbe558783d505a6ec), b(0x3febffeb80000000)],
    [b(0x3e4b212ab9f8d51d), b(0x3fed0004e0000000)],
    [b(0xbe5b3ecd767be776), b(0x3fedffeb20000000)],
    [b(0x3e4b1ad41f07fc10), b(0x3feeffd520000000)],
    [b(0x0000000000000000), b(0x3ff0000000000000)],
];
// END GENERATED L1

// BEGIN GENERATED L2 from log2/log2.c l2 (tools/tables)
pub(super) const L2: [[f64; 2]; 33] = [
    [b(0x0000000000000000), b(0x0000000000000000)],
    [b(0xbe4e2b19f9c7b840), b(0x3f500e4000000000)],
    [b(0xbe4b1d68137631fe), b(0x3f5ff10000000000)],
    [b(0xbe4aa92227513fc3), b(0x3f68026000000000)],
    [b(0xbe452918e3ab6f5e), b(0x3f6ff68000000000)],
    [b(0x3e41a0b9b9010a9c), b(0x3f74019000000000)],
    [b(0x3e509b87f57867ec), b(0x3f77fd0000000000)],
    [b(0xbe33d6b70c673be6), b(0x3f7c04c000000000)],
    [b(0x3e476d340a6780ab), b(0x3f8000c800000000)],
    [b(0x3e5e4181e37d9e05), b(0x3f81ff8800000000)],
    [b(0xbe48c181f042b901), b(0x3f83fea800000000)],
    [b(0x3e49890ae7761d66), b(0x3f85fe1800000000)],
    [b(0xbe555977ae613d5f), b(0x3f87fde800000000)],
    [b(0x3e4c75f49acf5e56), b(0x3f89fe0800000000)],
    [b(0xbe3e1fc84d0d42bc), b(0x3f8bfe8800000000)],
    [b(0xbe55ab8a182ed279), b(0x3f8dff6000000000)],
    [b(0xbe5b389a7d8a21d9), b(0x3f90004800000000)],
    [b(0xbe57376f1a891fa5), b(0x3f91010c00000000)],
    [b(0xbe30915581b87a8a), b(0x3f91ff1000000000)],
    [b(0x3e4b7f2eaa894fca), b(0x3f93002c00000000)],
    [b(0xbe5f8c41bdd38c23), b(0x3f93fe8c00000000)],
    [b(0x3e304ffb1f3c8215), b(0x3f95000000000000)],
    [b(0x3e5a398ccf2b137d), b(0x3f95feb400000000)],
    [b(0x3e5373b5bce07f39), b(0x3f97008400000000)],
    [b(0xbe4e42040fd9d454), b(0x3f97ff9400000000)],
    [b(0x3e4ea00eb5770526), b(0x3f98fecc00000000)],
    [b(0xbe53e2002bb54bb8), b(0x3f9a012400000000)],
    [b(0x3e5797ec835db8d3), b(0x3f9b00b400000000)],
    [b(0x3e3bdcd45fedd285), b(0x3f9c007400000000)],
    [b(0xbe333b8f09d1a210), b(0x3f9d006000000000)],
    [b(0xbe458937a8eea36f), b(0x3f9e007800000000)],
    [b(0xbe43e76203ff54cd), b(0x3f9f00bc00000000)],
    [b(0xbe16560f19fc3f41), b(0x3fa0009600000000)],
];
// END GENERATED L2
