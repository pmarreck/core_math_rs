// Correctly-rounded sine of binary32 value.
//
// Copyright (c) 2022-2025 Alexei Sibidanov.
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
// ExNative translated these tables into Rust from src/binary32/sin/sinf.c of CORE-MATH at the revision pinned in flake.nix.

//! The tables of `cr_sinf`.

use crate::b;

/// The coefficients of the cosine polynomial (`b` of `cr_sinf`).
// BEGIN GENERATED B from binary32/sin/sinf.c b (tools/tables)
pub(super) const B: [f64; 4] = [
    b(0x3f93bd3cc9be45dc),
    b(0xbf103c1f081b0833),
    b(0x3e755d3c6fc9ac1f),
    b(0xbdce1d3ff281b40d),
];
// END GENERATED B

/// The coefficients of the sine polynomial (`a` of `cr_sinf`).
// BEGIN GENERATED A from binary32/sin/sinf.c a (tools/tables)
pub(super) const A: [f64; 4] = [
    b(0x3fc921fb54442d17),
    b(0xbf54abbce6256a39),
    b(0x3ec466bc5a518c16),
    b(0xbe232bdc61074ff6),
];
// END GENERATED A

/// The sines of the multiples of pi/16, 32 in all (`tb` of `cr_sinf`).
// BEGIN GENERATED TB from binary32/sin/sinf.c tb (tools/tables)
pub(super) const TB: [f64; 32] = [
    b(0x0000000000000000),
    b(0x3fc8f8b83c69a60b),
    b(0x3fd87de2a6aea963),
    b(0x3fe1c73b39ae68c8),
    b(0x3fe6a09e667f3bcd),
    b(0x3fea9b66290ea1a3),
    b(0x3fed906bcf328d46),
    b(0x3fef6297cff75cb0),
    b(0x3ff0000000000000),
    b(0x3fef6297cff75cb0),
    b(0x3fed906bcf328d46),
    b(0x3fea9b66290ea1a3),
    b(0x3fe6a09e667f3bcd),
    b(0x3fe1c73b39ae68c8),
    b(0x3fd87de2a6aea963),
    b(0x3fc8f8b83c69a60b),
    b(0x0000000000000000),
    b(0xbfc8f8b83c69a60b),
    b(0xbfd87de2a6aea963),
    b(0xbfe1c73b39ae68c8),
    b(0xbfe6a09e667f3bcd),
    b(0xbfea9b66290ea1a3),
    b(0xbfed906bcf328d46),
    b(0xbfef6297cff75cb0),
    b(0xbff0000000000000),
    b(0xbfef6297cff75cb0),
    b(0xbfed906bcf328d46),
    b(0xbfea9b66290ea1a3),
    b(0xbfe6a09e667f3bcd),
    b(0xbfe1c73b39ae68c8),
    b(0xbfd87de2a6aea963),
    b(0xbfc8f8b83c69a60b),
];
// END GENERATED TB

/// The bits of 2/pi, 256 of them, as four 64-bit words, most significant first (`ipi` of `rbig`).
// BEGIN GENERATED IPI from binary32/sin/sinf.c ipi (tools/tables)
pub(super) const IPI: [u64; 4] = [
    0xfe5163abdebbc562,
    0xdb6295993c439041,
    0xfc2757d1f534ddc0,
    0xa2f9836e4e441529,
];
// END GENERATED IPI
