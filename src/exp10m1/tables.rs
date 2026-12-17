// Correctly-rounded exp10m1 function for binary64 value.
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
// ExNative translated these tables into Rust from src/binary64/exp10m1/exp10m1.c of CORE-MATH at the revision pinned in flake.nix.

//! The tables of the port of exp10m1/exp10m1.c.

use crate::b;

/// The table `Q_1` of exp10m1/exp10m1.c.
// BEGIN GENERATED Q_1 from exp10m1/exp10m1.c Q_1 (tools/tables)
pub(super) const Q_1: [f64; 5] = [
    b(0x3ff0000000000000), // degree 0
    b(0x3ff0000000000000), // degree 1
    b(0x3fe0000000000000), // degree 2
    b(0x3fc5555555995d37), // degree 3
    b(0x3fa55555558489dc), // degree 4
];
// END GENERATED Q_1

/// The table `T1` of exp10m1/exp10m1.c.
// BEGIN GENERATED T1 from exp10m1/exp10m1.c T1 (tools/tables)
pub(super) const T1: [[f64; 2]; 64] = [
    [b(0x3ff0000000000000), b(0x0000000000000000)],
    [b(0x3ff02c9a3e778061), b(0xbc719083535b085d)],
    [b(0x3ff059b0d3158574), b(0x3c8d73e2a475b465)],
    [b(0x3ff0874518759bc8), b(0x3c6186be4bb284ff)],
    [b(0x3ff0b5586cf9890f), b(0x3c98a62e4adc610b)],
    [b(0x3ff0e3ec32d3d1a2), b(0x3c403a1727c57b53)],
    [b(0x3ff11301d0125b51), b(0xbc96c51039449b3a)],
    [b(0x3ff1429aaea92de0), b(0xbc932fbf9af1369e)],
    [b(0x3ff172b83c7d517b), b(0xbc819041b9d78a76)],
    [b(0x3ff1a35beb6fcb75), b(0x3c8e5b4c7b4968e4)],
    [b(0x3ff1d4873168b9aa), b(0x3c9e016e00a2643c)],
    [b(0x3ff2063b88628cd6), b(0x3c8dc775814a8495)],
    [b(0x3ff2387a6e756238), b(0x3c99b07eb6c70573)],
    [b(0x3ff26b4565e27cdd), b(0x3c82bd339940e9d9)],
    [b(0x3ff29e9df51fdee1), b(0x3c8612e8afad1255)],
    [b(0x3ff2d285a6e4030b), b(0x3c90024754db41d5)],
    [b(0x3ff306fe0a31b715), b(0x3c86f46ad23182e4)],
    [b(0x3ff33c08b26416ff), b(0x3c932721843659a6)],
    [b(0x3ff371a7373aa9cb), b(0xbc963aeabf42eae2)],
    [b(0x3ff3a7db34e59ff7), b(0xbc75e436d661f5e3)],
    [b(0x3ff3dea64c123422), b(0x3c8ada0911f09ebc)],
    [b(0x3ff4160a21f72e2a), b(0xbc5ef3691c309278)],
    [b(0x3ff44e086061892d), b(0x3c489b7a04ef80d0)],
    [b(0x3ff486a2b5c13cd0), b(0x3c73c1a3b69062f0)],
    [b(0x3ff4bfdad5362a27), b(0x3c7d4397afec42e2)],
    [b(0x3ff4f9b2769d2ca7), b(0xbc94b309d25957e3)],
    [b(0x3ff5342b569d4f82), b(0xbc807abe1db13cad)],
    [b(0x3ff56f4736b527da), b(0x3c99bb2c011d93ad)],
    [b(0x3ff5ab07dd485429), b(0x3c96324c054647ad)],
    [b(0x3ff5e76f15ad2148), b(0x3c9ba6f93080e65e)],
    [b(0x3ff6247eb03a5585), b(0xbc9383c17e40b497)],
    [b(0x3ff6623882552225), b(0xbc9bb60987591c34)],
    [b(0x3ff6a09e667f3bcd), b(0xbc9bdd3413b26456)],
    [b(0x3ff6dfb23c651a2f), b(0xbc6bbe3a683c88ab)],
    [b(0x3ff71f75e8ec5f74), b(0xbc816e4786887a99)],
    [b(0x3ff75feb564267c9), b(0xbc90245957316dd3)],
    [b(0x3ff7a11473eb0187), b(0xbc841577ee04992f)],
    [b(0x3ff7e2f336cf4e62), b(0x3c705d02ba15797e)],
    [b(0x3ff82589994cce13), b(0xbc9d4c1dd41532d8)],
    [b(0x3ff868d99b4492ed), b(0xbc9fc6f89bd4f6ba)],
    [b(0x3ff8ace5422aa0db), b(0x3c96e9f156864b27)],
    [b(0x3ff8f1ae99157736), b(0x3c85cc13a2e3976c)],
    [b(0x3ff93737b0cdc5e5), b(0xbc675fc781b57ebc)],
    [b(0x3ff97d829fde4e50), b(0xbc9d185b7c1b85d1)],
    [b(0x3ff9c49182a3f090), b(0x3c7c7c46b071f2be)],
    [b(0x3ffa0c667b5de565), b(0xbc9359495d1cd533)],
    [b(0x3ffa5503b23e255d), b(0xbc9d2f6edb8d41e1)],
    [b(0x3ffa9e6b5579fdbf), b(0x3c90fac90ef7fd31)],
    [b(0x3ffae89f995ad3ad), b(0x3c97a1cd345dcc81)],
    [b(0x3ffb33a2b84f15fb), b(0xbc62805e3084d708)],
    [b(0x3ffb7f76f2fb5e47), b(0xbc75584f7e54ac3b)],
    [b(0x3ffbcc1e904bc1d2), b(0x3c823dd07a2d9e84)],
    [b(0x3ffc199bdd85529c), b(0x3c811065895048dd)],
    [b(0x3ffc67f12e57d14b), b(0x3c92884dff483cad)],
    [b(0x3ffcb720dcef9069), b(0x3c7503cbd1e949db)],
    [b(0x3ffd072d4a07897c), b(0xbc9cbc3743797a9c)],
    [b(0x3ffd5818dcfba487), b(0x3c82ed02d75b3707)],
    [b(0x3ffda9e603db3285), b(0x3c9c2300696db532)],
    [b(0x3ffdfc97337b9b5f), b(0xbc91a5cd4f184b5c)],
    [b(0x3ffe502ee78b3ff6), b(0x3c839e8980a9cc8f)],
    [b(0x3ffea4afa2a490da), b(0xbc9e9c23179c2893)],
    [b(0x3ffefa1bee615a27), b(0x3c9dc7f486a4b6b0)],
    [b(0x3fff50765b6e4540), b(0x3c99d3e12dd8a18b)],
    [b(0x3fffa7c1819e90d8), b(0x3c874853f3a5931e)],
];
// END GENERATED T1

