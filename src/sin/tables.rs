// Correctly-rounded sine function for binary64 value.
//
// Copyright (c) 2026 Paul Zimmermann and Alexei Sibidanov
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
// ExNative translated these tables into Rust from src/binary64/sin/sin.c of CORE-MATH at the pinned revision 4531625f19bbc37c122cb3a6d3084c00db98a70a.
// Source map: `T` is `_T` (lines 127-149) of sin.c. `U1` and `U2` are in tables_u1.rs and tables_u2.rs.

//! The table of the digits of 1/(2 pi) of the argument reduction of `cr_sin`.

/// `_T` of the C: 1/(2 pi) approximated downwards, `T[i]` being the digit of weight 2^(-64 i); entry 0 is 0.
// BEGIN GENERATED T from sin/sin.c _T (tools/tables)
pub(super) const T: [u64; 20] = [
    0x0000000000000000,
    0x28be60db9391054a, // i=1
    0x7f09d5f47d4d3770,
    0x36d8a5664f10e410,
    0x7f9458eaf7aef158,
    0x6dc91b8e909374b8,
    0x01924bba82746487, // i=6
    0x3f877ac72c4a69cf,
    0xba208d7d4baed121,
    0x3a671c09ad17df90,
    0x4e64758e60d4ce7d,
    0x272117e2ef7e4a0e, // i=11
    0xc7fe25fff7816603,
    0xfbcbc462d6829b47,
    0xdb4d9fb3c9f2c26d,
    0xd3d18fd9a797fa8b,
    0x5d49eeb1faf97c5e, // i=16
    0xcf41ce7de294a4ba,
    0x9afed7ec47e35742,
    0x1580cc11bf1edaea, // i=19 (only used in reduce_large_acc)
                        // 0xfc33ef0826bd0d87, // i=20 (unused)
];
// END GENERATED T
