// Correctly-rounded arctangent of binary64 value.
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
// ExNative translated these tables into Rust from src/binary64/atan/atan.c of
// CORE-MATH at the pinned revision 4531625f19bbc37c122cb3a6d3084c00db98a70a.

//! The tables of `cr_atan`.

use crate::b;

/// This table contains 129 entries; the last, for j = 128 (pi/2), is {0, 0}.
/// `A[j][0]` approximates tan(pi/256*j)
/// `A[j][1]` approximates atan(`A[j][0]`) - pi/256*j
// BEGIN GENERATED A from atan/atan.c A (tools/tables)
pub(super) const A: [[f64; 2]; 129] = [
    [b(0x0000000000000000), b(0x0000000000000000)],
    [b(0x3f89224e047e368e), b(0x3c1a3ca6c727c59d)],
    [b(0x3f992346247a91f0), b(0x3bf138b0ef96a186)],
    [b(0x3fa2dbaae9a05db0), b(0x3c436e7f8a3f5e42)],
    [b(0x3fa927278a3b1162), b(0xbbfac986efb92662)],
    [b(0x3faf7495ea3f3783), b(0x3c406ec8011ee816)],
    [b(0x3fb2e239ccff3831), b(0xbc5858437d431332)],
    [b(0x3fb60b9f7597fdec), b(0xbc3cebd13eb7c513)],
    [b(0x3fb936bb8c5b2da2), b(0xbc5840cac0d81db5)],
    [b(0x3fbc63ce377fc802), b(0x3c5400b0fdaa109e)],
    [b(0x3fbf93183a8db9e9), b(0x3c40e04e06c86e72)],
    [b(0x3fc1626d85a91e70), b(0x3c4f7ad829163ca7)],
    [b(0x3fc2fcac73a60640), b(0xbc52680735ce2cd8)],
    [b(0x3fc4986a74cf4e57), b(0xbc690559690b42e4)],
    [b(0x3fc635c990ce0d36), b(0x3c591d29110b41aa)],
    [b(0x3fc7d4ec54fb5968), b(0xbc4ea90e27182780)],
    [b(0x3fc975f5e0553158), b(0xbc2dc82ac14e3e1c)],
    [b(0x3fcb1909efd8b762), b(0xbc573a10fd13daaf)],
    [b(0x3fccbe4ceb4b4cf2), b(0xbc63a7ffbeabda0b)],
    [b(0x3fce65e3f27c9f2a), b(0xbc6db6627a24d523)],
    [b(0x3fd007fa758626ae), b(0xbc645f97dd3099f6)],
    [b(0x3fd0de53475f3b3c), b(0xbc66293f68741816)],
    [b(0x3fd1b6103d3597e9), b(0xbc6ab240d40633e9)],
    [b(0x3fd28f459ecad74d), b(0xbc2de34d14e832e0)],
    [b(0x3fd36a08355c63dc), b(0x3c6af540d9fb4926)],
    [b(0x3fd4466d542bac92), b(0x3c6da60fdbc82ac4)],
    [b(0x3fd5248ae1701b17), b(0xbc792a601170138a)],
    [b(0x3fd604775fbb27df), b(0xbc67f1fca1d5d15b)],
    [b(0x3fd6e649f7d78649), b(0xbc64e223ea716c7b)],
    [b(0x3fd7ca1a832d0f84), b(0x3c7b24c824ac51fc)],
    [b(0x3fd8b00196b3d022), b(0x3c64314cd132ba43)],
    [b(0x3fd998188e816bf0), b(0xbc711f1e0817879a)],
    [b(0x3fda827999fcef32), b(0xbc6c3dea4dbad538)],
    [b(0x3fdb6f3fc8c61e5b), b(0x3c660d1b780ee3eb)],
    [b(0x3fdc5e87185e67b6), b(0xbc4ab5edb7dfa545)],
    [b(0x3fdd506c82a2c800), b(0xbc68e1437048b5bd)],
    [b(0x3fde450e0d273e7a), b(0xbc706951c97b050f)],
    [b(0x3fdf3c8ad985d9ee), b(0xbc414af9522ab518)],
    [b(0x3fe01b819b5a7cf7), b(0xbc7aba0d7d97d1f2)],
    [b(0x3fe09a4c59bd0d4d), b(0x3c4095bc4ebc2c42)],
    [b(0x3fe11ab7190834ec), b(0x3c8798826fa27774)],
    [b(0x3fe19cd3fe8e405d), b(0x3c8008f6258fc98f)],
    [b(0x3fe220b5ef047825), b(0xbc5462af7ceb7de6)],
    [b(0x3fe2a6709a74f289), b(0xbc71184dfd78b472)],
    [b(0x3fe32e1889047ffd), b(0x3c79141876dc40c5)],
    [b(0x3fe3b7c3289ed6f3), b(0x3c8481c20189726c)],
    [b(0x3fe44386db9ce5db), b(0x3c82e851bd025441)],
    [b(0x3fe4d17b087b265d), b(0x3c713ada9b8bc419)],
    [b(0x3fe561b82ab7f990), b(0xbc805b4c3c4cbee8)],
    [b(0x3fe5f457e4f4812e), b(0xbc85619249bd96f1)],
    [b(0x3fe6897514751db6), b(0xbc6b0a0fbcafc671)],
    [b(0x3fe7212be621be6d), b(0xbc819ff2dc66da45)],
    [b(0x3fe7bb99ed2990cf), b(0x3c81320449592d92)],
    [b(0x3fe858de3b716571), b(0xbc81fddcd2f3da8e)],
    [b(0x3fe8f9197bf85eeb), b(0x3c6d44a42e35cc97)],
    [b(0x3fe99c6e0f634394), b(0xbc7585a178b4a18d)],
    [b(0x3fea43002ae42850), b(0x3c6f95a531b3a970)],
    [b(0x3feaecf5f9ba35a6), b(0xbc396c2d43ca3392)],
    [b(0x3feb9a77c18c1af2), b(0xbc6a5bed94b05def)],
    [b(0x3fec4bb009e77983), b(0x3c454509d2bff511)],
    [b(0x3fed00cbc7384d2e), b(0xbc6b4c867cef300c)],
    [b(0x3fedb9fa89953fcf), b(0xbc1ddfac663d6bc6)],
    [b(0x3fee776eafc91706), b(0xbc7a510683ff7cb6)],
    [b(0x3fef395d9f0e3c92), b(0x3c44fdcd8e4e8710)],
    [b(0x3ff0000000000000), b(0x0000000000000000)],
    [b(0x3ff065c900aaf2d8), b(0xbc8deec7fc9042ad)],
    [b(0x3ff0ce29d0883c99), b(0xbc8395ae45e0657d)],
    [b(0x3ff139447e6a86ee), b(0x3c8332cf301a97f3)],
    [b(0x3ff1a73d55278c4b), b(0xbc86cc8c4b78213b)],
    [b(0x3ff2183b0c4573ff), b(0x3c870a90841da57a)],
    [b(0x3ff28c66fdaf8f09), b(0xbc6ba39bad450ee0)],
    [b(0x3ff303ed61109e20), b(0xbc88692946d9f93c)],
    [b(0x3ff37efd8d87607e), b(0x3c63b711bf765b58)],
    [b(0x3ff3fdca42847507), b(0x3c7c21387985b081)],
    [b(0x3ff48089f8bf42cc), b(0xbc87ddb19d3d0efc)],
    [b(0x3ff507773c537ead), b(0xbc7f5e354cf971f3)],
    [b(0x3ff592d11142fa55), b(0xbc700f0ad675330d)],
    [b(0x3ff622db63c8ecc2), b(0xbc82c93f50ab2c0e)],
    [b(0x3ff6b7df86265200), b(0x3c7bec391adc37d5)],
    [b(0x3ff7522cbdd428a8), b(0xbc69686ddc9ffcf5)],
    [b(0x3ff7f218e25a7461), b(0xbc78d16529514246)],
    [b(0x3ff89801106cc709), b(0xbc8092f51e9c2803)],
    [b(0x3ff9444a7462122a), b(0xbc807c06755404c4)],
    [b(0x3ff9f7632fa9e871), b(0x3c802e0d43abc92b)],
    [b(0x3ffab1c35d8a74ea), b(0x3c5d0184e48af6f7)],
    [b(0x3ffb73ee3c3ef16a), b(0x3c773be957380bc2)],
    [b(0x3ffc3e738086bc0f), b(0xbc702b6e26c84462)],
    [b(0x3ffd11f0dae40609), b(0x3c525c4f3ffa6e1f)],
    [b(0x3ffdef13b73c1406), b(0xbc5e302db3c6823f)],
    [b(0x3ffed69b4153a45d), b(0x3c73207830326c0e)],
    [b(0x3fffc95abad6cf4a), b(0xbc66308cee7927bf)],
    [b(0x4000641e192ceab3), b(0xbc70147ebf0df4c5)],
    [b(0x4000ea21d716fbf7), b(0xbc7168533cc41d8b)],
    [b(0x40017749711a6679), b(0xbc652a0b0333e9c5)],
    [b(0x40020c36c6a7f38e), b(0x3c68659eece35395)],
    [b(0x4002a99f50fd4f4f), b(0x3c820fcad18cb36f)],
    [b(0x4003504f333f9de6), b(0xbc752afdbd5a8c74)],
    [b(0x4004012ce2586a17), b(0xbc79747a792907d7)],
    [b(0x4004bd3d87fe0650), b(0x3c790c59393b52c8)],
    [b(0x400585aa4e1530fa), b(0x3c7af6934f13a3a8)],
    [b(0x40065bc6cc825147), b(0xbc48534dcab5ad3e)],
    [b(0x40074118e4b6a7c8), b(0xbc7555aa8bfca9a1)],
    [b(0x400837626d70fdb8), b(0xbc556b3fee9ca72b)],
    [b(0x400940ad30abc792), b(0x3c54b3fdd4fdc06c)],
    [b(0x400a5f59e90600dd), b(0x3c6285d367c55ddc)],
    [b(0x400b9633283b6d14), b(0xbc48712976f17a16)],
    [b(0x400ce885653127e7), b(0xbc3abe8ab65d49fc)],
    [b(0x400e5a3de972a377), b(0x3c5cd9be81ad764b)],
    [b(0x400ff01305ecd8dc), b(0x3c4742c2922656fa)],
    [b(0x4010d7dc7cff4c9e), b(0xbc77c842978bee09)],
    [b(0x4011d0143e71565f), b(0x3c67bc7dea7c3c03)],
    [b(0x4012e4ff1626b949), b(0x3c4aefbe25b404e9)],
    [b(0x40141bfee2424771), b(0xbc34bcfaaa95cb2c)],
    [b(0x40157be4eaa5e11b), b(0x3c50fe741e4ec679)],
    [b(0x40170d751908c1b1), b(0x3c5fe74a5b0ec709)],
    [b(0x4018dc25c117782b), b(0x3c50ca1c19f710ef)],
    [b(0x401af73f4ca3310f), b(0x3c52867b40ba77d6)],
    [b(0x401d7398d15e70db), b(0x3c60fd4e0d4b1547)],
    [b(0x4020372fb36b87e2), b(0x3c5c16c9ecc1621d)],
    [b(0x402208dbdae055ef), b(0x3c56b81a36e75e8c)],
    [b(0x40244e6c595afdcc), b(0xbc57c22045771848)],
    [b(0x4027398c57f3f1ad), b(0x3c5970503be105c0)],
    [b(0x402b1d03c03d2f7f), b(0xbc3f299d010aead2)],
    [b(0x403046e9fe60a77e), b(0x3c5d2b61deff33ec)],
    [b(0x40345affed201b55), b(0x3bf0e84d9567203a)],
    [b(0x403b267195b1ffae), b(0xbbfad44b44b92653)],
    [b(0x40445e2455e4aaa7), b(0xbc3296d577b5e21d)],
    [b(0x40545eed6854ce99), b(0x3c02db53886013ca)],
    [b(0x0000000000000000), b(0x0000000000000000)],
];
// END GENERATED A

/// `C` is an array with coefficients of a crude piecewise quadratic
/// approximation of atan for a range reduction purpose (to determine index j)
// BEGIN GENERATED C from atan/atan.c c (tools/tables)
pub(super) const C: [[u16; 3]; 31] = [
    [419, 81, 0],
    [500, 81, 0],
    [582, 163, 0],
    [745, 163, 0],
    [908, 326, 0],
    [1234, 326, 0],
    [1559, 651, 0],
    [2210, 650, 1],
    [2860, 1299, 3],
    [4156, 1293, 4],
    [5444, 2569, 24],
    [7989, 2520, 32],
    [10476, 4917, 168],
    [15224, 4576, 200],
    [19601, 8341, 838],
    [27105, 6648, 731],
    [33036, 10210, 1998],
    [41266, 6292, 1117],
    [46469, 7926, 2048],
    [52375, 4038, 849],
    [55587, 4591, 1291],
    [58906, 2172, 479],
    [60612, 2390, 688],
    [62325, 1107, 247],
    [63192, 1207, 349],
    [64056, 556, 124],
    [64491, 605, 175],
    [64923, 278, 62],
    [65141, 303, 88],
    [65358, 139, 31],
    [65467, 151, 44],
];
// END GENERATED C