/// The table `T2` of exp10m1/exp10m1.c.
// BEGIN GENERATED T2 from exp10m1/exp10m1.c T2 (tools/tables)
pub(super) const T2: [[f64; 2]; 64] = [
    [b(0x3ff0000000000000), b(0x0000000000000000)],
    [b(0x3ff000b175effdc7), b(0x3c9ae8e38c59c72a)],
    [b(0x3ff00162f3904052), b(0xbc57b5d0d58ea8f4)],
    [b(0x3ff0021478e11ce6), b(0x3c94115cb6b16a8e)],
    [b(0x3ff002c605e2e8cf), b(0xbc8d7c96f201bb2f)],
    [b(0x3ff003779a95f959), b(0x3c984711d4c35e9f)],
    [b(0x3ff0042936faa3d8), b(0xbc80484245243777)],
    [b(0x3ff004dadb113da0), b(0xbc94b237da2025f9)],
    [b(0x3ff0058c86da1c0a), b(0xbc75e00e62d6b30d)],
    [b(0x3ff0063e3a559473), b(0x3c9a1d6cedbb9481)],
    [b(0x3ff006eff583fc3d), b(0xbc94acf197a00142)],
    [b(0x3ff007a1b865a8ca), b(0xbc6eaf2ea42391a5)],
    [b(0x3ff0085382faef83), b(0x3c7da93f90835f75)],
    [b(0x3ff00905554425d4), b(0xbc86a79084ab093c)],
    [b(0x3ff009b72f41a12b), b(0x3c986364f8fbe8f8)],
    [b(0x3ff00a6910f3b6fd), b(0xbc882e8e14e3110e)],
    [b(0x3ff00b1afa5abcbf), b(0xbc84f6b2a7609f71)],
    [b(0x3ff00bcceb7707ec), b(0xbc7e1a258ea8f71b)],
    [b(0x3ff00c7ee448ee02), b(0x3c74362ca5bc26f1)],
    [b(0x3ff00d30e4d0c483), b(0x3c9095a56c919d02)],
    [b(0x3ff00de2ed0ee0f5), b(0xbc6406ac4e81a645)],
    [b(0x3ff00e94fd0398e0), b(0x3c9b5a6902767e09)],
    [b(0x3ff00f4714af41d3), b(0xbc991b2060859321)],
    [b(0x3ff00ff93412315c), b(0x3c8427068ab22306)],
    [b(0x3ff010ab5b2cbd11), b(0x3c9c1d0660524e08)],
    [b(0x3ff0115d89ff3a8b), b(0xbc9e7bdfb3204be8)],
    [b(0x3ff0120fc089ff63), b(0x3c8843aa8b9cbbc6)],
    [b(0x3ff012c1fecd613b), b(0xbc734104ee7edae9)],
    [b(0x3ff0137444c9b5b5), b(0xbc72b6aeb6176892)],
    [b(0x3ff01426927f5278), b(0x3c7a8cd33b8a1bb3)],
    [b(0x3ff014d8e7ee8d2f), b(0x3c72edc08e5da99a)],
    [b(0x3ff0158b4517bb88), b(0x3c857ba2dc7e0c73)],
    [b(0x3ff0163da9fb3335), b(0x3c9b61299ab8cdb7)],
    [b(0x3ff016f0169949ed), b(0xbc990565902c5f44)],
    [b(0x3ff017a28af25567), b(0x3c870fc41c5c2d53)],
    [b(0x3ff018550706ab62), b(0x3c94b9a6e145d76c)],
    [b(0x3ff019078ad6a19f), b(0xbc7008eff5142bf9)],
    [b(0x3ff019ba16628de2), b(0xbc977669f033c7de)],
    [b(0x3ff01a6ca9aac5f3), b(0xbc909bb78eeead0a)],
    [b(0x3ff01b1f44af9f9e), b(0x3c9371231477ece5)],
    [b(0x3ff01bd1e77170b4), b(0x3c75e7626621eb5b)],
    [b(0x3ff01c8491f08f08), b(0xbc9bc72b100828a5)],
    [b(0x3ff01d37442d5070), b(0xbc6ce39cbbab8bbe)],
    [b(0x3ff01de9fe280ac8), b(0x3c816996709da2e2)],
    [b(0x3ff01e9cbfe113ef), b(0xbc8c11f5239bf535)],
    [b(0x3ff01f4f8958c1c6), b(0x3c8e1d4eb5edc6b3)],
    [b(0x3ff020025a8f6a35), b(0xbc9afb99946ee3f0)],
    [b(0x3ff020b533856324), b(0xbc98f06d8a148a32)],
    [b(0x3ff02168143b0281), b(0xbc82bf310fc54eb6)],
    [b(0x3ff0221afcb09e3e), b(0xbc9c95a035eb4175)],
    [b(0x3ff022cdece68c4f), b(0xbc9491793e46834d)],
    [b(0x3ff02380e4dd22ad), b(0xbc73e8d0d9c49091)],
    [b(0x3ff02433e494b755), b(0xbc9314aa16278aa3)],
    [b(0x3ff024e6ec0da046), b(0x3c848daf888e9651)],
    [b(0x3ff02599fb483385), b(0x3c856dc8046821f4)],
    [b(0x3ff0264d1244c719), b(0x3c945b42356b9d47)],
    [b(0x3ff027003103b10e), b(0xbc7082ef51b61d7e)],
    [b(0x3ff027b357854772), b(0x3c72106ed0920a34)],
    [b(0x3ff0286685c9e059), b(0xbc9fd4cf26ea5d0f)],
    [b(0x3ff02919bbd1d1d8), b(0xbc909f8775e78084)],
    [b(0x3ff029ccf99d720a), b(0x3c564cbba902ca27)],
    [b(0x3ff02a803f2d170d), b(0x3c94383ef231d207)],
    [b(0x3ff02b338c811703), b(0x3c94a47a505b3a47)],
    [b(0x3ff02be6e199c811), b(0x3c9e47120223467f)],
];
// END GENERATED T2

