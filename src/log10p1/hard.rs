// Correctly rounded log10(1+x) for binary64 values.
//
// Copyright (c) 2022-2025 INRIA and CERN.
// Authors: Paul Zimmermann and Tom Hubrecht.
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
// ExNative translated these tables into Rust from src/binary64/log10p1/log10p1.c of CORE-MATH at the revision pinned in flake.nix.

//! The exceptional cases of the accurate path for large arguments: `(x, h, l)`, the result being `h + l`.

use crate::b;

/// The exceptional cases of the accurate path for large arguments: `(x, h, l)`, the result being `h + l`.
// BEGIN GENERATED HARD from log10p1/log10p1.c T (tools/tables)
pub(super) const HARD: [[f64; 3]; 13] = [
    [
        b(0x4022000000000000),
        b(0x3ff0000000000000),
        b(0x0000000000000000),
    ],
    [
        b(0x412e847e00000000),
        b(0x4018000000000000),
        b(0x0000000000000000),
    ],
    [
        b(0x4058c00000000000),
        b(0x4000000000000000),
        b(0x0000000000000000),
    ],
    [
        b(0x426d1a94a1ffe000),
        b(0x4028000000000000),
        b(0x0000000000000000),
    ],
    [
        b(0x416312cfe0000000),
        b(0x401c000000000000),
        b(0x0000000000000000),
    ],
    [
        b(0x40f869f000000000),
        b(0x4014000000000000),
        b(0x0000000000000000),
    ],
    [
        b(0x42a2309ce53ffe00),
        b(0x402a000000000000),
        b(0x0000000000000000),
    ],
    [
        b(0x4197d783fc000000),
        b(0x4020000000000000),
        b(0x0000000000000000),
    ],
    [
        b(0x40c3878000000000),
        b(0x4010000000000000),
        b(0x0000000000000000),
    ],
    [
        b(0x6fad01b2ef68a124),
        b(0x406cbe37694f4d10),
        b(0xb93812916cee50fa),
    ],
    [
        b(0x430c6bf52633fff8),
        b(0x402e000000000000),
        b(0x0000000000000000),
    ],
    [
        b(0x408f380000000000),
        b(0x4008000000000000),
        b(0x0000000000000000),
    ],
    [
        b(0x4202a05f1ff80000),
        b(0x4024000000000000),
        b(0x0000000000000000),
    ],
];
// END GENERATED HARD
