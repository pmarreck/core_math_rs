// Correctly rounded exponential function for binary64 values.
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
// ExNative translated these tables into Rust from src/binary64/exp/exp.c of CORE-MATH at the pinned revision 4531625f19bbc37c122cb3a6d3084c00db98a70a.

//! The tables of `cr_exp`.

use crate::b;

/// For 0 <= i < 2^6, `T0[i]` is a double-double approximation of 2^(i/2^6)
/// (low part first, as in the C).
/// Some values are slightly modified with respect to the double-double
/// rounding to nearest of 2^(i/2^6) to minimize the number of exceptional
/// cases, cf optimize() in exp.sage.
// BEGIN GENERATED T0 from exp/exp.c t0 (tools/tables)
pub(super) const T0: [[f64; 2]; 64] = [
    [b(0x0000000000000000), b(0x3ff0000000000000)],
    [b(0xbc719083535b085c), b(0x3ff02c9a3e778061)],
    [b(0x3c8d73e2a475b466), b(0x3ff059b0d3158574)],
    [b(0x3c6186be4bb284fd), b(0x3ff0874518759bc8)],
    [b(0x3c98a62e4adc610b), b(0x3ff0b5586cf9890f)],
    [b(0x3c403a1727c57b55), b(0x3ff0e3ec32d3d1a2)],
    [b(0xbc96c51039449b3a), b(0x3ff11301d0125b51)],
    [b(0xbc932fbf9af1369e), b(0x3ff1429aaea92de0)],
    [b(0xbc819041b9d78a76), b(0x3ff172b83c7d517b)],
    [b(0x3c8e5b4c7b4968e4), b(0x3ff1a35beb6fcb75)],
    [b(0x3c9e016e00a2643c), b(0x3ff1d4873168b9aa)],
    [b(0x3c8dc775814a8496), b(0x3ff2063b88628cd6)],
    [b(0x3c99b07eb6c70572), b(0x3ff2387a6e756238)],
    [b(0x3c82bd339940e9da), b(0x3ff26b4565e27cdd)],
    [b(0x3c8612e8afad1255), b(0x3ff29e9df51fdee1)],
    [b(0x3c90024754db41d4), b(0x3ff2d285a6e4030b)],
    [b(0x3c86f46ad23182e4), b(0x3ff306fe0a31b715)],
    [b(0x3c932721843659a6), b(0x3ff33c08b26416ff)],
    [b(0xbc963aeabf42eae0), b(0x3ff371a7373aa9cb)],
    [b(0xbc75e436d661f5db), b(0x3ff3a7db34e59ff7)],
    [b(0x3c8ada0911f09eba), b(0x3ff3dea64c123422)],
    [b(0xbc5ef3691c309278), b(0x3ff4160a21f72e2a)],
    [b(0x3c489b7a04ef80d0), b(0x3ff44e086061892d)],
    [b(0x3c73c1a3b69062f0), b(0x3ff486a2b5c13cd0)],
    [b(0x3c7d4397afec42e2), b(0x3ff4bfdad5362a27)],
    [b(0xbc94b309d25957e3), b(0x3ff4f9b2769d2ca7)],
    [b(0xbc807abe1db13cab), b(0x3ff5342b569d4f82)],
    [b(0x3c99bb2c011d93ac), b(0x3ff56f4736b527da)],
    [b(0x3c96324c054647ac), b(0x3ff5ab07dd485429)],
    [b(0x3c9ba6f93080e65e), b(0x3ff5e76f15ad2148)],
    [b(0xbc9383c17e40b497), b(0x3ff6247eb03a5585)],
    [b(0xbc9bb60987591c34), b(0x3ff6623882552225)],
    [b(0xbc9bdd3413b26456), b(0x3ff6a09e667f3bcd)],
    [b(0xbc6bbe3a683c88aa), b(0x3ff6dfb23c651a2f)],
    [b(0xbc816e4786887a9a), b(0x3ff71f75e8ec5f74)],
    [b(0xbc90245957316dd4), b(0x3ff75feb564267c9)],
    [b(0xbc841577ee049930), b(0x3ff7a11473eb0187)],
    [b(0x3c705d02ba15797e), b(0x3ff7e2f336cf4e62)],
    [b(0xbc9d4c1dd41532d8), b(0x3ff82589994cce13)],
    [b(0xbc9fc6f89bd4f6ba), b(0x3ff868d99b4492ed)],
    [b(0x3c96e9f156864b29), b(0x3ff8ace5422aa0db)],
    [b(0x3c85cc13a2e3976f), b(0x3ff8f1ae99157736)],
    [b(0xbc675fc781b57ebc), b(0x3ff93737b0cdc5e5)],
    [b(0xbc9d185b7c1b85d0), b(0x3ff97d829fde4e50)],
    [b(0x3c7c7c46b071f2be), b(0x3ff9c49182a3f090)],
    [b(0xbc9359495d1cd532), b(0x3ffa0c667b5de565)],
    [b(0xbc9d2f6edb8d41e3), b(0x3ffa5503b23e255d)],
    [b(0x3c90fac90ef7fd32), b(0x3ffa9e6b5579fdbf)],
    [b(0x3c97a1cd345dcc82), b(0x3ffae89f995ad3ad)],
    [b(0xbc62805e3084d708), b(0x3ffb33a2b84f15fb)],
    [b(0xbc75584f7e54ac3b), b(0x3ffb7f76f2fb5e47)],
    [b(0x3c823dd07a2d9e84), b(0x3ffbcc1e904bc1d2)],
    [b(0x3c811065895048de), b(0x3ffc199bdd85529c)],
    [b(0x3c92884dff483cad), b(0x3ffc67f12e57d14b)],
    [b(0x3c7503cbd1e949d9), b(0x3ffcb720dcef9069)],
    [b(0xbc9cbc3743797a9c), b(0x3ffd072d4a07897c)],
    [b(0x3c82ed02d75b3706), b(0x3ffd5818dcfba487)],
    [b(0x3c9c2300696db533), b(0x3ffda9e603db3285)],
    [b(0xbc91a5cd4f184b5c), b(0x3ffdfc97337b9b5f)],
    [b(0x3c839e8980a9cc90), b(0x3ffe502ee78b3ff6)],
    [b(0xbc9e9c23179c2894), b(0x3ffea4afa2a490da)],
    [b(0x3c9dc7f486a4b6b1), b(0x3ffefa1bee615a27)],
    [b(0x3c99d3e12dd8a18d), b(0x3fff50765b6e4540)],
    [b(0x3c874853f3a5931f), b(0x3fffa7c1819e90d8)],
];
// END GENERATED T0

