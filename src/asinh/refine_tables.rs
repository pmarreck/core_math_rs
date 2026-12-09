// Correctly-rounded inverse hyperbolic sine function for binary64.
//
// Copyright (c) 2023-2025 Alexei Sibidanov <sibid@uvic.ca>.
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
// ExNative translated these tables into Rust from src/binary64/asinh/asinh.c of CORE-MATH at the pinned revision 4531625f19bbc37c122cb3a6d3084c00db98a70a.
// Source map: `DB` is `db` of as_asinh_database (asinh.c lines 288-324), `T1` to `T4` are `t1` to `t4` of as_asinh_refine (lines 342-345, 346-349, 350-353 and 354-357).

//! The tables of the accurate path of `cr_asinh`.

use crate::b;

/// The arguments for which the accurate path of `cr_asinh` cannot decide the
/// rounding, in increasing order, with asinh(x) as a sum of two doubles
/// (x, high part, low part).
// BEGIN GENERATED DB from asinh/asinh.c db (tools/tables)
pub(super) const DB: [[f64; 3]; 35] = [
    [
        b(0x3fd00f9476450863),
        b(0x3fcfcb35067f343c),
        b(0x3c60000000000000),
    ],
    [
        b(0x3fd1f0a79315b287),
        b(0x3fd1b68aae88feba),
        b(0x3c70000000000000),
    ],
    [
        b(0x3fd2b9618ff7acb7),
        b(0x3fd27781d9aa4e25),
        b(0xbc70000000000000),
    ],
    [
        b(0x3fd389ef683f3aa7),
        b(0x3fd33f52db6df1af),
        b(0x3c70000000000000),
    ],
    [
        b(0x3fd3b07e0c779dda),
        b(0x3fd364303e1ad8f6),
        b(0x3c70000000000000),
    ],
    [
        b(0x3fd48441df33b6d3),
        b(0x3fd42e385800f0a4),
        b(0x3c70000000000000),
    ],
    [
        b(0x3fd687bd068c1c1e),
        b(0x3fd616cc75d49226),
        b(0xbc70000000000000),
    ],
    [
        b(0x3fd8740c4453a056),
        b(0x3fd7e4f2ad132a1d),
        b(0x3c70000000000000),
    ],
    [
        b(0x3fd891acda11167e),
        b(0x3fd8009d924a3ffd),
        b(0x3c70000000000000),
    ],
    [
        b(0x3fdbafc3479fc9cc),
        b(0x3fdae3773250e7d2),
        b(0x3c70000000000000),
    ],
    [
        b(0x3fdc59869f17b483),
        b(0x3fdb7efa91915c95),
        b(0x3c70000000000000),
    ],
    [
        b(0x3fdc8be879787986),
        b(0x3fdbad0485e0fe0a),
        b(0xbc70000000000000),
    ],
    [
        b(0x3fde73b46abb01e1),
        b(0x3fdd68039861ab53),
        b(0x3c70000000000000),
    ],
    [
        b(0x3fded6236da268b0),
        b(0x3fddc0cb8f638126),
        b(0x3c70000000000000),
    ],
    [
        b(0x3fdf399ebafc1951),
        b(0x3fde1a4f519fab77),
        b(0xbc70000000000000),
    ],
    [
        b(0x3fdf70975ab0d471),
        b(0x3fde4bae8bcd6ea6),
        b(0x3c70000000000000),
    ],
    [
        b(0x3fdfbdd4a37760b7),
        b(0x3fde90f16eb88c09),
        b(0x3c70000000000000),
    ],
    [
        b(0x3fdfee72efb4bfdd),
        b(0x3fdebc791a88bed8),
        b(0x3c70000000000000),
    ],
    [
        b(0x3fe02339d6bdb741),
        b(0x3fdf0b2264e34555),
        b(0x3c70000000000000),
    ],
    [
        b(0x3fe09e7c831b1a23),
        b(0x3fdfe694c3c89138),
        b(0x3c70000000000000),
    ],
    [
        b(0x3fe16d32c862fc3b),
        b(0x3fe0a9c9334066db),
        b(0xbc80000000000000),
    ],
    [
        b(0x3fe857954132083d),
        b(0x3fe67425fe575c88),
        b(0xbc80000000000000),
    ],
    [
        b(0x3fe8a5c3b60f7e11),
        b(0x3fe6b23ad4415a17),
        b(0xbc80000000000000),
    ],
    [
        b(0x3fe9740eb419dd04),
        b(0x3fe754ab7535d47d),
        b(0x3c80000000000000),
    ],
    [
        b(0x3fea16d9cc06011a),
        b(0x3fe7d3755d851062),
        b(0xbc80000000000000),
    ],
    [
        b(0x3febb635be2213d1),
        b(0x3fe91167cae3cfa9),
        b(0x3c80000000000000),
    ],
    [
        b(0x3fed4b21ebf542f0),
        b(0x3fea3fc7e4dd47d1),
        b(0xbc80000000000000),
    ],
    [
        b(0x3ff7b8516ffd2406),
        b(0x3ff2f5d3b178914a),
        b(0x3c90000000000000),
    ],
    [
        b(0x3ff9295b9116e2e2),
        b(0x3ff3bffa88639760),
        b(0x3c90000000000000),
    ],
    [
        b(0x3fffedc65e327140),
        b(0x3ff710f91e844f9b),
        b(0x3c90000000000000),
    ],
    [
        b(0x40057e377b3f0b4b),
        b(0x3ffb6e2c73f41415),
        b(0x3c90000000000000),
    ],
    [
        b(0x4026056b06a21918),
        b(0x4008c0a26d055288),
        b(0x3ca0000000000000),
    ],
    [
        b(0x403843e1b5e5979c),
        b(0x400f0f978201eb84),
        b(0x3ca0000000000000),
    ],
    [
        b(0x409fee8f69c4cd25),
        b(0x4020a19aebb51e90),
        b(0xbcc0000000000000),
    ],
    [
        b(0x4170fbc6c02b1c90),
        b(0x40316369cd53bb69),
        b(0x3cd0000000000000),
    ],
];
// END GENERATED DB

