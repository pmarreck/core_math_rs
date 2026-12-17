// Correctly-rounded natural logarithm of the gamma function for binary64 value.
//
// Copyright (c) 2025 Alexei Sibidanov <sibid@uvic.ca>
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
// ExNative translated these tables into Rust from src/binary64/lgamma/lgamma.c of CORE-MATH at the revision pinned in flake.nix.

//! The inputs whose rounding the accurate path cannot decide: `db[][3]`.

use crate::b;

/// The inputs whose rounding the accurate path cannot decide: `db[][3]`.
// BEGIN GENERATED DB from lgamma/lgamma.c db (tools/tables)
pub(super) const DB: [[f64; 3]; 19] = [
    [
        b(0xc021b649eb4316fb),
        b(0xc0250332a035af1f),
        b(0xbcc0000000000000),
    ],
    [
        b(0xc01808d3e2f56b4f),
        b(0xbffd779a9ab6cbff),
        b(0x3c90000000000000),
    ],
    [
        b(0xc00d02b2008d5bf5),
        b(0xbff67cf93db4863e),
        b(0xbc90000000000000),
    ],
    [
        b(0xc00a123d403647d7),
        b(0xbfe530824ff0740a),
        b(0x3c80000000000000),
    ],
    [
        b(0xc0090404f46978b6),
        b(0x3fc189e211cebce7),
        b(0xbc60000000000000),
    ],
    [
        b(0xc0075692939b3def),
        b(0x3fea11a8b4dd58bb),
        b(0x3c80000000000000),
    ],
    [
        b(0xc0064cc652d46a2d),
        b(0x3fb7c2fd07e26d78),
        b(0xbc50000000000000),
    ],
    [
        b(0xc00593ae533139c1),
        b(0xbfb316f7a9bb3e4e),
        b(0x3c50000000000000),
    ],
    [
        b(0xc00549cde4f1fd16),
        b(0xbfbab1280c638ada),
        b(0xbc50000000000000),
    ],
    [
        b(0xc0053712a3a51156),
        b(0xbfbbedf4564c976d),
        b(0x3c50000000000000),
    ],
    [
        b(0xc0051333e5a494f7),
        b(0xbfbd93a67f2ad756),
        b(0x3c50000000000000),
    ],
    [
        b(0xc00504f0b5b9d1f9),
        b(0xbfbdfa224bc3435e),
        b(0xbc50000000000000),
    ],
    [
        b(0xc004c213b7fa02dc),
        b(0xbfbe051ae181baab),
        b(0x3c50000000000000),
    ],
    [
        b(0xbff75824f4f0c7c8),
        b(0x3fecb23f1fc0296e),
        b(0x3c80000000000000),
    ],
    [
        b(0xbff667cb87bcfa0f),
        b(0x3fef478a478204c5),
        b(0x3c80000000000000),
    ],
    [
        b(0xbff51668b6af122d),
        b(0x3ff2728422577e00),
        b(0x3c90000000000000),
    ],
    [
        b(0xbff50b41410187c1),
        b(0x3ff290131f9d5fea),
        b(0xbc90000000000000),
    ],
    [
        b(0xbfd307eb80d114af),
        b(0x3ff7870d113b3feb),
        b(0xbc90000000000000),
    ],
    [
        b(0xbfd26923ac1f7c10),
        b(0x3ff7df2c32cf08a3),
        b(0x3c90000000000000),
    ],
];
// END GENERATED DB

