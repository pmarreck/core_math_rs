// Correctly-rounded true gamma function for binary64 value.
//
// Copyright (c) 2024 Alexei Sibidanov <sibid@uvic.ca>.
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
// ExNative translated these tables into Rust from src/binary64/tgamma/tgamma.c of CORE-MATH at the revision pinned in flake.nix.

//! The double-double coefficients of the accurate path for |x| < 1/4.

use crate::b;

/// The double-double coefficients of the accurate path for |x| < 1/4.
// BEGIN GENERATED CC_SMALL from tgamma/tgamma.c cc (tools/tables)
pub(super) const CC_SMALL: [[f64; 2]; 28] = [
    [b(0xbfe2788cfc6fb619), b(0x3c56cb90701fbfba)],
    [b(0x3fefa658c23b1578), b(0x3c8dd92b465a81dd)],
    [b(0xbfed0a118f324b63), b(0x3c53a4f48373c073)],
    [b(0x3fef6a51055096b5), b(0x3c7fabe4f73da654)],
    [b(0xbfef6c80ec38b67b), b(0x3c8c9fc797e7567e)],
    [b(0x3fefc7e0a6eb310b), b(0xbc5042340fb21e2f)],
    [b(0xbfefdf3f157b7a39), b(0xbc86fd12a61ae3a9)],
    [b(0x3feff07b5a17ff6c), b(0xbc89b8f7ad70e4bc)],
    [b(0xbfeff803d68a0bd4), b(0x3c4ed4f2b2dcc156)],
    [b(0x3feffc0841d585a3), b(0xbc87089ffbe760f0)],
    [b(0xbfeffe018c484f48), b(0x3c8f8a632e2ff912)],
    [b(0x3fefff00b768f1c4), b(0x3c750de70bb4e28b)],
    [b(0xbfefff8035584df4), b(0xbc8aae8f6d8b868d)],
    [b(0x3fefffc012f95019), b(0x3c8d26498825213d)],
    [b(0xbfefffe0062afaf7), b(0x3c8ef9359641ed4b)],
    [b(0x3feffff002146fec), b(0x3c81ce6548eaa3c0)],
    [b(0xbfeffff800af4ca8), b(0x3c767121c2223cb7)],
    [b(0x3feffffc0037a50d), b(0xbc67c2694e8ff6af)],
    [b(0xbfeffffe00676ecc), b(0xbc82563151dfa334)],
    [b(0x3fefffff00ac53bf), b(0x3c83effd975c6fec)],
    [b(0xbfefffff72b5b5d1), b(0x3c8fb25bd33b12e8)],
    [b(0x3fefffffa828c9f3), b(0x3c85fde8ff2fb275)],
    [b(0xbff00000bc9c338d), b(0xbc77ced37913c915)],
    [b(0x3ff000014750b54c), b(0x3c9980564dfb043c)],
    [b(0xbfefffdabf3f1dfb), b(0xbc8e34acb3149e71)],
    [b(0x3fefffc7cf7439c3), b(0xbc82599c887c744a)],
    [b(0xbff001452e7ff0b7), b(0xbc7acc4a235f0de4)],
    [b(0x3ff001c6c5b18192), b(0x3c935874aa96ce14)],
];
// END GENERATED CC_SMALL

/// The double coefficients of the accurate path for |x| < 1/4.
// BEGIN GENERATED C_SMALL from tgamma/tgamma.c c (tools/tables)
pub(super) const C_SMALL: [f64; 8] = [
    b(0xbfefdf5126e6a83b),
    b(0x3fefd56c1b531709),
    b(0xbff0956741759e58),
    b(0x3ff0b6167d27c5c4),
    b(0xbfe8e69e55b6dca0),
    b(0x3fe7e124660c827d),
    b(0xbffc797b42bd6745),
    b(0x3ffd688bb8db046c),
];
// END GENERATED C_SMALL
