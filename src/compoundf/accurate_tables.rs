// Correctly-rounded compound function for binary32 values.
//
// Copyright (c) 2022-2025 Alexei Sibidanov and Paul Zimmermann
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
// ExNative translated these tables into Rust from src/binary32/compound/compoundf.c of CORE-MATH at the revision pinned in flake.nix.

//! The powers 2^(29-i) that divide a number by 2^e (`scale` of `log2p1_accurate`).

use crate::b;

/// The powers 2^(29-i) that divide a number by 2^e (`scale` of `log2p1_accurate`).
// BEGIN GENERATED SCALE from binary32/compound/compoundf.c scale (tools/tables)
pub(super) const SCALE: [f64; 158] = [
    b(0x41c0000000000000),
    b(0x41b0000000000000),
    b(0x41a0000000000000),
    b(0x4190000000000000),
    b(0x4180000000000000),
    b(0x4170000000000000),
    b(0x4160000000000000),
    b(0x4150000000000000),
    b(0x4140000000000000),
    b(0x4130000000000000),
    b(0x4120000000000000),
    b(0x4110000000000000),
    b(0x4100000000000000),
    b(0x40f0000000000000),
    b(0x40e0000000000000),
    b(0x40d0000000000000),
    b(0x40c0000000000000),
    b(0x40b0000000000000),
    b(0x40a0000000000000),
    b(0x4090000000000000),
    b(0x4080000000000000),
    b(0x4070000000000000),
    b(0x4060000000000000),
    b(0x4050000000000000),
    b(0x4040000000000000),
    b(0x4030000000000000),
    b(0x4020000000000000),
    b(0x4010000000000000),
    b(0x4000000000000000),
    b(0x3ff0000000000000),
    b(0x3fe0000000000000),
    b(0x3fd0000000000000),
    b(0x3fc0000000000000),
    b(0x3fb0000000000000),
    b(0x3fa0000000000000),
    b(0x3f90000000000000),
    b(0x3f80000000000000),
    b(0x3f70000000000000),
    b(0x3f60000000000000),
    b(0x3f50000000000000),
    b(0x3f40000000000000),
    b(0x3f30000000000000),
    b(0x3f20000000000000),
    b(0x3f10000000000000),
    b(0x3f00000000000000),
    b(0x3ef0000000000000),
    b(0x3ee0000000000000),
    b(0x3ed0000000000000),
    b(0x3ec0000000000000),
    b(0x3eb0000000000000),
    b(0x3ea0000000000000),
    b(0x3e90000000000000),
    b(0x3e80000000000000),
    b(0x3e70000000000000),
    b(0x3e60000000000000),
    b(0x3e50000000000000),
    b(0x3e40000000000000),
    b(0x3e30000000000000),
    b(0x3e20000000000000),
    b(0x3e10000000000000),
    b(0x3e00000000000000),
    b(0x3df0000000000000),
    b(0x3de0000000000000),
    b(0x3dd0000000000000),
    b(0x3dc0000000000000),
    b(0x3db0000000000000),
    b(0x3da0000000000000),
    b(0x3d90000000000000),
    b(0x3d80000000000000),
    b(0x3d70000000000000),
    b(0x3d60000000000000),
    b(0x3d50000000000000),
    b(0x3d40000000000000),
    b(0x3d30000000000000),
    b(0x3d20000000000000),
    b(0x3d10000000000000),
    b(0x3d00000000000000),
    b(0x3cf0000000000000),
    b(0x3ce0000000000000),
    b(0x3cd0000000000000),
    b(0x3cc0000000000000),
    b(0x3cb0000000000000),
    b(0x3ca0000000000000),
    b(0x3c90000000000000),
    b(0x3c80000000000000),
    b(0x3c70000000000000),
    b(0x3c60000000000000),
    b(0x3c50000000000000),
    b(0x3c40000000000000),
    b(0x3c30000000000000),
    b(0x3c20000000000000),
    b(0x3c10000000000000),
    b(0x3c00000000000000),
    b(0x3bf0000000000000),
    b(0x3be0000000000000),
    b(0x3bd0000000000000),
    b(0x3bc0000000000000),
    b(0x3bb0000000000000),
    b(0x3ba0000000000000),
    b(0x3b90000000000000),
    b(0x3b80000000000000),
    b(0x3b70000000000000),
    b(0x3b60000000000000),
    b(0x3b50000000000000),
    b(0x3b40000000000000),
    b(0x3b30000000000000),
    b(0x3b20000000000000),
    b(0x3b10000000000000),
    b(0x3b00000000000000),
    b(0x3af0000000000000),
    b(0x3ae0000000000000),
    b(0x3ad0000000000000),
    b(0x3ac0000000000000),
    b(0x3ab0000000000000),
    b(0x3aa0000000000000),
    b(0x3a90000000000000),
    b(0x3a80000000000000),
    b(0x3a70000000000000),
    b(0x3a60000000000000),
    b(0x3a50000000000000),
    b(0x3a40000000000000),
    b(0x3a30000000000000),
    b(0x3a20000000000000),
    b(0x3a10000000000000),
    b(0x3a00000000000000),
    b(0x39f0000000000000),
    b(0x39e0000000000000),
    b(0x39d0000000000000),
    b(0x39c0000000000000),
    b(0x39b0000000000000),
    b(0x39a0000000000000),
    b(0x3990000000000000),
    b(0x3980000000000000),
    b(0x3970000000000000),
    b(0x3960000000000000),
    b(0x3950000000000000),
    b(0x3940000000000000),
    b(0x3930000000000000),
    b(0x3920000000000000),
    b(0x3910000000000000),
    b(0x3900000000000000),
    b(0x38f0000000000000),
    b(0x38e0000000000000),
    b(0x38d0000000000000),
    b(0x38c0000000000000),
    b(0x38b0000000000000),
    b(0x38a0000000000000),
    b(0x3890000000000000),
    b(0x3880000000000000),
    b(0x3870000000000000),
    b(0x3860000000000000),
    b(0x3850000000000000),
    b(0x3840000000000000),
    b(0x3830000000000000),
    b(0x3820000000000000),
    b(0x3810000000000000),
    b(0x3800000000000000),
    b(0x37f0000000000000),
];
// END GENERATED SCALE