/// For 0 <= i < 2^6, `T1[i]` is a double-double approximation of 2^(i/2^12)
/// (low part first, as in the C).
/// Some values are slightly modified with respect to the double-double
/// rounding to nearest of 2^(i/2^6) to minimize the number of exceptional
/// cases, cf optimize() in exp.sage.
// BEGIN GENERATED T1 from exp/exp.c t1 (tools/tables)
pub(super) const T1: [[f64; 2]; 64] = [
    [b(0x0000000000000000), b(0x3ff0000000000000)],
    [b(0x3c9ae8e38c59c72c), b(0x3ff000b175effdc7)],
    [b(0xbc57b5d0d58ea8f4), b(0x3ff00162f3904052)],
    [b(0x3c94115cb6b16a8d), b(0x3ff0021478e11ce6)],
    [b(0xbc8d7c96f201bb2e), b(0x3ff002c605e2e8cf)],
    [b(0x3c984711d4c35ea0), b(0x3ff003779a95f959)],
    [b(0xbc80484245243778), b(0x3ff0042936faa3d8)],
    [b(0xbc94b237da2025fa), b(0x3ff004dadb113da0)],
    [b(0xbc75e00e62d6b30e), b(0x3ff0058c86da1c0a)],
    [b(0x3c9a1d6cedbb9480), b(0x3ff0063e3a559473)],
    [b(0xbc94acf197a00141), b(0x3ff006eff583fc3d)],
    [b(0xbc6eaf2ea42391a6), b(0x3ff007a1b865a8ca)],
    [b(0x3c7da93f90835f7a), b(0x3ff0085382faef83)],
    [b(0xbc86a79084ab0937), b(0x3ff00905554425d4)],
    [b(0x3c986364f8fbe8f8), b(0x3ff009b72f41a12b)],
    [b(0xbc882e8e14e3110b), b(0x3ff00a6910f3b6fd)],
    [b(0xbc84f6b2a7609f72), b(0x3ff00b1afa5abcbf)],
    [b(0xbc7e1a258ea8f71a), b(0x3ff00bcceb7707ec)],
    [b(0x3c74362ca5bc26f2), b(0x3ff00c7ee448ee02)],
    [b(0x3c9095a56c919d02), b(0x3ff00d30e4d0c483)],
    [b(0xbc6406ac4e81a646), b(0x3ff00de2ed0ee0f5)],
    [b(0x3c9b5a6902767e08), b(0x3ff00e94fd0398e0)],
    [b(0xbc991b2060859320), b(0x3ff00f4714af41d3)],
    [b(0x3c8427068ab22306), b(0x3ff00ff93412315c)],
    [b(0x3c9c1d0660524e08), b(0x3ff010ab5b2cbd11)],
    [b(0xbc9e7bdfb3204be8), b(0x3ff0115d89ff3a8b)],
    [b(0x3c8843aa8b9cbbc6), b(0x3ff0120fc089ff63)],
    [b(0xbc734104ee7edae8), b(0x3ff012c1fecd613b)],
    [b(0xbc72b6aeb6176892), b(0x3ff0137444c9b5b5)],
    [b(0x3c7a8cd33b8a1bb3), b(0x3ff01426927f5278)],
    [b(0x3c72edc08e5da99a), b(0x3ff014d8e7ee8d2f)],
    [b(0x3c857ba2dc7e0c72), b(0x3ff0158b4517bb88)],
    [b(0x3c9b61299ab8cdb8), b(0x3ff0163da9fb3335)],
    [b(0xbc990565902c5f43), b(0x3ff016f0169949ed)],
    [b(0x3c870fc41c5c2d54), b(0x3ff017a28af25567)],
    [b(0x3c94b9a6e145d76c), b(0x3ff018550706ab62)],
    [b(0xbc7008eff5142bfa), b(0x3ff019078ad6a19f)],
    [b(0xbc977669f033c7de), b(0x3ff019ba16628de2)],
    [b(0xbc909bb78eeead0a), b(0x3ff01a6ca9aac5f3)],
    [b(0x3c9371231477ece4), b(0x3ff01b1f44af9f9e)],
    [b(0x3c75e7626621eb5a), b(0x3ff01bd1e77170b4)],
    [b(0xbc9bc72b100828a4), b(0x3ff01c8491f08f08)],
    [b(0xbc6ce39cbbab8bbe), b(0x3ff01d37442d5070)],
    [b(0x3c816996709da2e5), b(0x3ff01de9fe280ac8)],
    [b(0xbc8c11f5239bf536), b(0x3ff01e9cbfe113ef)],
    [b(0x3c8e1d4eb5edc6b4), b(0x3ff01f4f8958c1c6)],
    [b(0xbc9afb99946ee3f0), b(0x3ff020025a8f6a35)],
    [b(0xbc98f06d8a148a32), b(0x3ff020b533856324)],
    [b(0xbc82bf310fc54eb8), b(0x3ff02168143b0281)],
    [b(0xbc9c95a035eb4177), b(0x3ff0221afcb09e3e)],
    [b(0xbc9491793e46834c), b(0x3ff022cdece68c4f)],
    [b(0xbc73e8d0d9c4908f), b(0x3ff02380e4dd22ad)],
    [b(0xbc9314aa16278aa4), b(0x3ff02433e494b755)],
    [b(0x3c848daf888e9650), b(0x3ff024e6ec0da046)],
    [b(0x3c856dc8046821f4), b(0x3ff02599fb483385)],
    [b(0x3c945b42356b9d46), b(0x3ff0264d1244c719)],
    [b(0xbc7082ef51b61d7e), b(0x3ff027003103b10e)],
    [b(0x3c72106ed0920a32), b(0x3ff027b357854772)],
    [b(0xbc9fd4cf26ea5d11), b(0x3ff0286685c9e059)],
    [b(0xbc909f8775e78085), b(0x3ff02919bbd1d1d8)],
    [b(0x3c564cbba902ca25), b(0x3ff029ccf99d720a)],
    [b(0x3c94383ef231d208), b(0x3ff02a803f2d170d)],
    [b(0x3c94a47a505b3a46), b(0x3ff02b338c811703)],
    [b(0x3c9e47120223467f), b(0x3ff02be6e199c811)],
];
// END GENERATED T1
