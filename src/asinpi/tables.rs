// Correctly-rounded binary64 asinpi function.
//
// Copyright (c) 2022-2025 Alexei Sibidanov and Paul Zimmermann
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
// ExNative translated these tables into Rust from src/binary64/asinpi/asinpi.c of CORE-MATH at the revision pinned in flake.nix.

//! The tables of the port of asinpi/asinpi.c.

/// The table `s` of asinpi/asinpi.c.
// BEGIN GENERATED S from asinpi/asinpi.c s (tools/tables)
pub(super) const S: [u64; 65] = [
    0x0000000000000000,
    0x03242abef46ccfbf,
    0x0647d97c437604f9,
    0x096a9049670cfae6,
    0x0c8bd35e14da15f0,
    0x0fab272b54b9871a,
    0x12c8106e8e613a22,
    0x15e214448b3fc654,
    0x18f8b83c69a60ab6,
    0x1c0b826a7e4f62fc,
    0x1f19f97b215f1aaf,
    0x2223a4c563eceec1,
    0x25280c5dab3e0b51,
    0x2826b9282ecc0286,
    0x2b1f34eb563fb9fc,
    0x2e110a61f48b3d5d,
    0x30fbc54d5d52c5a3,
    0x33def28751db145b,
    0x36ba2013c2b98056,
    0x398cdd326388bc2d,
    0x3c56ba700dec763c,
    0x3f1749b7f13573f6,
    0x41ce1e648bffb65a,
    0x447acd506d2c8a10,
    0x471cece6b9a321b2,
    0x49b41533744b7aa2,
    0x4c3fdff385c0d384,
    0x4ebfe8a48142e4f1,
    0x5133cc9424775860,
    0x539b2aef8f97a44f,
    0x55f5a4d233b27e8a,
    0x5842dd5474b37b6d,
    0x5a827999fcef3242,
    0x5cb420dfbffe590d,
    0x5ed77c89aabebb78,
    0x60ec382ffe5db748,
    0x62f201ac545d02d3,
    0x64e88926498fed3d,
    0x66cf811fce1d02cf,
    0x68a69e81189e0776,
    0x6a6d98a43a868c0c,
    0x6c2429605407fe6d,
    0x6dca0d1465b8f643,
    0x6f5f02b1be54a67d,
    0x70e2cbc602f6c348,
    0x72552c84d047d3da,
    0x73b5ebd0f31dcbc3,
    0x7504d3453724e6b1,
    0x7641af3cca3518a2,
    0x776c4edb3308f183,
    0x78848413da1b92fe,
    0x798a23b1238447ba,
    0x7a7d055b18b76976,
    0x7b5d039da1258cf4,
    0x7c29fbee48c35ca9,
    0x7ce3ceb193962314,
    0x7d8a5f3fdd72c0ab,
    0x7e1d93e9c52ea4d5,
    0x7e9d55fc22945a85,
    0x7f0991c3867f4d1e,
    0x7f62368f44949678,
    0x7fa736b40620e854,
    0x7fd8878de5b5f78e,
    0x7ff62182133432ec,
    0x7fffffffffffffff,
];
// END GENERATED S

/// The table `sh` of asinpi/asinpi.c.
// BEGIN GENERATED SH from asinpi/asinpi.c sh (tools/tables)
pub(super) const SH: [u64; 65] = [
    0x0000000000000000,
    0xc90aafbd1b33efca,
    0x91f65f10dd813e6f,
    0x5aa41259c33eb998,
    0x22f4d78536857c3b,
    0xeac9cad52e61c68a,
    0xb2041ba3984e8898,
    0x78851122cff19532,
    0x3e2e0f1a6982ad93,
    0x02e09a9f93d8bf28,
    0xc67e5ec857c6abd2,
    0x88e93158fb3bb04a,
    0x4a03176acf82d45b,
    0x09ae4a0bb300a193,
    0xc7cd3ad58fee7f08,
    0x8442987d22cf576a,
    0x3ef1535754b168d3,
    0xf7bca1d476c516db,
    0xae8804f0ae6015b3,
    0x63374c98e22f0b43,
    0x15ae9c037b1d8f07,
    0xc5d26dfc4d5cfda2,
    0x73879922ffed9698,
    0x1eb3541b4b228437,
    0xc73b39ae68c86c97,
    0x6d054cdd12dea896,
    0x0ff7fce17034e103,
    0xaffa292050b93c7c,
    0x4cf325091dd61807,
    0xe6cabbe3e5e913c3,
    0x7d69348cec9fa2a3,
    0x10b7551d2cdedb5d,
    0xa09e667f3bcc908b,
    0x2d0837efff964354,
    0xb5df226aafaede16,
    0x3b0e0bff976dd218,
    0xbc806b151740b4e8,
    0x3a22499263fb4f50,
    0xb3e047f38740b3c4,
    0x29a7a0462781ddaf,
    0x9b66290ea1a3033f,
    0x090a581501ff9b65,
    0x728345196e3d90e6,
    0xd7c0ac6f95299f69,
    0x38b2f180bdb0d23f,
    0x954b213411f4f682,
    0xed7af43cc772f0c2,
    0x4134d14dc939ac43,
    0x906bcf328d4628b0,
    0xdb13b6ccc23c60f1,
    0x212104f686e4bfad,
    0x6288ec48e111ee95,
    0x9f4156c62dda5d83,
    0xd740e76849633d06,
    0x0a7efb9230d72a59,
    0x38f3ac64e588c509,
    0x6297cff75cb02ac4,
    0x8764fa714ba93565,
    0xa7557f08a516a17d,
    0xc26470e19fd347b2,
    0xd88da3d125259e08,
    0xe9cdad01883a1522,
    0xf621e3796d7de3a8,
    0xfd886084cd0cbb2b,
    0x0000000000000000,
];
// END GENERATED SH

/// The table `a` of asinpi/asinpi.c.
// BEGIN GENERATED A from asinpi/asinpi.c a (tools/tables)
pub(super) const A: [u64; 4] = [
    0x002aaaaaaaaaaaaa,
    0x0000133333333344,
    0x0000000b6db6d69d,
    0x0000000007c7aa6f,
];
// END GENERATED A

/// The table `b` of asinpi/asinpi.c.
// BEGIN GENERATED B from asinpi/asinpi.c b (tools/tables)
pub(super) const B: [u64; 5] = [
    0xaaaaaaaaaaaaaaaa,
    0x0004cccccccccccc,
    0x0000002db6db6db6,
    0x0000000001f1c71c,
    0x00000000000016e8,
];
// END GENERATED B
