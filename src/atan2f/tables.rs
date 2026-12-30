// Correctly-rounded arctangent function of two binary32 values.
//
// Copyright (c) 2022-2026 Alexei Sibidanov <sibid@uvic.ca> and Paul Zimmermann.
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
// ExNative translated these tables into Rust from src/binary32/atan2/atan2f.c of CORE-MATH at the revision pinned in flake.nix.

//! The coefficients of the numerator of the rational approximation (`cn` of `cr_atan2f`).

use crate::b;

/// The coefficients of the numerator of the rational approximation (`cn` of `cr_atan2f`).
// BEGIN GENERATED CN from binary32/atan2/atan2f.c cn (tools/tables)
pub(super) const CN: [f64; 7] = [
    b(0x3ff0000000000000),
    b(0x40040e0698f94c35),
    b(0x400248c5da347f0d),
    b(0x3fed873386572976),
    b(0x3fc46fa40b20f1d0),
    b(0x3f833f5e041eed0f),
    b(0x3f1546bbf28667c5),
];
// END GENERATED CN

/// The coefficients of its denominator (`cd` of `cr_atan2f`).
// BEGIN GENERATED CD from binary32/atan2/atan2f.c cd (tools/tables)
pub(super) const CD: [f64; 7] = [
    b(0x3ff0000000000000),
    b(0x4006b8b143a3f6da),
    b(0x4008421201d18ed5),
    b(0x3ff8221d086914eb),
    b(0x3fd670657e3a07ba),
    b(0x3fa0f4951fd1e72d),
    b(0x3f4b3874b8798286),
];
// END GENERATED CD

/// The coefficients of the double-double polynomial of the accurate path, each a high and a low part (`c` of `cr_atan2f`).
// BEGIN GENERATED C from binary32/atan2/atan2f.c c (tools/tables)
pub(super) const C: [[f64; 2]; 40] = [
    [b(0x3ff0000000000000), b(0xb93f54b392023670)],
    [b(0xbfd5555555555555), b(0xbc75555555553c5b)],
    [b(0x3fc999999999999a), b(0xbc6999999a03b7b1)],
    [b(0xbfc2492492492492), b(0xbc6249243845da75)],
    [b(0x3fbc71c71c71c71c), b(0x3c5c71758a0994cf)],
    [b(0xbfb745d1745d1746), b(0x3c4773a136088f0c)],
    [b(0x3fb3b13b13b13b14), b(0xbc580e1a68002b5a)],
    [b(0xbfb111111111110f), b(0x3c5509ec760b1712)],
    [b(0x3fae1e1e1e1e1d9f), b(0x3c4ac329985f21c6)],
    [b(0xbfaaf286bca1a4fb), b(0xbc4733f50c077dda)],
    [b(0x3fa861861860df4b), b(0xbc4e3d7be4c4f7ef)],
    [b(0xbfa642c8590271ac), b(0xbc4f507c4cd57f3d)],
    [b(0x3fa47ae1474e5e95), b(0xbc02a2236f400b31)],
    [b(0xbfa2f684ba2df0d2), b(0x3c3c8917e625652e)],
    [b(0x3fa1a7b9462444ae), b(0x3c49f014770ba99a)],
    [b(0xbfa08420542dfdf2), b(0xbc3269b5b87ea3c6)],
    [b(0x3f9f07b9d85e9e7a), b(0xbc0382cb6d9e62aa)],
    [b(0xbf9d41abbafee9bc), b(0xbc3e34acb821089a)],
    [b(0x3f9bac495a191284), b(0x3c371c573cb85ac0)],
    [b(0xbf9a3f05da330b5c), b(0x3c389f376cc690d7)],
    [b(0x3f98f0f71dd71f45), b(0x3c2d9ec721225064)],
    [b(0xbf97b649e65046fb), b(0xbc28fdde9c5935ea)],
    [b(0x3f967ccaafe6a94e), b(0x3c201ecd1b84b532)],
    [b(0xbf9528df69730b57), b(0xbc3d8251501b2b70)],
    [b(0x3f9396309aafbd36), b(0x3c38bbcce2773e0c)],
    [b(0xbf919fe2fc6ddc6a), b(0xbc2c40d6f4eeee8b)],
    [b(0x3f8e624313891fc1), b(0x3bf20cc7590c1a1e)],
    [b(0xbf88af3578592d2f), b(0x3bfde3b15c37f067)],
    [b(0x3f8296bd710c7f77), b(0x3c25c3e4434f420f)],
    [b(0xbf798784ba29866c), b(0x3c13a6200b2f6dc8)],
    [b(0x3f6f768a067c89a6), b(0xbbfac1c06c977a74)],
    [b(0xbf611f0c2a247746), b(0x3bed551cfc3d45bd)],
    [b(0x3f502e03a233033d), b(0xbba23564e0d06db0)],
    [b(0xbf3a0dc69bc309bf), b(0x3b7f756430f06439)],
    [b(0x3f2177dfa90ec884), b(0xbbcdb3bfc5776783)],
    [b(0xbf02ef944b87e2d2), b(0x3b819318d105a999)],
    [b(0x3edfd49cf4251e6e), b(0xbb73bf24affec5ad)],
    [b(0xbeb36fab0b722d3a), b(0x3b4f3a497841e34a)],
    [b(0x3e7ea66b8828c9d9), b(0xbb07fefc41e5a088)],
    [b(0xbe3767ab6da14ccf), b(0x3ab418403c6477f4)],
];
// END GENERATED C
