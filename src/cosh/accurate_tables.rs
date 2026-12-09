// Correctly rounded hyperbolic cosine for binary64 values.
//
// Copyright (c) 2023-2025 Alexei Sibidanov <sibid@uvic.ca>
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
// ExNative translated this table into Rust from src/binary64/cosh/cosh.c of CORE-MATH at the pinned revision 4531625f19bbc37c122cb3a6d3084c00db98a70a.
// Source map: `DB` is `db` of as_cosh_database (cosh.c lines 120-142).

//! The exceptional cases of `cr_cosh`.

use crate::b;

/// The arguments for which the accurate path of `cr_cosh` cannot decide the
/// rounding, in increasing order, with cosh(x) as a sum of two doubles
/// (x, high part, low part).
// BEGIN GENERATED DB from cosh/cosh.c db (tools/tables)
pub(super) const DB: [[f64; 3]; 21] = [
    [
        b(0x3fb9a5e3cbe1985e),
        b(0x3ff01492f72f984b),
        b(0xb940000000000000),
    ],
    [
        b(0x3fc52a11832e847d),
        b(0x3ff0381e68cac923),
        b(0x3970000000000000),
    ],
    [
        b(0x3fcbf0305e2c6c37),
        b(0x3ff061f4c39e16f2),
        b(0x3940000000000000),
    ],
    [
        b(0x3fd17326ffc09f68),
        b(0x3ff099318a43ac80),
        b(0x3970000000000000),
    ],
    [
        b(0x3fd3d27bf16d8bdb),
        b(0x3ff0c6091056e06a),
        b(0xb940000000000000),
    ],
    [
        b(0x3fe03923f2b47c07),
        b(0x3ff219c1989e3373),
        b(0xbc90000000000000),
    ],
    [
        b(0x3fea6031cd5f93ba),
        b(0x3ff5bff041b260fe),
        b(0xb940000000000000),
    ],
    [
        b(0x3ff104b648f113a1),
        b(0x3ff9efdca62b700a),
        b(0xb920000000000000),
    ],
    [
        b(0x3ff1585720f35cd9),
        b(0x3ffa5bf3acfde4b2),
        b(0x3960000000000000),
    ],
    [
        b(0x3ffe9cc7ed2e1a7e),
        b(0x400bb0ff220d8eb5),
        b(0xbca0000000000000),
    ],
    [
        b(0x40043180ea854696),
        b(0x40191f1122b6b63a),
        b(0x3990000000000000),
    ],
    [
        b(0x401725811dcf6782),
        b(0x40645ea160ddc71f),
        b(0xb9b0000000000000),
    ],
    [
        b(0x4025afd56f7d565b),
        b(0x40d8ff8e0ccea7c0),
        b(0x3a50000000000000),
    ],
    [
        b(0x402759a2ad4c4d56),
        b(0x40ecb62eec26bd78),
        b(0xba30000000000000),
    ],
    [
        b(0x4027fce95ea5c653),
        b(0x40f3bf8009648dc0),
        b(0x3a70000000000000),
    ],
    [
        b(0x403743d5609348ac),
        b(0x41f7a87a8bb7fa28),
        b(0xbe90000000000000),
    ],
    [
        b(0x404e07e71bfcf06f),
        b(0x45491ec4412c344f),
        b(0x3e70000000000000),
    ],
    [
        b(0x4056474c604cc0d7),
        b(0x47e7a8f65ad009bd),
        b(0xc130000000000000),
    ],
    [
        b(0x40654cd1fea7663a),
        b(0x4f3c90810d354618),
        b(0x4860000000000000),
    ],
    [
        b(0x4072da9e5e6af0b0),
        b(0x5b127d6fe867d6f6),
        b(0x5480000000000000),
    ],
    [
        b(0x407d6479eba7c971),
        b(0x6a462a88613629b6),
        b(0xe370000000000000),
    ],
];
// END GENERATED DB
