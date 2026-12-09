// Correctly-rounded tangent function for binary64 value.
//
// Copyright (c) 2022-2025 Paul Zimmermann and Tom Hubrecht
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
// ExNative translated these tables into Rust from src/binary64/tan/tan.c of CORE-MATH at the pinned revision 4531625f19bbc37c122cb3a6d3084c00db98a70a.
// Source map: `T` is `T` (lines 544-565), `PSFAST` is `PSfast` (lines 1097-1102), `PCFAST` is `PCfast` (lines 1108-1113), `PS` is `PS` (lines 1118-1125) and `PC` is `PC` (lines 1130-1137) of tan.c. `S`, `C` and `SC` are in tables_s.rs, tables_c.rs and tables_sc.rs, `Tinv` is in dint_tables.rs.

//! The polynomials and the digits of 1/(2 pi) of `cr_tan`.

use super::dint::{Dint, d};
use crate::b;

/// 1/(2 pi) approximated downwards with precision 1280: `T[i]` is the digit of weight 2^(-64 (i+1)).
// BEGIN GENERATED T from tan/tan.c T (tools/tables)
pub(super) const T: [u64; 20] = [
    0x28be60db9391054a, // i=0
    0x7f09d5f47d4d3770,
    0x36d8a5664f10e410,
    0x7f9458eaf7aef158,
    0x6dc91b8e909374b8,
    0x01924bba82746487, // i=5
    0x3f877ac72c4a69cf,
    0xba208d7d4baed121,
    0x3a671c09ad17df90,
    0x4e64758e60d4ce7d,
    0x272117e2ef7e4a0e, // i=10
    0xc7fe25fff7816603,
    0xfbcbc462d6829b47,
    0xdb4d9fb3c9f2c26d,
    0xd3d18fd9a797fa8b,
    0x5d49eeb1faf97c5e, // i=15
    0xcf41ce7de294a4ba,
    0x9afed7ec47e35742,
    0x1580cc11bf1edaea,
    0xfc33ef0826bd0d87, // i=19
];
// END GENERATED T

/// The degree-7 polynomial with odd coefficients approximating sin2pi(x) for -2^-24 < x < 2^-11+2^-24 with
/// relative error 2^-77.306; the first two entries are the coefficient of degree 1 (h+l).
// BEGIN GENERATED PSFAST from tan/tan.c PSfast (tools/tables)
pub(super) const PSFAST: [f64; 5] = [
    b(0x401921fb54442d18),
    b(0x3cb1a62645446203), // degree 1 (h+l)
    b(0xc044abbce625be53), // degree 3
    b(0x405466bc678d8d63), // degree 5
    b(0xc05331554ca19669), // degree 7
];
// END GENERATED PSFAST

/// The degree-6 polynomial with even coefficients approximating cos2pi(x) for -2^-24 < x < 2^-11+2^-24 with
/// relative error 2^-75.188; the first two entries are the coefficient of degree 0 (h+l).
// BEGIN GENERATED PCFAST from tan/tan.c PCfast (tools/tables)
pub(super) const PCFAST: [f64; 5] = [
    b(0x3ff0000000000000),
    b(0xbb2923015c000000), // degree 0
    b(0xc033bd3cc9be45de), // degree 2
    b(0x40503c1f080ad892), // degree 4
    b(0xc0555a5c590f9e6a), // degree 6
];
// END GENERATED PCFAST

/// The degree-11 polynomial with odd coefficients approximating sin2pi(x) for 0 <= x < 2^-11 with relative
/// error 2^-127.75.
// BEGIN GENERATED PS from tan/tan.c PS (tools/tables)
pub(super) const PS: [Dint; 6] = [
    d(0xc90fdaa22168c234, 0xc4c6628b80dc1cd1, 3, 0), // 1
    d(0xa55de7312df295f5, 0x5dc72f712aa57db4, 6, 1), // 3
    d(0xa335e33bad570e92, 0x3f33be0021aa54d2, 7, 0), // 5
    d(0x9969667315ec2d9d, 0xe59d6ab8509a2025, 7, 1), // 7
    d(0xa83c1a43bf1c6485, 0x7d5f8f76fa7d74ed, 6, 0), // 9
    d(0xf16ab2898eae62f9, 0xa7f0339113b8b3c5, 4, 1), // 11
];
// END GENERATED PS

/// The degree-10 polynomial with even coefficients approximating cos2pi(x) for 0 <= x < 2^-11 with relative
/// error 2^-137.246.
// BEGIN GENERATED PC from tan/tan.c PC (tools/tables)
pub(super) const PC: [Dint; 6] = [
    d(0x8000000000000000, 0x0, 1, 0),                // degree 0
    d(0x9de9e64df22ef2d2, 0x56e26cd9808c1949, 5, 1), // 2
    d(0x81e0f840dad61d9a, 0x9980f00630cb655e, 7, 0), // 4
    d(0xaae9e3f1e5ffcfe2, 0xa508509534006249, 7, 1), // 6
    d(0xf0fa83448dd1e094, 0xe0603ce7044eeba, 6, 0),  // 8
    d(0xd368f6f4207cfe49, 0xec63157807ebffa, 5, 1),  // 10
];
// END GENERATED PC
