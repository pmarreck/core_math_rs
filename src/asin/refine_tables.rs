// Correctly-rounded binary64 arcsine function.
//
// Copyright (c) 2022-2026 Alexei Sibidanov <sibid@uvic.ca>.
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
// ExNative translated these tables into Rust from src/binary64/asin/asin.c of CORE-MATH at the pinned revision 4531625f19bbc37c122cb3a6d3084c00db98a70a.
// Source map: `S` is `s` of as_asin_refine and `DB` is `db` of as_asin_database (asin.c lines 273-345 and from 351).

//! The tables of the accurate path of `cr_asin`.

use crate::b;

/// sin(pi/64*j) in the double-double format (smallest term first); the same
/// table as in acos.c.
// BEGIN GENERATED S from asin/asin.c s (tools/tables)
pub(super) const S: [[f64; 2]; 33] = [
    [b(0x0000000000000000), b(0x0000000000000000)],
    [b(0xbc2912bd0d569a90), b(0x3fa91f65f10dd814)],
    [b(0xbc3e2718d26ed688), b(0x3fb917a6bc29b42c)],
    [b(0x3c513000a89a11e0), b(0x3fc2c8106e8e613a)],
    [b(0xbc626d19b9ff8d82), b(0x3fc8f8b83c69a60b)],
    [b(0xbc642deef11da2c4), b(0x3fcf19f97b215f1b)],
    [b(0xbc75d28da2c4612d), b(0x3fd294062ed59f06)],
    [b(0xbc1efdc0d58cf620), b(0x3fd58f9a75ab1fdd)],
    [b(0xbc672cedd3d5a610), b(0x3fd87de2a6aea963)],
    [b(0x3c65b362cb974183), b(0x3fdb5d1009e15cc0)],
    [b(0x3c5e0d891d3c6841), b(0x3fde2b5d3806f63b)],
    [b(0xbc8a5a014347406c), b(0x3fe073879922ffee)],
    [b(0x3c8b25dd267f6600), b(0x3fe1c73b39ae68c8)],
    [b(0xbc6efcc626f74a6f), b(0x3fe30ff7fce17035)],
    [b(0x3c68076a2cfdc6b3), b(0x3fe44cf325091dd6)],
    [b(0xbc875720992bfbb2), b(0x3fe57d69348ceca0)],
    [b(0xbc8bdd3413b26456), b(0x3fe6a09e667f3bcd)],
    [b(0xbc70f537acdf0ad7), b(0x3fe7b5df226aafaf)],
    [b(0xbc82c5e12ed1336d), b(0x3fe8bc806b151741)],
    [b(0xbc830ee286712474), b(0x3fe9b3e047f38741)],
    [b(0x3c39f630e8b6dac8), b(0x3fea9b66290ea1a3)],
    [b(0xbc8bc69f324e6d61), b(0x3feb728345196e3e)],
    [b(0xbc76e0b1757c8d07), b(0x3fec38b2f180bdb1)],
    [b(0xbc5e7b6bb5ab58ae), b(0x3feced7af43cc773)],
    [b(0x3c7457e610231ac2), b(0x3fed906bcf328d46)],
    [b(0xbc8014c76c126527), b(0x3fee212104f686e5)],
    [b(0x3c8760b1e2e3f81e), b(0x3fee9f4156c62dda)],
    [b(0x3c752c7adc6b4989), b(0x3fef0a7efb9230d7)],
    [b(0x3c7562172a361fd3), b(0x3fef6297cff75cb0)],
    [b(0xbc87a0a8ca13571f), b(0x3fefa7557f08a517)],
    [b(0xbc887df6378811c7), b(0x3fefd88da3d12526)],
    [b(0xbc6c57bc2e24aa15), b(0x3feff621e3796d7e)],
    [b(0x0000000000000000), b(0x3ff0000000000000)],
];
// END GENERATED S

