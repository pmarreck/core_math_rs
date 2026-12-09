// Correctly rounded hyperbolic tangent function for binary64 values.
//
// Copyright (c) 2023-2026 Alexei Sibidanov, Cyprien Peignier, Paul Zimmermann
//
// Alexei Sibidanov designed the original algorithm, while Cyprien Peignier and
// Paul Zimmermann extended the fma formula for |x0| <= 0x1.d12ed0af1a27fp-27,
// and improved the minimax polynomial for x0 <= |x| < 0.25.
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
// ExNative translated this table into Rust from src/binary64/tanh/tanh.c of CORE-MATH at the pinned revision 4531625f19bbc37c122cb3a6d3084c00db98a70a.
// Source map: `DB` is `db` of as_tanh_database (tanh.c lines 150-163).

//! The exceptional cases of `cr_tanh`.

use crate::b;

/// The arguments for which the accurate path of `cr_tanh` cannot decide the
/// rounding, in increasing order, with tanh(x) as a sum of two doubles
/// (x, high part, low part).
// BEGIN GENERATED DB from tanh/tanh.c db (tools/tables)
pub(super) const DB: [[f64; 3]; 12] = [
    [
        b(0x3fcac343b179fec4),
        b(0x3fca612499c53078),
        b(0x3c60000000000000),
    ],
    [
        b(0x3fd00764a988bf73),
        b(0x3fcf676484c0703b),
        b(0xb970000000000000),
    ],
    [
        b(0x3fd17d1e8a63711f),
        b(0x3fd110e96a6c2d96),
        b(0xb960000000000000),
    ],
    [
        b(0x3fd291c601a05276),
        b(0x3fd210b7d0c03743),
        b(0x3c70000000000000),
    ],
    [
        b(0x3fd36f33d51c264d),
        b(0x3fd2dbb7b1c91363),
        b(0xb950000000000000),
    ],
    [
        b(0x3fd43eaea23649c3),
        b(0x3fd39877ed028641),
        b(0xbc80000000000000),
    ],
    [
        b(0x3fdd88d7550b2826),
        b(0x3fdb9a3637366afd),
        b(0x3c70000000000000),
    ],
    [
        b(0x3fde611aa58ab608),
        b(0x3fdc493dc899e4a6),
        b(0xbc80000000000000),
    ],
    [
        b(0x3fe01efe7ac8c15d),
        b(0x3fddc3fe1b524821),
        b(0xb970000000000000),
    ],
    [
        b(0x3fe1005ec0bccabb),
        b(0x3fdf20b1c8557ded),
        b(0xbc80000000000000),
    ],
    [
        b(0x3fe33dfeb0fa4bfe),
        b(0x3fe1372f9ee76e99),
        b(0x3c80000000000000),
    ],
    [
        b(0x3fe49f24ac5cac35),
        b(0x3fe22c495ff06104),
        b(0xb970000000000000),
    ],
];
// END GENERATED DB
