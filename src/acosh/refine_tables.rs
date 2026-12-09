// Correctly-rounded inverse hyperbolic cosine function for the
//   binary64 floating point format.
//
// Copyright (c) 2023 Alexei Sibidanov.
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
// ExNative translated these tables into Rust from src/binary64/acosh/acosh.c of CORE-MATH at the pinned revision 4531625f19bbc37c122cb3a6d3084c00db98a70a.
// Source map: `DB` is `db` of as_acosh_database (acosh.c lines 305-313), `T1` to `T4` are `t1` to `t4` of as_acosh_refine (lines 331-334, 336-339, 341-344 and 346-349) and `LL` is `LL` (lines 350-436).

//! The tables of the accurate path of `cr_acosh`.

use crate::b;

/// The arguments for which the accurate path of `cr_acosh` cannot decide the
/// rounding, in increasing order, with acosh(x) as a sum of two doubles
/// (x, high part, low part).
// BEGIN GENERATED DB from acosh/acosh.c db (tools/tables)
pub(super) const DB: [[f64; 3]; 7] = [
    [
        b(0x3ff5bff041b260fe),
        b(0x3fea6031cd5f93ba),
        b(0x3c80000000000000),
    ],
    [
        b(0x3ff9efdca62b700a),
        b(0x3ff104b648f113a1),
        b(0x3c90000000000000),
    ],
    [
        b(0x3ffa5bf3acfde4b2),
        b(0x3ff1585720f35cd9),
        b(0xbc90000000000000),
    ],
    [
        b(0x40645ea160ddc71f),
        b(0x401725811dcf6782),
        b(0x3cb0000000000000),
    ],
    [
        b(0x4092a686e4b567ce),
        b(0x401f1c928e7f1e65),
        b(0x3cb0000000000000),
    ],
    [
        b(0x40ecb62eec26bd78),
        b(0x402759a2ad4c4d56),
        b(0x3cc0000000000000),
    ],
    [
        b(0x40f3bf8009648dc0),
        b(0x4027fce95ea5c653),
        b(0xbca0000000000000),
    ],
];
// END GENERATED DB

/// Reduction factors of as_acosh_refine, the first of four levels.
// BEGIN GENERATED T1 from acosh/acosh.c t1 (tools/tables)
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
// BEGIN GENERATED T2 from acosh/acosh.c t2 (tools/tables)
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
// BEGIN GENERATED T3 from acosh/acosh.c t3 (tools/tables)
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
// BEGIN GENERATED T4 from acosh/acosh.c t4 (tools/tables)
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