/// The 64-bit encoding of |x| for the exceptional cases, sorted by increasing
/// first values (those marked with * in the C are required only without FMA
/// contraction).
// BEGIN GENERATED DB from asin/asin.c db (tools/tables)
pub(super) const DB: [[f64; 3]; 29] = [
    [
        b(0x3e57137449123ef6),
        b(0x3e57137449123ef7),
        b(0xbaffffffffffffff),
    ],
    [
        b(0x3e5d12ed0af1a27e),
        b(0x3e5d12ed0af1a27f),
        b(0xb7963676aa7969aa),
    ],
    [
        b(0x3e851c4b960778f5),
        b(0x3e851c4b9607790d),
        b(0x3b2fffffffffffff),
    ],
    [
        b(0x3e93cfc2a006a414),
        b(0x3e93cfc2a006a465),
        b(0xb7c1e68bc303367c),
    ],
    [
        b(0x3e9cbaa95dadb559),
        b(0x3e9cbaa95dadb650),
        b(0x37f742593ef4c3d3),
    ],
    [
        b(0x3ebacd69f89ad8f1),
        b(0x3ebacd69f89ae57a),
        b(0x381b0ddfe3e29b3c),
    ],
    [
        b(0x3ef2bffffffc233b),
        b(0x3ef2c00000006ddd),
        b(0xb851c26f2054c230),
    ],
    [
        b(0x3efff0f3022b2e9d),
        b(0x3efff0f3024065e7),
        b(0xbb9ffffffffffffe),
    ],
    [
        b(0x3f13217783d70d1d),
        b(0x3f132177841ffbef),
        b(0xbbbfffffffffffff),
    ],
    [
        b(0x3f1c373ff4aad79b),
        b(0x3f1c373ff594d65b),
        b(0xbbbfffffffffffff),
    ],
    [
        b(0x3f6b3f28593cad2f),
        b(0x3f6b3f2ba40dbc66),
        b(0xb8b27ca20c684481),
    ],
    [
        b(0x3f8e17b3f6bb5e6e),
        b(0x3f8e17faefac7797),
        b(0xb8f15a1c95184d1b),
    ],
    [
        b(0x3f941d60a76a82ed),
        b(0x3f941db571d96126),
        b(0xb8ddf34bcdacf353),
    ],
    [
        b(0x3f9921c0a0486537),
        b(0x3f99226605233224),
        b(0xb9338e672f1696d5),
    ],
    [
        b(0x3f99c360a8dd681a),
        b(0x3f99c412d62c1440),
        b(0x3911edd261167baf),
    ],
    [
        b(0x3f9d6315f7ee7e01),
        b(0x3f9d641e6d5e769a),
        b(0xb92af7dec023f5b9),
    ],
    [
        b(0x3f9ea6fdc56fc61a),
        b(0x3f9ea829e3e988e5),
        b(0xb92f358e90326f9a),
    ],
    [
        b(0x3fa2749dc4d19c6d),
        b(0x3fa275a3d78c01ec),
        b(0x39149ab71c17bd11),
    ],
    [
        b(0x3fa69768dc89bb00),
        b(0x3fa69949b3d51fb1),
        b(0xb8e14b91318650e8),
    ],
    [
        b(0x3faa4816b2066707),
        b(0x3faa4b0bfb0454d5),
        b(0x3c4fffffffffffff),
    ],
    [
        b(0x3fad77b117f230d6),
        b(0x3fad7bdcd778049f),
        b(0x38daafc31a59e093),
    ],
    [
        b(0x3fafc7a07b2549aa),
        b(0x3fafccdc252cad1f),
        b(0xb92dc02fdac5159a),
    ],
    [
        b(0x3fb2df0542154f1b),
        b(0x3fb2e36813a98740),
        b(0xb9363abaa885a4da),
    ],
    [
        b(0x3fb51cf5db1b1956),
        b(0x3fb5231b416ba885),
        b(0xb93e1e3f45d0bec3),
    ],
    [
        b(0x3fcd0ef799001ba9),
        b(0x3fcd5064e6fe82c5),
        b(0xb9284b9ecb11e241),
    ],
    [
        b(0x3fd4a8e1a96e38e3),
        b(0x3fd50954b7bbf87b),
        b(0xb93b9f88cfb1ef42),
    ],
    [
        b(0x3fdceee68154d1c9),
        b(0x3fde05b0e0a809bc),
        b(0x394117d6aecd2594),
    ],
    [
        b(0x3fdda4e0e6c717a5),
        b(0x3fded25c5eb8c916),
        b(0xb9289e120e5744a5),
    ],
    [
        b(0x3fde9950730c4696),
        b(0x3fdfe767739d0f6d),
        b(0x38716376667a73f3),
    ],
];
// END GENERATED DB