/// The coefficients of (lgamma(x) + ln|x|)/x for |x| <= 1/4.
// BEGIN GENERATED C0 from lgamma/lgamma.c c0 (tools/tables)
pub(super) const C0: [[f64; 2]; 34] = [
    [b(0xbfe2788cfc6fb619), b(0x3c56cb90701fbf92)],
    [b(0x3fea51a6625307d3), b(0x3c71873d891220df)],
    [b(0xbfd9a4d55beab2d7), b(0x3c44c26d1b4d5994)],
    [b(0x3fd151322ac7d848), b(0x3c6b5f9120fdaca6)],
    [b(0xbfca8b9c17aa6149), b(0xbc52e826b9f2e3f2)],
    [b(0x3fc5b40cb100c306), b(0x3c44a79a5f96e16f)],
    [b(0xbfc2703a1dcea3ae), b(0xbc663066fbe425d6)],
    [b(0x3fc010b36af86397), b(0xbc47438c20a423a8)],
    [b(0xbfbc806706d57db4), b(0xbc55a891c586f017)],
    [b(0x3fb9a01e385d5f8f), b(0x3c49eb2a3ca8e809)],
    [b(0xbfb748c33114c6d5), b(0xbc5505ae0736c854)],
    [b(0x3fb556ad63243bc2), b(0xbc50cfd5c4f86f62)],
    [b(0xbfb3b1d971fc59e2), b(0xbc29a19a5ba46076)],
    [b(0x3fb2496df8320d56), b(0x3c551588f44e1564)],
    [b(0xbfb11133476e5f97), b(0xbc4fb27c7d952db7)],
    [b(0x3fb00010064c948a), b(0x3c3c2a9309d327a6)],
    [b(0xbfae1e2d312e9ab0), b(0x3c4beee6edc135cf)],
    [b(0x3fac71ce3a414da2), b(0x3c17d6e71837bc1d)],
    [b(0xbfaaf28a18673c39), b(0x3c3df2c138661f9b)],
    [b(0x3fa9999b2dfca9bb), b(0xbc4afb6a810fa7c2)],
    [b(0xbfa861874180c0f2), b(0xbc4c7900b8893e2b)],
    [b(0x3fa745d2798dac6a), b(0x3c2e962ae5d1c788)],
    [b(0xbfa642be2fd1947d), b(0x3c294490a4e3d6b4)],
    [b(0x3fa55545da95a50b), b(0x3c0b56c4cc4dd96b)],
    [b(0xbfa47ba80f965799), b(0x3c33bcac9fdf0d1a)],
    [b(0x3fa3b24eb343ccef), b(0xbc283fb9b692b013)],
    [b(0xbfa2eba18fc96750), b(0xbc33069a0cc7e12d)],
    [b(0x3fa23b27295dc8b4), b(0x3c3a6d42b2188101)],
    [b(0xbfa2136ba2a595c4), b(0xbc4c2acae5604f9d)],
    [b(0x3fa191f0bce33ba9), b(0xbc28470cbefa841a)],
    [b(0xbf9b86662fc0fb81), b(0xbc3236cd67b781c2)],
    [b(0x3f99d6d718c336ab), b(0x3c3c632d9ae925d4)],
    [b(0xbfa9ea8d7c263a80), b(0xbc4bdcf945212655)],
    [b(0x3fa9f461fd74cc30), b(0x3c35e5f99eb89ba4)],
];
// END GENERATED C0

/// The coefficients of lgamma(1.5 + x) for |x| <= 1/4.
// BEGIN GENERATED BB from lgamma/lgamma.c b (tools/tables)
pub(super) const BB: [[f64; 2]; 30] = [
    [b(0xbfbeeb95b094c191), b(0xbc5346863f58b074)],
    [b(0x3fa2aed059bd608a), b(0x3c0cd3d2ca77b58c)],
    [b(0x3fdde9e64df22ef3), b(0xbc66d48ec99346d4)],
    [b(0xbfc1ae55b180726c), b(0xbc4959aeebbdcd5b)],
    [b(0x3fae0f840dad61da), b(0xbc4599fc3f5e3cc0)],
    [b(0xbf9da59d5374a543), b(0xbc00628c37280b13)],
    [b(0x3f8f9ca39daa929c), b(0xbbc69f468b73dadd)],
    [b(0xbf81a8ba4f0ea597), b(0xbc27d1edde63f06c)],
    [b(0x3f7456f1ad666a3b), b(0xbc131d73594fa521)],
    [b(0xbf67edb812f6426e), b(0xbbf5f45d321e0ae2)],
    [b(0x3f5c9735ae9db2c1), b(0xbbf827b962d41f07)],
    [b(0xbf5148a319eec639), b(0x3bfa64298294f3a5)],
    [b(0x3f4517c5a1579f40), b(0xbbc055841dae38a6)],
    [b(0xbf39eff1d1c8be2d), b(0xbbcfba56c797e258)],
    [b(0x3f300c41c13e3352), b(0xbb69c7d468e4cbd4)],
    [b(0xbf23f6dff22a8ffe), b(0x3bb79e9e76cea415)],
    [b(0x3f18f36195536e0c), b(0xbb99de6ad54f6997)],
    [b(0xbf0f4ea079eaf734), b(0xbbafed2cdd5ce819)],
    [b(0x3f03b5e73a6bf0ce), b(0xbb9b8bf8cedf2f5d)],
    [b(0xbef8e583400720b6), b(0xbb958007f65918dc)],
    [b(0x3eef88ed0371a528), b(0x3b4ca095e5525ba6)],
    [b(0xbee40597e1beb94d), b(0x3b899bf6a1da80a1)],
    [b(0x3ed97b2f3649dc6a), b(0x3b739d919c548f05)],
    [b(0xbed03fa905165ffe), b(0x3b70e61588355356)],
    [b(0x3ec4c8df9a3d3680), b(0xbb67a6689d0b7dd2)],
    [b(0xbeba9bafae87dbd3), b(0x3b55777bb7ae251a)],
    [b(0x3eb0b2f2a9e11fe8), b(0xbb4cf209a5b02c67)],
    [b(0xbea567358802c384), b(0x3b4c44014666f1c9)],
    [b(0x3ea1219755496b17), b(0xbb4b113ac02e4428)],
    [b(0xbe963804ffdcd648), b(0x3b3ba1993b4ec9b7)],
];
// END GENERATED BB
