// Correctly rounded hyperbolic sine for binary64 values.
//
// Copyright (c) 2023-2026 Alexei Sibidanov and Paul Zimmermann.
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
// ExNative translated this table into Rust from src/binary64/sinh/sinh.c of CORE-MATH at the pinned revision 4531625f19bbc37c122cb3a6d3084c00db98a70a.
// Source map: `DB` is `db` of as_sinh_database (sinh.c lines 125-177).

//! The exceptional cases of `cr_sinh`.

use crate::b;

/// The arguments for which the accurate path of `cr_sinh` cannot decide the
/// rounding, in increasing order, with sinh(x) as a sum of two doubles
/// (x, high part, low part).
// BEGIN GENERATED DB from sinh/sinh.c db (tools/tables)
pub(super) const DB: [[f64; 3]; 51] = [
    [
        b(0x3fd364303e1ad8f6),
        b(0x3fd3b07e0c779dda),
        b(0xb95bc00000000000),
    ],
    [
        b(0x3fd4169f234f23b9),
        b(0x3fd46b7b3b358f99),
        b(0xbc70000000000000),
    ],
    [
        b(0x3fd616cc75d49226),
        b(0x3fd687bd068c1c1e),
        b(0x390a000000000000),
    ],
    [
        b(0x3fdae3773250e7d2),
        b(0x3fdbafc3479fc9cc),
        b(0xb960000000000000),
    ],
    [
        b(0x3fdb7efa91915c95),
        b(0x3fdc59869f17b483),
        b(0xb970000000000000),
    ],
    [
        b(0x3fdd68039861ab53),
        b(0x3fde73b46abb01e1),
        b(0xb922000000000000),
    ],
    [
        b(0x3fde90f16eb88c09),
        b(0x3fdfbdd4a37760b7),
        b(0xb93f800000000000),
    ],
    [
        b(0x3fea3fc7e4dd47d1),
        b(0x3fed4b21ebf542f0),
        b(0x394e000000000000),
    ],
    [
        b(0x3feaa3b649a96091),
        b(0x3fedd32c5ed1e930),
        b(0x3958a00000000000),
    ],
    [
        b(0x3fec13876341b62e),
        b(0x3fefd1d7f1c8170c),
        b(0x3967200000000000),
    ],
    [
        b(0x3ff2f5d3b178914a),
        b(0x3ff7b8516ffd2406),
        b(0xb972800000000000),
    ],
    [
        b(0x3ff3ffc12b81cbc2),
        b(0x3ff9a0ff413a1af3),
        b(0x394c000000000000),
    ],
    [
        b(0x3ff44f65dff00782),
        b(0x3ffa38a3c3227609),
        b(0xb980000000000000),
    ],
    [
        b(0x3ff7346e3c591a14),
        b(0x40001e9cfa77b855),
        b(0x3990000000000000),
    ],
    [
        b(0x3ffb6e2c73f41415),
        b(0x40057e377b3f0b4b),
        b(0xb990000000000000),
    ],
    [
        b(0x3ffdc5059d4e507d),
        b(0x4009168c60ed5256),
        b(0x397c600000000000),
    ],
    [
        b(0x3fff737f1e8378c7),
        b(0x400bffd3f94f40fb),
        b(0x397a400000000000),
    ],
    [
        b(0x4003359640329982),
        b(0x4015e40df3f985be),
        b(0x3999700000000000),
    ],
    [
        b(0x40058a4ff5adac35),
        b(0x401d671928665bdd),
        b(0x3990000000000000),
    ],
    [
        b(0x4008c0a26d055288),
        b(0x4026056b06a21918),
        b(0xb99be00000000000),
    ],
    [
        b(0x400bc3c2d0c95f52),
        b(0x40300fef7383a978),
        b(0x39b6100000000000),
    ],
    [
        b(0x4020a19aebb51e90),
        b(0x409fee8f69c4cd25),
        b(0x3a04800000000000),
    ],
    [
        b(0x4023eb8f61734227),
        b(0x40c4ab1cf45e4e26),
        b(0x3a50000000000000),
    ],
    [
        b(0x40243a81752eabe7),
        b(0x40c81d364845ecfa),
        b(0xba50000000000000),
    ],
    [
        b(0x40316369cd53bb69),
        b(0x4170fbc6c02b1c90),
        b(0xbae9000000000000),
    ],
    [
        b(0x40320e29ea8b51e2),
        b(0x41808b8abba28abc),
        b(0x3b09b00000000000),
    ],
    [
        b(0x40392a5c27afbe82),
        b(0x4223c81f9a247253),
        b(0x3bc0000000000000),
    ],
    [
        b(0x403a1e4f11b513d7),
        b(0x4239a65b6c2e2185),
        b(0xbb9bc00000000000),
    ],
    [
        b(0x403c089fcf166171),
        b(0x4265c452e0e37569),
        b(0x3ba4000000000000),
    ],
    [
        b(0x403e42a98b3a0be5),
        b(0x429938768ca4f8aa),
        b(0x3c16d00000000000),
    ],
    [
        b(0x40404db52248cbb8),
        b(0x42d0794072349523),
        b(0x3c60e80000000000),
    ],
    [
        b(0x40421bc021eeb97e),
        b(0x4323065064a170fb),
        b(0x3cb0880000000000),
    ],
    [
        b(0x40439fc4d3bb7110),
        b(0x4368a4e90733b95e),
        b(0x3cd6e00000000000),
    ],
    [
        b(0x4043c895d86e96c9),
        b(0x4370f33837882a60),
        b(0xbce2800000000000),
    ],
    [
        b(0x404e07e71bfcf06f),
        b(0x45491ec4412c344f),
        b(0x3e70000000000000),
    ],
    [
        b(0x404f7216c4b435c9),
        b(0x458a97e7be23e65a),
        b(0xbf00000000000000),
    ],
    [
        b(0x4056474c604cc0d7),
        b(0x47e7a8f65ad009bd),
        b(0xc130800000000000),
    ],
    [
        b(0x4057a60ee15e3e9d),
        b(0x48662e4dc3bbf53f),
        b(0x41cb000000000000),
    ],
    [
        b(0x4061f0da93354198),
        b(0x4cd0bd73b73fc74c),
        b(0x4655900000000000),
    ],
    [
        b(0x40654cd1fea7663a),
        b(0x4f3c90810d354618),
        b(0x4862000000000000),
    ],
    [
        b(0x406556c678d5e976),
        b(0x4f437e7ac4e7f9b3),
        b(0x48c0200000000000),
    ],
    [
        b(0x4067945e34b18a9a),
        b(0x50e1b0e4936a8c9b),
        b(0xca5fa00000000000),
    ],
    [
        b(0x4072da9e5e6af0b0),
        b(0x5b127d6fe867d6f6),
        b(0x5480a00000000000),
    ],
    [
        b(0x40754ceba01331d5),
        b(0x5e99a86785b5ef3e),
        b(0xd812200000000000),
    ],
    [
        b(0x4079e7b643238a14),
        b(0x653f5da7fe652978),
        b(0x5ec0000000000000),
    ],
    [
        b(0x407c7206c1b753e4),
        b(0x68e8670de0b68cad),
        b(0xe237800000000000),
    ],
    [
        b(0x407d6479eba7c971),
        b(0x6a462a88613629b6),
        b(0xe374000000000000),
    ],
    [
        b(0x407eb9914d4ac1c8),
        b(0x6c32b67eff65dce8),
        b(0xe5a0200000000000),
    ],
    [
        b(0x4080bc04af1b09f5),
        b(0x7027b1d97c902985),
        b(0x6995600000000000),
    ],
    [
        b(0x40826ee1a46d8c8b),
        b(0x750fbe20477df4a7),
        b(0xee85500000000000),
    ],
    [
        b(0x4084a869881f72ac),
        b(0x7b79ea7540a3d1f9),
        b(0xf4f2d00000000000),
    ],
];
// END GENERATED DB
