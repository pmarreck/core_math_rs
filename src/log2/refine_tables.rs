// Correctly rounded base-2 logarithm of binary64 values.
//
// Copyright (c) 2023-2026 Alexei Sibidanov <sibid@uvic.ca>.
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
// ExNative translated these tables into Rust from src/binary64/log2/log2.c of CORE-MATH at the pinned revision 4531625f19bbc37c122cb3a6d3084c00db98a70a.

//! The tables of the accurate path of `cr_log2`.

use crate::b;

// BEGIN GENERATED T1 from log2/log2.c t1 (tools/tables)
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

// BEGIN GENERATED T2 from log2/log2.c t2 (tools/tables)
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

// BEGIN GENERATED T3 from log2/log2.c t3 (tools/tables)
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

// BEGIN GENERATED T4 from log2/log2.c t4 (tools/tables)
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

// BEGIN GENERATED LL from log2/log2.c LL (tools/tables)
pub(super) const LL: [[[f64; 3]; 17]; 4] = [
    [
        [
            b(0x0000000000000000),
            b(0x0000000000000000),
            b(0x0000000000000000),
        ],
        [
            b(0x3fb000001fda0000),
            b(0x3d55ed58a7ff2c40),
            b(0x39f512acbb219717),
        ],
        [
            b(0x3fbfffffda070000),
            b(0xbd0b38ae1c2d5400),
            b(0xba210f11908c5c8d),
        ],
        [
            b(0x3fc7ffffefb50000),
            b(0x3d4785d91bb08320),
            b(0x3a2f5ded30ca48c0),
        ],
        [
            b(0x3fd0000004a60000),
            b(0x3d5380abf8fe7eb0),
            b(0xba2ebd3f567df886),
        ],
        [
            b(0x3fd4000009760000),
            b(0x3d4d321385bf0a10),
            b(0xba1c95a3d59b6c33),
        ],
        [
            b(0x3fd80000081b4000),
            b(0x3d5b6e8f25ff2610),
            b(0xba24072d39d44270),
        ],
        [
            b(0x3fdc00000f4f4000),
            b(0x3d4a5fed334580a0),
            b(0xb9f6f8fdabadd77a),
        ],
        [
            b(0x3fdffffff9de0000),
            b(0xbd4f85a54fb4a600),
            b(0xb9f50083897ee638),
        ],
        [
            b(0x3fe1fffffa35c000),
            b(0x3d5795db9d185140),
            b(0xba1594f07d4d693f),
        ],
        [
            b(0x3fe3fffff9cbc000),
            b(0x3d32fb09a99477a0),
            b(0x3a1b2c6248382152),
        ],
        [
            b(0x3fe5fffff6df2000),
            b(0xbd53ecf24077c3a0),
            b(0xba2382c6b4e2daa6),
        ],
        [
            b(0x3fe800000552e000),
            b(0x3d47044806f72380),
            b(0xba26da3eb126c999),
        ],
        [
            b(0x3fe9fffffc182000),
            b(0x3d45cf031d5d4cf0),
            b(0x3a2302c44da79f4b),
        ],
        [
            b(0x3febfffff6b62000),
            b(0x3d548d11d13372a8),
            b(0x3a2f045032543c0d),
        ],
        [
            b(0x3fedfffff7a42000),
            b(0xbd40cbf3e62fa860),
            b(0x3a21cfaf84227211),
        ],
        [
            b(0x3ff0000000000000),
            b(0x0000000000000000),
            b(0x0000000000000000),
        ],
    ],
    [
        [
            b(0x0000000000000000),
            b(0x0000000000000000),
            b(0x0000000000000000),
        ],
        [
            b(0x3f7000024a000000),
            b(0xbd5799935d030650),
            b(0xba0cacad0b61c964),
        ],
        [
            b(0x3f8000014a880000),
            b(0xbd586dd926d35ee8),
            b(0xba2277ab54c00e64),
        ],
        [
            b(0x3f87ffff7b380000),
            b(0x3d15ffc7ff00e600),
            b(0x3a25870383c1225d),
        ],
        [
            b(0x3f9000004b940000),
            b(0xbd44aa9da7ea0120),
            b(0xba247decfe981022),
        ],
        [
            b(0x3f94000064380000),
            b(0xbd5015d79fd24c70),
            b(0x3a2ec26c231ddb4c),
        ],
        [
            b(0x3f97ffff8ff80000),
            b(0xbd5a62a2b755f048),
            b(0xba2eebe936e9a3f9),
        ],
        [
            b(0x3f9c000048180000),
            b(0x3d1d1a1bbce5f580),
            b(0xba24dd25e141ad16),
        ],
        [
            b(0x3fa0000050ee0000),
            b(0xbd5b32450688d5e0),
            b(0x3a2577a1c80a65b0),
        ],
        [
            b(0x3fa2000014760000),
            b(0xbd3bac8f6c103d40),
            b(0xba1157a2472c9532),
        ],
        [
            b(0x3fa3fffff2440000),
            b(0xbd4fbab0c9d05aa0),
            b(0xba13680ffabf1a5b),
        ],
        [
            b(0x3fa5ffffb1ce0000),
            b(0x3d4ef9ec2ba49140),
            b(0xba224850720b73ab),
        ],
        [
            b(0x3fa7ffffd9600000),
            b(0x3d514e3a91abeff0),
            b(0xba140e3565c114dd),
        ],
        [
            b(0x3faa0000321c0000),
            b(0x3d3e33c6a0732340),
            b(0xba27e8c937a981d8),
        ],
        [
            b(0x3fabffffc56a0000),
            b(0xbd52076781ff0460),
            b(0xba296e054ec8f31e),
        ],
        [
            b(0x3fadffffdba40000),
            b(0xbd4ea8b4476edde0),
            b(0xb9e07bfb9fde770f),
        ],
        [
            b(0x3fb000001fda0000),
            b(0x3d55ed58a7ff2c40),
            b(0x39f512acbb219717),
        ],
    ],
    [
        [
            b(0x0000000000000000),
            b(0x0000000000000000),
            b(0x0000000000000000),
        ],
        [
            b(0x3f30002866000000),
            b(0xbd5329e31412b688),
            b(0x3a2279ddc3585863),
        ],
        [
            b(0x3f3fffed31000000),
            b(0x3d5546dcb40b0518),
            b(0xba26d048f41debec),
        ],
        [
            b(0x3f48000388000000),
            b(0x3d5fce6789678c88),
            b(0x3a24959dc2fea030),
        ],
        [
            b(0x3f50000668400000),
            b(0x3d5c5caec0aa6620),
            b(0xba289d58a2e0d287),
        ],
        [
            b(0x3f54000937000000),
            b(0xbd5df91bf5db20f8),
            b(0x3a2d4fc35005498a),
        ],
        [
            b(0x3f58000a2d800000),
            b(0x3d3e7464f400a700),
            b(0xba26365a147ce4a8),
        ],
        [
            b(0x3f5c00094a400000),
            b(0xbd5c55c526e65a68),
            b(0xba2a7ea2cf16d2ce),
        ],
        [
            b(0x3f60000345400000),
            b(0x3d48e815121136d0),
            b(0xba168f8f7a924fd6),
        ],
        [
            b(0x3f620000f6400000),
            b(0x3d57fb19a44da298),
            b(0xba2a05fc6ed4124d),
        ],
        [
            b(0x3f63fffdb7000000),
            b(0x3d5bfac3b1abe2e8),
            b(0xba09ab1f45a1efb1),
        ],
        [
            b(0x3f66000516a00000),
            b(0xbd402544d9faf830),
            b(0x3a2286c39adffa8c),
        ],
        [
            b(0x3f67fffff4200000),
            b(0xbd52878b893da790),
            b(0x3a2b55c5e09022b1),
        ],
        [
            b(0x3f6a00056f400000),
            b(0xbd59d7ccf4019608),
            b(0x3a2f4b05553fe340),
        ],
        [
            b(0x3f6bfffe65200000),
            b(0xbd5ee85f47c2b5a0),
            b(0x3a253fa913d4e9a6),
        ],
        [
            b(0x3f6e0001f7600000),
            b(0x3d42e594fb2af5e0),
            b(0xb9cafaec77ca8d86),
        ],
        [
            b(0x3f7000024a000000),
            b(0xbd5799935d030650),
            b(0xba0cacad0b61c964),
        ],
    ],
    [
        [
            b(0x0000000000000000),
            b(0x0000000000000000),
            b(0x0000000000000000),
        ],
        [
            b(0x3ef0014690000000),
            b(0xbd4743d8ea40a4d0),
            b(0xb9e75086a21c12ab),
        ],
        [
            b(0x3f00014c18000000),
            b(0x3d48e7fa3cf59080),
            b(0x3a2a11bdcdb1ace3),
        ],
        [
            b(0x3f07ff17c8000000),
            b(0x3d5118dbbcce8470),
            b(0x3a009806ecd19760),
        ],
        [
            b(0x3f0fffcbb8000000),
            b(0xbd5eaa70b2051e38),
            b(0x39e0d287c5aa12b4),
        ],
        [
            b(0x3f14004294000000),
            b(0x3d5602b04d79b0c8),
            b(0x39f8d2c8ddf31648),
        ],
        [
            b(0x3f1800a218000000),
            b(0xbd50a23112178630),
            b(0xba2c4652435118f1),
        ],
        [
            b(0x3f1bff9304000000),
            b(0xbd4385dc475c16b0),
            b(0xb9fe7288f74bbbda),
        ],
        [
            b(0x3f1ffff810000000),
            b(0x3d4355edcff4e190),
            b(0x3a0f8daae6c1db11),
        ],
        [
            b(0x3f22002ff2000000),
            b(0x3d23fbb7cd366140),
            b(0x3a293c0e5b4dca92),
        ],
        [
            b(0x3f23ffac90000000),
            b(0xbd39bde416de25c0),
            b(0xba2f4df1d74776b3),
        ],
        [
            b(0x3f25ffe340000000),
            b(0xbd521735d0955dc0),
            b(0xba21b0e10765842f),
        ],
        [
            b(0x3f28001b52000000),
            b(0x3d40c0949e968810),
            b(0xba1d3771c0b220f3),
        ],
        [
            b(0x3f2a0054c8000000),
            b(0x3d426936197b1050),
            b(0x3a2e59caa334554a),
        ],
        [
            b(0x3f2bffd6f0000000),
            b(0x3d427097b0b27d40),
            b(0x3a278a37896a0d1f),
        ],
        [
            b(0x3f2e00132c000000),
            b(0x3d3df1e084120280),
            b(0x3a1c61f449a4b5d5),
        ],
        [
            b(0x3f30002866000000),
            b(0xbd5329e31412b688),
            b(0x3a2279ddc3585863),
        ],
    ],
];
// END GENERATED LL

// BEGIN GENERATED CY from log2/log2.c cy (tools/tables)
pub(super) const CY: [[f64; 2]; 3] = [
    [b(0x3ff71547652b82fe), b(0x3c7777d0ffda0d24)],
    [b(0xbfe71547652b82fe), b(0xbc6777d0ffda0d24)],
    [b(0x3fdec709dc3a03fd), b(0x3c7d27e96be541e5)],
];
// END GENERATED CY

// BEGIN GENERATED CL from log2/log2.c cl (tools/tables)
pub(super) const CL: [f64; 3] = [
    b(0xbfd71547652b82fe),
    b(0x3fd2776c50f1ff14),
    b(0xbfcec709dc3eca5d),
];
// END GENERATED CL
