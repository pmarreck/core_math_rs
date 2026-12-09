// Correctly-rounded tangent function for binary64 value.
//
// Copyright (c) 2022-2025 Paul Zimmermann and Tom Hubrecht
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
// ExNative translated these tables into Rust from src/binary64/tan/tan.c of CORE-MATH at the pinned revision 4531625f19bbc37c122cb3a6d3084c00db98a70a.
// Source map: `SC_2` is rows 65 to 128 of the table `SC` (lines 1208-1271 of tan.c).

//! The table `SC[i]` of `cr_tan`: for each i, 0 <= i < 256, xi = i/2^11 + SC[i][0], and SC[i][1] and SC[i][2] approximate sin2pi(xi) and cos2pi(xi) with 53+15 bits of accuracy.
//! Part 2: rows 65 to 128.

use crate::b;

// BEGIN GENERATED SC_2 from tan/tan.c SC (tools/tables)
pub(super) const SC_2: [[f64; 3]; 64] = [
    [
        b(0x3e1ac63eda000000),
        b(0x3fc8f8b851098588),
        b(0x3fef6297cef0cdd6),
    ], // 64
    [
        b(0x3e427ef489c00000),
        b(0x3fc95b4a5b9f2ceb),
        b(0x3fef5da6e7820551),
    ], // 65
    [
        b(0x3e1ae89370000000),
        b(0x3fc9bdcc07900146),
        b(0x3fef58a2b0689c82),
    ], // 66
    [
        b(0x3e2eb48c7e000000),
        b(0x3fca203e4a4f950e),
        b(0x3fef538b1d392049),
    ], // 67
    [
        b(0xbe2bfd282f000000),
        b(0x3fca829ffaad0d79),
        b(0x3fef4e603d51f1aa),
    ], // 68
    [
        b(0x3e27ccf638000000),
        b(0x3fcae4f1fa80e1b5),
        b(0x3fef492204c5ef9e),
    ], // 69
    [
        b(0xbe32435c57800000),
        b(0x3fcb4732b72ebc86),
        b(0x3fef43d0890e1e72),
    ], // 70
    [
        b(0x3e10293fec000000),
        b(0x3fcba9634155f866),
        b(0x3fef3e6bbb6c2ea4),
    ], // 71
    [
        b(0xbe27bb1f92000000),
        b(0x3fcc0b82461f65e0),
        b(0x3fef38f3ae6f9afc),
    ], // 72
    [
        b(0x3e227aaebc000000),
        b(0x3fcc6d906faacf65),
        b(0x3fef3368589e17a2),
    ], // 73
    [
        b(0xbe42e2bcd5000000),
        b(0x3fcccf8c3f74a6c9),
        b(0x3fef2dc9cfb5fa74),
    ], // 74
    [
        b(0xbe16f070ac000000),
        b(0x3fcd31773ba218a8),
        b(0x3fef2817fd4d045b),
    ], // 75
    [
        b(0x3e2469adfc000000),
        b(0x3fcd935004779e57),
        b(0x3fef2252f59c122d),
    ], // 76
    [
        b(0x3df4f51c18000000),
        b(0x3fcdf5164301377a),
        b(0x3fef1c7abdeaa3ef),
    ], // 77
    [
        b(0x3e278e44da000000),
        b(0x3fce56ca4202807c),
        b(0x3fef168f51c5d5d5),
    ], // 78
    [
        b(0x3df49bb5f8000000),
        b(0x3fceb86b4a1b7e9b),
        b(0x3fef1090bc4b6800),
    ], // 79
    [
        b(0xbe367ba541000000),
        b(0x3fcf19f9369d5e93),
        b(0x3fef0a7effdc937f),
    ], // 80
    [
        b(0x3e2c0cab95000000),
        b(0x3fcf7b74ab7219d2),
        b(0x3fef045a1219e594),
    ], // 81
    [
        b(0xbe12b77e32000000),
        b(0x3fcfdcdc0ca3288d),
        b(0x3feefe220cf5c751),
    ], // 82
    [
        b(0xbdee0d8cb0000000),
        b(0x3fd01f18054c8362),
        b(0x3feef7d6e54c347d),
    ], // 83
    [
        b(0xbe2ecd5b9c000000),
        b(0x3fd04fb7f6d35d68),
        b(0x3feef178a6f9a987),
    ], // 84
    [
        b(0x3e2eb24de5000000),
        b(0x3fd0804e1d369ff2),
        b(0x3feeeb074934fdf0),
    ], // 85
    [
        b(0x3e14a897c4000000),
        b(0x3fd0b0d9d7b0d042),
        b(0x3feee482e14bcde0),
    ], // 86
    [
        b(0x3e1336c376000000),
        b(0x3fd0e15b555e7bec),
        b(0x3feeddeb6908ca8c),
    ], // 87
    [
        b(0xbe03952d90000000),
        b(0x3fd111d25efd48b8),
        b(0x3feed740e7eb8dd6),
    ], // 88
    [
        b(0x3e0fc2a5d4000000),
        b(0x3fd1423ef5c7e1bd),
        b(0x3feed0835dc24e89),
    ], // 89
    [
        b(0x3e2a88ed37000000),
        b(0x3fd172a0eb8361da),
        b(0x3feec9b2d0ec8288),
    ], // 90
    [
        b(0xbe48ca4cb9400000),
        b(0x3fd1a2f7b10b6d70),
        b(0x3feec2cf55d6117c),
    ], // 91
    [
        b(0x3e40144524000000),
        b(0x3fd1d3446fd0cd3f),
        b(0x3feebbd8c1d62f96),
    ], // 92
    [
        b(0xbe3abf810c000000),
        b(0x3fd203855b85f89a),
        b(0x3feeb4cf57454132),
    ], // 93
    [
        b(0x3e35d4c5d5800000),
        b(0x3fd233bbcca40561),
        b(0x3feeadb2e40746ca),
    ], // 94
    [
        b(0xbe2a1b0c58000000),
        b(0x3fd263e685b1d714),
        b(0x3feea68396d87754),
    ], // 95
    [
        b(0xbe277c8dac000000),
        b(0x3fd294061d2eb611),
        b(0x3fee9f41597393c8),
    ], // 96
    [
        b(0x3e1915540e000000),
        b(0x3fd2c41a580014cf),
        b(0x3fee97ec348fb87f),
    ], // 97
    [
        b(0xbe3abb6d9b000000),
        b(0x3fd2f422b2d0990c),
        b(0x3fee90843c55b996),
    ], // 98
    [
        b(0xbe3b8ee5d5800000),
        b(0x3fd3241f8cea2836),
        b(0x3fee890962268c49),
    ], // 99
    [
        b(0xbe31cd2982800000),
        b(0x3fd35410a8396266),
        b(0x3fee817baf85c094),
    ], // 100
    [
        b(0xbdfe216af0000000),
        b(0x3fd383f5e08283e2),
        b(0x3fee79db2a188b0a),
    ], // 101
    [
        b(0xbe024afc30000000),
        b(0x3fd3b3cef6993c0b),
        b(0x3fee7227dbf82004),
    ], // 102
    [
        b(0xbe0aa1657c000000),
        b(0x3fd3e39be4767224),
        b(0x3fee6a61c62d5274),
    ], // 103
    [
        b(0xbe1c5b65fa000000),
        b(0x3fd4135c898485bb),
        b(0x3fee6288ee07fea5),
    ], // 104
    [
        b(0x3df23e8978000000),
        b(0x3fd44310de3c284b),
        b(0x3fee5a9d54bbd26c),
    ], // 105
    [
        b(0xbe22b1d77a000000),
        b(0x3fd472b8976d498d),
        b(0x3fee529f06cb187d),
    ], // 106
    [
        b(0xbe0daaa348000000),
        b(0x3fd4a253cb97efd1),
        b(0x3fee4a8e007231a2),
    ], // 107
    [
        b(0xbe3322f570800000),
        b(0x3fd4d1e2260c3422),
        b(0x3fee426a500f6e33),
    ], // 108
    [
        b(0x3e264758e8000000),
        b(0x3fd50163eca0b337),
        b(0x3fee3a33e996b722),
    ], // 109
    [
        b(0x3e31248627800000),
        b(0x3fd530d89a17e007),
        b(0x3fee31eae3fb917b),
    ], // 110
    [
        b(0xbe46c3416cc00000),
        b(0x3fd5603fcf8cd8a3),
        b(0x3fee298f502a579b),
    ], // 111
    [
        b(0x3e2ab481ff000000),
        b(0x3fd58f9a896aa209),
        b(0x3fee2121016e14fc),
    ], // 112
    [
        b(0xbe26eb838b000000),
        b(0x3fd5bee77aaf890b),
        b(0x3fee18a032eb4df5),
    ], // 113
    [
        b(0xbdfd159b80000000),
        b(0x3fd5ee2734efeef5),
        b(0x3fee100ccaa6bd78),
    ], // 114
    [
        b(0xbdda42e4a0000000),
        b(0x3fd61d595bedeabc),
        b(0x3fee0766d944915e),
    ], // 115
    [
        b(0xbe143d0dc0000000),
        b(0x3fd64c7dd5cc0cd1),
        b(0x3fedfeae63903034),
    ], // 116
    [
        b(0xbe48c7bdb7000000),
        b(0x3fd67b9453ca2122),
        b(0x3fedf5e378482eae),
    ], // 117
    [
        b(0x3e11c0ead6000000),
        b(0x3fd6aa9d844c980a),
        b(0x3feded05f6a23a52),
    ], // 118
    [
        b(0x3e07d52600000000),
        b(0x3fd6d99867e90d92),
        b(0x3fede4160e97b2e2),
    ], // 119
    [
        b(0x3e3924e036800000),
        b(0x3fd7088555d3c816),
        b(0x3feddb13afb14e37),
    ], // 120
    [
        b(0xbe174b7c3e000000),
        b(0x3fd73763c09fba09),
        b(0x3fedd1fef5335416),
    ], // 121
    [
        b(0xbe17943ad0000000),
        b(0x3fd766340685c982),
        b(0x3fedc8d7ccf2567a),
    ], // 122
    [
        b(0x3e279dd614000000),
        b(0x3fd794f5f7522b88),
        b(0x3fedbf9e402aa5c3),
    ], // 123
    [
        b(0x3e17b64f32000000),
        b(0x3fd7c3a939c32d81),
        b(0x3fedb652607e0db1),
    ], // 124
    [
        b(0xbe32bea5ce800000),
        b(0x3fd7f24db825141c),
        b(0x3fedacf43268b5b0),
    ], // 125
    [
        b(0x3e1733c024000000),
        b(0x3fd820e3b8bf15a0),
        b(0x3feda383a7aed887),
    ], // 126
    [
        b(0xbe4eac0fc9400000),
        b(0x3fd84f6a51d077b3),
        b(0x3fed9a00efd84537),
    ], // 127
];
// END GENERATED SC_2
