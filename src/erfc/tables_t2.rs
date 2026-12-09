//  Correctly-rounded complementary error function for the binary64 format
//
// Copyright (c) 2022-2026 Alexei Sibidanov, Paul Zimmermann, Tom Hubrecht and
// Claude-Pierre Jeannerod.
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
// ExNative translated these tables into Rust from src/binary64/erfc/erfc.c of CORE-MATH at the pinned revision 4531625f19bbc37c122cb3a6d3084c00db98a70a.
// Source map: `T2` is the table `T2` of erfc.c (lines 537-600).

//! The table `T2` of `exp_1`.

use crate::b;

// BEGIN GENERATED T2 from erfc/erfc.c T2 (tools/tables)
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