/// The table `Q_2` of exp10m1/exp10m1.c.
// BEGIN GENERATED Q_2 from exp10m1/exp10m1.c Q_2 (tools/tables)
pub(super) const Q_2: [f64; 9] = [
    b(0x3ff0000000000000), // degree 0, Q_2[0]
    b(0x3ff0000000000000), // degree 1, Q_2[1]
    b(0x3fe0000000000000), // degree 2, Q_2[2]
    b(0x3fc5555555555555),
    b(0x3c655555555c4d26), // degree 3, Q_2[3], Q_2[4]
    b(0x3fa5555555555555), // degree 4, Q_2[5]
    b(0x3f81111111111111), // degree 5, Q_2[6]
    b(0x3f56c16c3fbb4213), // degree 6, Q_2[7]
    b(0x3f2a01a023ede0d7), // degree 7, Q_2[8]
];
// END GENERATED Q_2

/// The table `P` of exp10m1/exp10m1.c.
// BEGIN GENERATED P from exp10m1/exp10m1.c P (tools/tables)
pub(super) const P: [f64; 14] = [
    b(0x40026bb1bbb55516),
    b(0xbcaf48abcf79e094), // degree 1, P[0], P[1]
    b(0x40053524c73cea69),
    b(0xbcae1badf796d704), // degree 2, P[2], P[3]
    b(0x4000470591de2ca4),
    b(0x3ca7db8caacb2cea), // degree 3, P[4], P[5]
    b(0x3ff2bd7609fd98ba), // degree 4, P[6]
    b(0x3fe1429ffd1d4d98), // degree 5, P[7]
    b(0x3fca7ed7084998e1), // degree 6, P[8]
    b(0x3fb16e4dfc30944b), // degree 7, P[9]
    b(0x3f94116ae4b57526), // degree 8, P[10]
    b(0x3f74897c6a90f61c), // degree 9, P[11]
    b(0x3f52ec689c32b3a0), // degree 10, P[12]
    b(0x3f2faced20d698fe), // degree 11. P[13]
];
// END GENERATED P