/// The logarithms of the four levels of reduction factors, as sums of three
/// doubles.
// BEGIN GENERATED LL from acosh/acosh.c LL (tools/tables)
pub(super) const LL: [[[f64; 3]; 17]; 4] = [
    // for 0 <= i <= 16, LL[0][i] is a triple-double approximation
    // (h,m,l) of -log(t1[i])/2, where h is a multiple of 2^-40 and |h|<0.347,
    // m is a multiple of 2^-91 and |m| < 2^-41, and |l| < 2^-92
    [
        [
            b(0x0000000000000000),
            b(0x0000000000000000),
            b(0x0000000000000000),
        ],
        [
            b(0x3f962e432b240000),
            b(0xbd5745af34bb54b8),
            b(0xb9e17e3ec05cde70),
        ],
        [
            b(0x3fa62e42e4a80000),
            b(0x3d3111a4eadf3120),
            b(0x3a2cff3027abb119),
        ],
        [
            b(0x3fb0a2b233f10000),
            b(0xbd588ac4ec78af80),
            b(0x3a24fa087ca75dfd),
        ],
        [
            b(0x3fb62e43056c0000),
            b(0x3d16bd65e8b0b700),
            b(0xba0b18e160362c24),
        ],
        [
            b(0x3fbbb9d3cbd60000),
            b(0x3d5de14aa55ec2b0),
            b(0xba1c6ac3f1862a6b),
        ],
        [
            b(0x3fc0a2b244da0000),
            b(0x3d594def487fea70),
            b(0xba1dead1a4581acf),
        ],
        [
            b(0x3fc3687aa9b78000),
            b(0x3d49cec9a50db220),
            b(0x3a234a70684f8e0e),
        ],
        [
            b(0x3fc62e42faba0000),
            b(0xbd3d69047a3aeb00),
            b(0xba04e061f79144e2),
        ],
        [
            b(0x3fc8f40b56d28000),
            b(0x3d5de7d755fd2e20),
            b(0x3a1bdc7ecf001489),
        ],
        [
            b(0x3fcbb9d3b61f0000),
            b(0x3d1c14f1445b1200),
            b(0x3a2a1d78cbdc5b58),
        ],
        [
            b(0x3fce7f9c11f08000),
            b(0xbd46e3e0000dae70),
            b(0x3a16a4559fadde98),
        ],
        [
            b(0x3fd0a2b242ec4000),
            b(0x3d5bb7cf852a5fe8),
            b(0x3a2a6aef11ee43bd),
        ],
        [
            b(0x3fd205966c764000),
            b(0x3d2ad3a5f2142940),
            b(0x3a25cc344fa10652),
        ],
        [
            b(0x3fd3687a98aac000),
            b(0x3d21623671842f00),
            b(0xba10b428fe1f9e43),
        ],
        [
            b(0x3fd4cb5ec93f4000),
            b(0x3d53d50980ea5130),
            b(0x3a267f0ea083b1c4),
        ],
        [
            b(0x3fd62e42fefa4000),
            b(0xbd38432a1b0e2640),
            b(0x3a2803f2f6af40f3),
        ],
    ],
    // for 0 <= i < 16, LL[1][i] is a triple-double approximation
    // (h,m,l) of -log(t2[i])/2 (LL[1][16] is not used), where h is a
    // multiple of 2^-40 and |h| < 0.021, m is a multiple of 2^-91 and
    // |m| < 2^-41, and |l| < 2^-92
    [
        [
            b(0x0000000000000000),
            b(0x0000000000000000),
            b(0x0000000000000000),
        ],
        [
            b(0x3f562e462b400000),
            b(0x3d5061d003b97318),
            b(0x3a2d7faee66a2e1e),
        ],
        [
            b(0x3f662e44c9200000),
            b(0x3d595a7bff5e2390),
            b(0xba0f7e788a871350),
        ],
        [
            b(0x3f70a2b1e3300000),
            b(0x3d42a3a1a65aa3a0),
            b(0xba254599c9605442),
        ],
        [
            b(0x3f762e4367c00000),
            b(0xbd24a995b6d9ddc0),
            b(0xb9b56bb79b254f33),
        ],
        [
            b(0x3f7bb9d449a00000),
            b(0x3d58a119c42e9bc0),
            b(0xba28ecf7d8d661f1),
        ],
        [
            b(0x3f80a2b1f1900000),
            b(0x3d58863771bd10a8),
            b(0x3a1e9731de7f0155),
        ],
        [
            b(0x3f83687ad1100000),
            b(0x3d5e026a347ca1c8),
            b(0x39efadc62522444d),
        ],
        [
            b(0x3f862e436f280000),
            b(0x3d525b84f71b70b8),
            b(0xb9ffcb3f98612d27),
        ],
        [
            b(0x3f88f40b7b380000),
            b(0xbd462a0a4fd47580),
            b(0x3a23cb3c35d9f6a1),
        ],
        [
            b(0x3f8bb9d3abb00000),
            b(0xbd50ec48f94d7860),
            b(0xba26b47d410e4cc7),
        ],
        [
            b(0x3f8e7f9bb2300000),
            b(0x3d4e4415cbc97a00),
            b(0xba23729fdb677231),
        ],
        [
            b(0x3f90a2b224780000),
            b(0xbd5cb73f4505b030),
            b(0xba21b3b3a3bc370a),
        ],
        [
            b(0x3f92059691e80000),
            b(0xbd4abcc3412f2640),
            b(0xba0fe6e998e48673),
        ],
        [
            b(0x3f93687a76800000),
            b(0xbd543901e5c97a90),
            b(0x39fb54cdd52a5d88),
        ],
        [
            b(0x3f94cb5eb5d80000),
            b(0xbd58f106f00f13b8),
            b(0xba28f793f5fce148),
        ],
        [
            b(0x0000000000000000),
            b(0x0000000000000000),
            b(0x0000000000000000),
        ],
    ],
    // for 0 <= i < 16, LL[2][i] is a triple-double approximation
    // (h,m,l) of -log(t3[i])/2 (LL[2][16] is not used), where h is a
    // multiple of 2^-40 and |h| < 0.002, m is a multiple of 2^-91 and
    // |m| < 2^-41, and |l| < 2^-92
    [
        [
            b(0x0000000000000000),
            b(0x0000000000000000),
            b(0x0000000000000000),
        ],
        [
            b(0x3f162e7b00000000),
            b(0xbd3868625640a680),
            b(0xba234bf0db910f65),
        ],
        [
            b(0x3f262e35f6000000),
            b(0xbd42ee3d96b696a0),
            b(0x3a1a2948cd558655),
        ],
        [
            b(0x3f30a2b4b2000000),
            b(0x3d053edbcf116500),
            b(0xb9ecfc26ccf6d0e4),
        ],
        [
            b(0x3f362e4be1000000),
            b(0x3cb783e334614000),
            b(0xba204b96da30e63a),
        ],
        [
            b(0x3f3bb9e085000000),
            b(0xbd460785f20acb20),
            b(0xb9ff33369bf7dff1),
        ],
        [
            b(0x3f40a2b94d000000),
            b(0x3d5fd4b3a2733530),
            b(0xb9f685a35575eff1),
        ],
        [
            b(0x3f4368810f800000),
            b(0x3d07ded26dc81300),
            b(0xb9f4c4d1abca79bf),
        ],
        [
            b(0x3f462e4787800000),
            b(0x3d57d2bee9a1f630),
            b(0x3a2860233b7ad130),
        ],
        [
            b(0x3f48f40cb4800000),
            b(0xbd5af034eaf471c0),
            b(0x3a1ae748822d57b7),
        ],
        [
            b(0x3f4bb9d094000000),
            b(0xbd57a223013a20f0),
            b(0xba21e499087075b6),
        ],
        [
            b(0x3f4e7fa32c800000),
            b(0xbd4b2e67b1b59bd0),
            b(0xba254a41eda30fa6),
        ],
        [
            b(0x3f50a2b237000000),
            b(0xbd37ad97ff4ac7a0),
            b(0x3a2f932da91371dd),
        ],
        [
            b(0x3f52059a33800000),
            b(0xbd396422d90df400),
            b(0xba190800fbbf2ed3),
        ],
        [
            b(0x3f53687982400000),
            b(0x3d30f90540018120),
            b(0x3a29567e01e48f9a),
        ],
        [
            b(0x3f54cb602c000000),
            b(0xbd40d709a5ec0b50),
            b(0x3a1253dfd44635d2),
        ],
        [
            b(0x0000000000000000),
            b(0x0000000000000000),
            b(0x0000000000000000),
        ],
    ],
    // for 0 <= i < 16, LL[3][i] is a triple-double approximation
    // (h,m,l) of -log(t4[i])/2 (LL[3][16] is not used), where h is a
    // multiple of 2^-40 and |h| < 0.001, m is a multiple of 2^-91 and
    // |m| < 2^-41, and |l| < 2^-92
    [
        [
            b(0x0000000000000000),
            b(0x0000000000000000),
            b(0x0000000000000000),
        ],
        [
            b(0x3ed63007c0000000),
            b(0xbd4db0e38e5aaaa0),
            b(0x3a2259a7b94815b9),
        ],
        [
            b(0x3ee6300f60000000),
            b(0x3d32b1c755804380),
            b(0x3a278cabba01e3e4),
        ],
        [
            b(0x3ef0a21150000000),
            b(0xbd55ff2237307590),
            b(0x3a08074feacfe49d),
        ],
        [
            b(0x3ef62e1ec0000000),
            b(0xbd285d6f6487ce40),
            b(0x3a205485074b9276),
        ],
        [
            b(0x3efbba3010000000),
            b(0xbd4af5d58a7c9210),
            b(0xba230a8c0fd2ff5f),
        ],
        [
            b(0x3f00a32298000000),
            b(0x3d4590faa0883bd0),
            b(0x3a295e9bda999947),
        ],
        [
            b(0x3f03682f10000000),
            b(0x3d5f0224376efaf8),
            b(0xba25843c0db50d10),
        ],
        [
            b(0x3f062e3d80000000),
            b(0xbd4142c13daed4a0),
            b(0x3a2c68a61183ce87),
        ],
        [
            b(0x3f08f44dd8000000),
            b(0xbd4aa489f3999310),
            b(0x3a111c5c376854ea),
        ],
        [
            b(0x3f0bb96010000000),
            b(0x3d59904d8b6a3638),
            b(0x3a28c89554493c8f),
        ],
        [
            b(0x3f0e7f7440000000),
            b(0x3d55785ddbe7cba8),
            b(0x3a1e7ff3cde7d70c),
        ],
        [
            b(0x3f10a2c530000000),
            b(0xbd46d9e8780d0d50),
            b(0x3a1ad9c178106693),
        ],
        [
            b(0x3f1205d134000000),
            b(0xbd4214a2e893fcc0),
            b(0x3a2548a9500c9822),
        ],
        [
            b(0x3f13685e28000000),
            b(0x3d4e235886461030),
            b(0x3a12a97b26da2d88),
        ],
        [
            b(0x3f14cb6c18000000),
            b(0x3d52b7cfcea9e0d8),
            b(0xba25095048a6b824),
        ],
        [
            b(0x0000000000000000),
            b(0x0000000000000000),
            b(0x0000000000000000),
        ],
    ],
];
// END GENERATED LL