/// Reduction factors of as_asinh_refine, the first of four levels.
// BEGIN GENERATED T1 from asinh/asinh.c t1 (tools/tables)
pub(super) const T1: [f64; 17] = [
    b(0x3ff0000000000000),
    b(0x3feea4afa0000000),
    b(0x3fed5818e0000000),
    b(0x3fec199be0000000),
    b(0x3feae89f98000000),
    b(0x3fe9c49180000000),
    b(0x3fe8ace540000000),
    b(0x3fe7a11470000000),
    b(0x3fe6a09e68000000),
    b(0x3fe5ab07e0000000),
    b(0x3fe4bfdad8000000),
    b(0x3fe3dea650000000),
    b(0x3fe306fe08000000),
    b(0x3fe2387a70000000),
    b(0x3fe172b840000000),
    b(0x3fe0b55870000000),
    b(0x3fe0000000000000),
];
// END GENERATED T1

/// The second level.
// BEGIN GENERATED T2 from asinh/asinh.c t2 (tools/tables)
pub(super) const T2: [f64; 16] = [
    b(0x3ff0000000000000),
    b(0x3fefe9d968000000),
    b(0x3fefd3c228000000),
    b(0x3fefbdba38000000),
    b(0x3fefa7c180000000),
    b(0x3fef91d800000000),
    b(0x3fef7bfdb0000000),
    b(0x3fef663278000000),
    b(0x3fef507658000000),
    b(0x3fef3ac948000000),
    b(0x3fef252b38000000),
    b(0x3fef0f9c20000000),
    b(0x3feefa1bf0000000),
    b(0x3feee4aaa0000000),
    b(0x3feecf4830000000),
    b(0x3feeb9f488000000),
];
// END GENERATED T2

/// The third level.
// BEGIN GENERATED T3 from asinh/asinh.c t3 (tools/tables)
pub(super) const T3: [f64; 16] = [
    b(0x3ff0000000000000),
    b(0x3feffe9d20000000),
    b(0x3feffd3a58000000),
    b(0x3feffbd798000000),
    b(0x3feffa74e8000000),
    b(0x3feff91248000000),
    b(0x3feff7afb8000000),
    b(0x3feff64d38000000),
    b(0x3feff4eac8000000),
    b(0x3feff38868000000),
    b(0x3feff22618000000),
    b(0x3feff0c3d0000000),
    b(0x3fefef61a0000000),
    b(0x3fefedff78000000),
    b(0x3fefec9d68000000),
    b(0x3fefeb3b60000000),
];
// END GENERATED T3

/// The fourth level.
// BEGIN GENERATED T4 from asinh/asinh.c t4 (tools/tables)
pub(super) const T4: [f64; 16] = [
    b(0x3ff0000000000000),
    b(0x3fefffe9d0000000),
    b(0x3fefffd3a0000000),
    b(0x3fefffbd78000000),
    b(0x3fefffa748000000),
    b(0x3fefff9118000000),
    b(0x3fefff7ae8000000),
    b(0x3fefff64c0000000),
    b(0x3fefff4e90000000),
    b(0x3fefff3860000000),
    b(0x3fefff2238000000),
    b(0x3fefff0c08000000),
    b(0x3feffef5d8000000),
    b(0x3feffedfa8000000),
    b(0x3feffec980000000),
    b(0x3feffeb350000000),
];
// END GENERATED T4