/// The table `Q` of exp10m1/exp10m1.c.
// BEGIN GENERATED Q from exp10m1/exp10m1.c Q (tools/tables)
pub(super) const Q: [f64; 25] = [
    b(0x40026bb1bbb55516),
    b(0xbcaf48ad494ea3e9), // degree 1: Q[0], Q[1]
    b(0x40053524c73cea69),
    b(0xbcae2bfab318d696), // degree 2: Q[2], Q[3]
    b(0x4000470591de2ca4),
    b(0x3ca823527cebf918), // degree 3: Q[4], Q[5]
    b(0x3ff2bd7609fd98c4),
    b(0x3c931ea51f6641df), // degree 4: Q[6], Q[7]
    b(0x3fe1429ffd1d4d76),
    b(0x3c7117195be7f232), // degree 5: Q[8], Q[9]
    b(0x3fca7ed70847c8b6),
    b(0xbc54260c5e23d0c8), // degree 6: Q[10], Q[11]
    b(0x3fb16e4dfc333a87),
    b(0xbc533fd284110905), // degree 7: Q[12], Q[13]
    b(0x3f94116b05fdaa5d),
    b(0xbc20721de44d79a8), // degree 8: Q[14], Q[15]
    b(0x3f74897c45d93d43), // degree 9: Q[16]
    b(0x3f52ea52b2d182ac), // degree 10: Q[17]
    b(0x3f2facfd5d905b22), // degree 11: Q[18]
    b(0x3f084fe12df8bde3), // degree 12: Q[19]
    b(0x3ee1398ad75d01bf), // degree 13: Q[20]
    b(0x3eb6a9e96fbf6be7), // degree 14: Q[21]
    b(0x3e8bd456a29007c2), // degree 15: Q[22]
    b(0x3e6006cf8378cf9b), // degree 16: Q[23]
    b(0x3e368862b132b6e2), // degree 17: Q[24]
];
// END GENERATED Q
