// Correctly-rounded power function for two binary64 values.
//
// Copyright (c) 2022, 2023 CERN and Inria
// Authors: Tom Hubrecht and Paul Zimmermann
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
// ExNative translated this table into Rust from src/binary64/pow/qint.h of CORE-MATH at the pinned revision 4531625f19bbc37c122cb3a6d3084c00db98a70a.
// Source map: `LOG_INV_3_2_3` is rows 111 to 129 of the table `LOG_INV_3_2` of qint.h (lines 1244-1374).

//! The table `_LOG_INV_3_2` of `cr_pow` (`qint.h`): `LOG_INV_3_2[j-8128]` approximates -log(INVERSE_3_2[j-8128]).
//! Part 3: rows 111 to 129.

use super::qint::{Qint, q};

// BEGIN GENERATED LOG_INV_3_2_3 from pow/qint.h _LOG_INV_3_2 (tools/tables)
pub(super) const LOG_INV_3_2_3: [Qint; 19] = [
    q(
        0xb884bf4697559ffa,
        0xdae7e343fa859415,
        0x5e4e41c1b5e85e4a,
        0xf82d9009ecaad498,
        -8,
        0x0,
    ), // j=8238
    q(
        0xbc8a97c544fdd5eb,
        0x17759bff5c717992,
        0x949294749166f218,
        0x780bea6b173a668d,
        -8,
        0x0,
    ), // j=8239
    q(
        0xc09090a2c35aa070,
        0x52e7e4dde874dacd,
        0xa952b40de6b303a6,
        0x46e9f250087d1466,
        -8,
        0x0,
    ), // j=8240
    q(
        0xc496a9e11b6eb30c,
        0xa88971f8277a4d10,
        0xcc6e1825f856fe70,
        0x18193291e2b36381,
        -8,
        0x0,
    ), // j=8241
    q(
        0xc89ce382566de587,
        0x269de85f0df92587,
        0xe65771fd08853e31,
        0xa9b4b0681339900,
        -8,
        0x0,
    ), // j=8242
    q(
        0xcca33d887dbd3a1a,
        0x180d255422c3377c,
        0x35564b2dfc6a51cc,
        0xad4c9d66d29442ba,
        -8,
        0x0,
    ), // j=8243
    q(
        0xd0a9b7f59af2e3a2,
        0x46da70925ee85c05,
        0x7b96716bbe5fc916,
        0x949df14f9331856d,
        -8,
        0x0,
    ), // j=8244
    q(
        0xd4b052cbb7d64bcf,
        0x37968ceafaf7b452,
        0x866ac7791182f8a4,
        0x879a1365f37550b8,
        -8,
        0x0,
    ), // j=8245
    q(
        0xd8b70e0cde601954,
        0x5dfba4cfdd38a058,
        0xc04093a8c6018f91,
        0x343b553466b61759,
        -8,
        0x0,
    ), // j=8246
    q(
        0xdcbde9bb18ba361b,
        0x4ae21abe75d5a19a,
        0xd62f6d57c561e135,
        0x49b45337d2f46eb8,
        -8,
        0x0,
    ), // j=8247
    q(
        0xe0c4e5d8713fd576,
        0xd3bd4fd98a1e6fe5,
        0x625d637fcaa83aa9,
        0x32bb34856444782c,
        -8,
        0x0,
    ), // j=8248
    q(
        0xe4cc0266f27d7a57,
        0x33cf7d5ebfb93ad3,
        0x6a8d8f7f711ab809,
        0xe15b1d297f6f796c,
        -8,
        0x0,
    ), // j=8249
    q(
        0xe8d33f68a730fd7f,
        0x2743c805a4928086,
        0x8923300474737280,
        0xd02a66f2f0de4bef,
        -8,
        0x0,
    ), // j=8250
    q(
        0xecda9cdf9a4993ba,
        0x5dbeb9795455a5,
        0x5b168ca67fe36520,
        0xaf0629427a97e44f,
        -8,
        0x0,
    ), // j=8251
    q(
        0xf0e21acdd6e7d412,
        0xb6ed80852ae6fd62,
        0xdfbedfa9caad16a4,
        0x5f822584035372e8,
        -8,
        0x0,
    ), // j=8252
    q(
        0xf4e9b935685dbe0b,
        0xf237cff1acb306b3,
        0x8557e05d2318ee0,
        0x5453667bec383296,
        -8,
        0x0,
    ), // j=8253
    q(
        0xf8f178185a2ebfd9,
        0xd81648249cece4c,
        0x3f4609735b1102e2,
        0x295ae12732b36daf,
        -8,
        0x0,
    ), // j=8254
    q(
        0xfcf95778b80fbc98,
        0x176cd56887ac7fe8,
        0xaa02e8447626768d,
        0x553f90bb90928bc4,
        -8,
        0x0,
    ), // j=8255
    q(
        0x8080abac46f38946,
        0x662d417ced007a45,
        0xc0be1062bd88c8e8,
        0xe925964e76028722,
        -7,
        0x0,
    ), // j=8256
];
// END GENERATED LOG_INV_3_2_3
