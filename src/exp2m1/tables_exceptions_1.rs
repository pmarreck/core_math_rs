// Correctly-rounded exp2m1 function for binary64 value.
//
// Copyright (c) 2022-2025 Paul Zimmermann, Tom Hubrecht and Claude-Pierre Jeannerod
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
// ExNative translated these tables into Rust from src/binary64/exp2m1/exp2m1.c of CORE-MATH at the revision pinned in flake.nix.

//! The tables of the port of exp2m1/exp2m1.c.

use crate::b;

/// The table `exceptions` of exp2m1/exp2m1.c.
// BEGIN GENERATED EXCEPTIONS_1 from exp2m1/exp2m1.c exceptions (tools/tables)
pub(super) const EXCEPTIONS_1: [[f64; 3]; 47] = [
    [
        b(0xbffda22611253866),
        b(0xbfe722e3006b8e0b),
        b(0xb92cb1ddc7fbf64e),
    ],
    [
        b(0xbff9e5bc7d550bb5),
        b(0xbfe5943df9654270),
        b(0x394f00a26c16d035),
    ],
    [
        b(0xbfee511f8c5f829f),
        b(0xbfdecfd3f665583f),
        b(0x395cd0996b2d6842),
    ],
    [
        b(0xbfecef4c143b5adf),
        b(0xbfddcd9f4d61d31f),
        b(0x39288f636e171893),
    ],
    [
        b(0xbfeb444c224a70cc),
        b(0xbfdc8b8c01ae382c),
        b(0xb93cb1ddc7fbf64e),
    ],
    [
        b(0xbfe9de261c7c8623),
        b(0xbfdb7448eda85236),
        b(0x395e2651db687d79),
    ],
    [
        b(0xbfe750291d22fda0),
        b(0xbfd95ffcf1509869),
        b(0x3982aabef02ae4cb),
    ],
    [
        b(0xbfe3cb78faaa176a),
        b(0xbfd650f7e59509c0),
        b(0x395f00a26c16d035),
    ],
    [
        b(0xbfe304447dcfa48a),
        b(0xbfd59b94aff7c2b5),
        b(0x395ca6392b99ad78),
    ],
    [
        b(0xbfde242801b45d0d),
        b(0xbfd1d32c9d218361),
        b(0x39203dd41d134594),
    ],
    [
        b(0xbfdd2b12277c95d4),
        b(0xbfd155f2f4b7a739),
        b(0x39508b48f6466755),
    ],
    [
        b(0xbfda4ec34efdd3e1),
        b(0xbfcfbc1acbd1558e),
        b(0x396be847d667711d),
    ],
    [
        b(0xbfd8827da1dbf35e),
        b(0xbfcdd7867fe8d091),
        b(0x3c6ffffffffffff8),
    ],
    [
        b(0xbfd75cfa7af70fe0),
        b(0xbfcc9d8c829dad99),
        b(0xb967e233fcc3fd44),
    ],
    [
        b(0xbfd6d729ff937ead),
        b(0xbfcc0d1b0bcb29d6),
        b(0x3967f0f685911fcc),
    ],
    [
        b(0xbfd6b3801c55815a),
        b(0xbfcbe67897b4ab5e),
        b(0x395636be28bf2c88),
    ],
    [
        b(0xbfd6822ccd5b876b),
        b(0xbfcbb0f0bff2db03),
        b(0x3954d6bbe2b72be3),
    ],
    [
        b(0xbfd5dbf023667d22),
        b(0xbfcafbb4c7215b5b),
        b(0x3963bbc634b006b1),
    ],
    [
        b(0xbfd5a0fba59f338f),
        b(0xbfcabb2028f6491c),
        b(0x3970a9c5a206828e),
    ],
    [
        b(0xbfd540658c7eedca),
        b(0xbfca50f96bbf778c),
        b(0x396f14fe3c42820c),
    ],
    [
        b(0xbfd31c2bbece259b),
        b(0xbfc7ee2b68e61af7),
        b(0xb947852d3ddee861),
    ],
    [
        b(0xbfd253dd048bf2e7),
        b(0xbfc70b709e65877e),
        b(0x3973625f20d5b638),
    ],
    [
        b(0xbfd1249283f53506),
        b(0xbfc5b076e9ede20b),
        b(0x39614d2b0b9298b2),
    ],
    [
        b(0xbfd0f2086c7b8f83),
        b(0xbfc57636305fd889),
        b(0x3979442185db9d73),
    ],
    [
        b(0xbfcff6ff72ac299d),
        b(0xbfc458423bb5b025),
        b(0x397140aa7335a140),
    ],
    [
        b(0xbfcfe89353e31cbf),
        b(0xbfc44fd97cc98570),
        b(0xb92a549adf007fea),
    ],
    [
        b(0xbfcec7298061ebfa),
        b(0xbfc3a68f321de8ab),
        b(0x3987f700400ca84f),
    ],
    [
        b(0xbfcd4854d9f87fca),
        b(0xbfc2c506fcda97fc),
        b(0xb92a4fedf7b3ca3f),
    ],
    [
        b(0xbfca81224ff9a5cf),
        b(0xbfc11d2b7526eae5),
        b(0x3956fb9bdbb725b2),
    ],
    [
        b(0xbfc93314fd04393c),
        b(0xbfc053dee1b48ebd),
        b(0x3972c15fbfa775b3),
    ],
    [
        b(0xbfc8cd71c092c54d),
        b(0xbfc0165759fe661f),
        b(0x397395807142ed1e),
    ],
    [
        b(0xbfc747fb97a9be61),
        b(0xbfbe52ae5003c9db),
        b(0xb95dbf62ab30e6c0),
    ],
    [
        b(0xbfc64b0e525bc004),
        b(0xbfbd1cc0e1d08fa9),
        b(0x39769442904d7698),
    ],
    [
        b(0xbfc539353db1bdeb),
        b(0xbfbbcb50aacb6649),
        b(0xb94a8b1eddf109b5),
    ],
    [
        b(0xbfc4faff91bda7dd),
        b(0xbfbb7e630a3fab2a),
        b(0x39647706b5ad802a),
    ],
    [
        b(0xbfc4c2bec34d5837),
        b(0xbfbb38bcbad2b407),
        b(0xb93b4e03df36240c),
    ],
    [
        b(0xbfc439bb08833472),
        b(0xbfba8ebef4998a79),
        b(0xb962c3a2b30f99cf),
    ],
    [
        b(0xbfc418f83945849a),
        b(0xbfba6606e818c2e3),
        b(0x397145b99cfb763c),
    ],
    [
        b(0xbfc38417d7db5a2f),
        b(0xbfb9aca18a87c03a),
        b(0x39676a10886fcc65),
    ],
    [
        b(0xbfc3041fe0fc550b),
        b(0xbfb90ccdeae8d3dd),
        b(0x397f202cb7519320),
    ],
    [
        b(0xbfc236e786c083db),
        b(0xbfb80b96ddbdb1b3),
        b(0x396ec381ad5e1718),
    ],
    [
        b(0xbfc06c0eba373a18),
        b(0xbfb5c86ed4f55301),
        b(0x3c5fffffffffffe3),
    ],
    [
        b(0xbfc06559d8a9ff1a),
        b(0xbfb5bfed18cc8ff3),
        b(0x39687a53f06d41bd),
    ],
    [
        b(0xbfc0006ec0817742),
        b(0xbfb53fc5e2bd9f6c),
        b(0xb946fcda9953133b),
    ],
    [
        b(0x3fc06d6b01577482),
        b(0x3fb7d11edfaac429),
        b(0x3c5ffffffffffffb),
    ],
    [
        b(0x3fc079724fbb3d86),
        b(0x3fb7e35970e11732),
        b(0xb94b3086fea6e73c),
    ],
    [
        b(0x3fc0e2f828c93192),
        b(0x3fb88376cd2f4076),
        b(0xb950bc0000d21ae1),
    ],
];
// END GENERATED EXCEPTIONS_1