/// The polynomial of the accurate logarithm (`P2` of `p2`).
// BEGIN GENERATED P2 from binary32/compound/compoundf.c P2 (tools/tables)
pub(super) const P2: [f64; 18] = [
    b(0x3ff71547652b82fe),
    b(0x3c7777d0ffda0d80), // degree 1 (0, 1)
    b(0xbfe71547652b82fe),
    b(0xbc6777d0fd20b49c), // degree 2 (2, 3)
    b(0x3fdec709dc3a03fd),
    b(0x3c7d27f05171b74a), // degree 3 (4, 5)
    b(0xbfd71547652b82fe),
    b(0xbc57814e70b828b0), // degree 4 (6, 7)
    b(0x3fd2776c50ef9bfe),
    b(0x3c7e4f63e12bff83), // degree 5 (8, 9)
    b(0xbfcec709dc3a03f4), // degree 6 (10)
    b(0x3fca61762a7adecc), // degree 7 (11)
    b(0xbfc71547652d8849), // degree 8 (12)
    b(0x3fc484b13d7e7029), // degree 9 (13)
    b(0xbfc2776c1b2a40fd), // degree 10 (14)
    b(0x3fc0c9a80f9b7c1c), // degree 11 (15)
    b(0xbfbecc6801121200), // degree 12 (16)
    b(0x3fbc6e4b91fd10e5), // degree 13 (17)
];
// END GENERATED P2

/// The polynomial of the accurate exponential (`Q2` of `q2`).
// BEGIN GENERATED Q2 from binary32/compound/compoundf.c Q2 (tools/tables)
pub(super) const Q2: [f64; 12] = [
    b(0x3ff0000000000000), // degree 0 (index 0)
    b(0x3fe62e42fefa39ef),
    b(0x3c7abc9d45534d06), // degree 1 (1,2)
    b(0x3fcebfbdff82c58f),
    b(0xbc65e4383cf9ddf7), // degree 2 (3,4)
    b(0x3fac6b08d704a0c0),
    b(0xbc46cbc55586c8f1), // degree 3 (5,6)
    b(0x3f83b2ab6fba4e77), // degree 4 (7)
    b(0x3f55d87fe789aec5), // degree 5 (8)
    b(0x3f2430912f879daa), // degree 6 (9)
    b(0x3eeffcc774b2367a), // degree 7 (10)
    b(0x3eb62c017b9bdfe6), // degree 8 (11)
];
// END GENERATED Q2

/// The error bounds of the rounding test of the accurate path (`Err` of `exp2_2`).
// BEGIN GENERATED ERR from binary32/compound/compoundf.c Err (tools/tables)
pub(super) const ERR: [f64; 2] = [
    b(0x3abb100000000000), // 2^-83.242 < 0x1.b1p-84
    b(0x3a0ed00000000000), // error bound in the small case
];
// END GENERATED ERR

/// For 1 <= y <= 15, the largest odd m such that m^y fits in 25 bits (`xmax` of `is_exact_or_midpoint`).
// BEGIN GENERATED XMAX from binary32/compound/compoundf.c xmax (tools/tables)
pub(super) const XMAX: [u64; 16] = [
    0x0000000000000000,
    0x0000000000ffffff,
    0x000000000000169f,
    0x0000000000000141,
    0x000000000000004b,
    0x000000000000001f,
    0x0000000000000011,
    0x000000000000000b,
    0x0000000000000007,
    0x0000000000000005,
    0x0000000000000005,
    0x0000000000000003,
    0x0000000000000003,
    0x0000000000000003,
    0x0000000000000003,
    0x0000000000000003,
];
// END GENERATED XMAX
