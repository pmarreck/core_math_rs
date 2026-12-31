// Correctly-rounded compound function for binary32 values.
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
// ExNative translated these tables into Rust from src/binary32/compound/compoundf.c of CORE-MATH at the revision pinned in flake.nix.

//! The approximate reciprocals of the significand's intervals (`inv` of `cr_compoundf`).

use crate::b;

/// The approximate reciprocals of the significand's intervals (`inv` of `cr_compoundf`).
// BEGIN GENERATED INV from binary32/compound/compoundf.c inv (tools/tables)
pub(super) const INV: [f64; 46] = [
    b(0x3ff6800000000000),
    b(0x3ff6000000000000),
    b(0x3ff5800000000000),
    b(0x3ff5000000000000),
    b(0x3ff4c00000000000),
    b(0x3ff4400000000000),
    b(0x3ff4000000000000),
    b(0x3ff3800000000000),
    b(0x3ff3400000000000),
    b(0x3ff2c00000000000),
    b(0x3ff2800000000000),
    b(0x3ff2000000000000),
    b(0x3ff1c00000000000),
    b(0x3ff1800000000000),
    b(0x3ff1400000000000),
    b(0x3ff1000000000000),
    b(0x3ff0c00000000000),
    b(0x3ff0800000000000),
    b(0x3ff0000000000000),
    b(0x3ff0000000000000),
    b(0x3fef400000000000),
    b(0x3feec00000000000),
    b(0x3fee400000000000),
    b(0x3fee000000000000),
    b(0x3fed800000000000),
    b(0x3fed000000000000),
    b(0x3feca00000000000),
    b(0x3fec400000000000),
    b(0x3febe00000000000),
    b(0x3feb800000000000),
    b(0x3feb200000000000),
    b(0x3feac00000000000),
    b(0x3fea800000000000),
    b(0x3fea200000000000),
    b(0x3fe9c00000000000),
    b(0x3fe9800000000000),
    b(0x3fe9200000000000),
    b(0x3fe8c00000000000),
    b(0x3fe8800000000000),
    b(0x3fe8400000000000),
    b(0x3fe8000000000000),
    b(0x3fe7c00000000000),
    b(0x3fe7600000000000),
    b(0x3fe7200000000000),
    b(0x3fe6e00000000000),
    b(0x3fe6a00000000000),
];
// END GENERATED INV

/// The double-double approximations of -log2 of those reciprocals (`log2inv` of `cr_compoundf`).
// BEGIN GENERATED LOG2INV from binary32/compound/compoundf.c log2inv (tools/tables)
pub(super) const LOG2INV: [[f64; 2]; 46] = [
    [b(0xbfdf7a8568cb06cf), b(0x3c68f3673ffdd785)],
    [b(0xbfdd6753e032ea0f), b(0x3c1c141e66faaaad)],
    [b(0xbfdb47ebf73882a1), b(0x3c76fae441c09d76)],
    [b(0xbfd91bba891f1709), b(0x3c72d352bea51e59)],
    [b(0xbfd800a563161c54), b(0xbc69575b04fa6fbd)],
    [b(0xbfd5c01a39fbd688), b(0x3c7817fd3b7d7e5d)],
    [b(0xbfd49a784bcd1b8b), b(0x3c1b6d40900b2502)],
    [b(0xbfd24407ab0e073a), b(0x3c7f6e91ad16ecff)],
    [b(0xbfd11307dad30b76), b(0x3c6a7b47d2c352d9)],
    [b(0xbfcd49ee4c325970), b(0x3c5b85a54d7ee2fd)],
    [b(0xbfcacf5e2db4ec94), b(0x3c401ee1343fe7ca)],
    [b(0xbfc5c01a39fbd688), b(0x3c6817fd3b7d7e5d)],
    [b(0xbfc32ae9e278ae1a), b(0xbc4f51f2c075a74c)],
    [b(0xbfc08c588cda79e4), b(0x3c6a7610e40bd6ab)],
    [b(0xbfbbc84240adabba), b(0xbc58ecb169b9465f)],
    [b(0xbfb663f6fac91316), b(0xbc5f3314e0985116)],
    [b(0xbfb0eb389fa29f9b), b(0x3c530c22d15199b8)],
    [b(0xbfa6bad3758efd87), b(0xbc389b03784b5be1)],
    [b(0x0000000000000000), b(0x0000000000000000)],
    [b(0x0000000000000000), b(0x0000000000000000)],
    [b(0x3fa184b8e4c56af8), b(0x3c3491f06c085bc2)],
    [b(0x3fad6ebd1f1febfe), b(0x3c0155660710eb2a)],
    [b(0x3fb4c560fe68af88), b(0x3c2c141e66faaaad)],
    [b(0x3fb7d60496cfbb4c), b(0x3c59ced1447e30ad)],
    [b(0x3fbe0b1ae8f2fd56), b(0x3c592ce9636c90a0)],
    [b(0x3fc22dadc2ab3497), b(0xbc5696e2866c718e)],
    [b(0x3fc494f863b8df35), b(0xbc61562d61af73f8)],
    [b(0x3fc7046031c79f85), b(0xbc60798d1aa21694)],
    [b(0x3fc97c1cb13c7ec1), b(0xbc6e95734abd2fcc)],
    [b(0x3fcbfc67a7fff4cc), b(0x3c2bc0af7b82e7d7)],
    [b(0x3fce857d3d361368), b(0xbc6086fce864a1f6)],
    [b(0x3fd08bce0d95fa38), b(0xbc53d56efe4338fe)],
    [b(0x3fd169c05363f158), b(0x3c7c8d43e017579b)],
    [b(0x3fd2baa0c34be1ec), b(0xbc50132ae5e417cd)],
    [b(0x3fd4106017c3eca3), b(0xbc7c658d602e66b0)],
    [b(0x3fd4f6fbb2cec598), b(0x3c7e393a16b94b52)],
    [b(0x3fd6552b49986277), b(0x3c7ac9080333c605)],
    [b(0x3fd7b89f02cf2aad), b(0x3c68f89e2eb553b2)],
    [b(0x3fd8a8980abfbd32), b(0x3c799aa6df8b7d83)],
    [b(0x3fd99b072a96c6b2), b(0x3c7bca36fd02def0)],
    [b(0x3fda8ff971810a5e), b(0x3c5817fd3b7d7e5d)],
    [b(0x3fdb877c57b1b070), b(0xbc501d98c3531027)],
    [b(0x3fdcffae611ad12b), b(0x3c78a38b4175d665)],
    [b(0x3fddfdd89d586e2b), b(0x3c438c8946414c6a)],
    [b(0x3fdefec61b011f85), b(0x3c76d261f1753e0b)],
    [b(0x3fe0014332be0033), b(0xbc87398fe685f171)],
];
// END GENERATED LOG2INV

/// The multiples (i-16)/2^5 of the reduction of the exponential (`exp2_T` of `cr_compoundf`).
// BEGIN GENERATED EXP2_T from binary32/compound/compoundf.c exp2_T (tools/tables)
pub(super) const EXP2_T: [f64; 33] = [
    b(0xbfe0000000000000),
    b(0xbfde000000000000),
    b(0xbfdc000000000000),
    b(0xbfda000000000000),
    b(0xbfd8000000000000),
    b(0xbfd6000000000000),
    b(0xbfd4000000000000),
    b(0xbfd2000000000000),
    b(0xbfd0000000000000),
    b(0xbfcc000000000000),
    b(0xbfc8000000000000),
    b(0xbfc4000000000000),
    b(0xbfc0000000000000),
    b(0xbfb8000000000000),
    b(0xbfb0000000000000),
    b(0xbfa0000000000000),
    b(0x0000000000000000),
    b(0x3fa0000000000000),
    b(0x3fb0000000000000),
    b(0x3fb8000000000000),
    b(0x3fc0000000000000),
    b(0x3fc4000000000000),
    b(0x3fc8000000000000),
    b(0x3fcc000000000000),
    b(0x3fd0000000000000),
    b(0x3fd2000000000000),
    b(0x3fd4000000000000),
    b(0x3fd6000000000000),
    b(0x3fd8000000000000),
    b(0x3fda000000000000),
    b(0x3fdc000000000000),
    b(0x3fde000000000000),
    b(0x3fe0000000000000),
];
// END GENERATED EXP2_T

/// The double-double approximations of 2^exp2_T[i] (`exp2_U` of `cr_compoundf`).
// BEGIN GENERATED EXP2_U from binary32/compound/compoundf.c exp2_U (tools/tables)
pub(super) const EXP2_U: [[f64; 2]; 33] = [
    [b(0x3fe6a09e667f3bcd), b(0xbc8bdd3413b26456)],
    [b(0x3fe71f75e8ec5f74), b(0xbc716e4786887a99)],
    [b(0x3fe7a11473eb0187), b(0xbc741577ee04992f)],
    [b(0x3fe82589994cce13), b(0xbc8d4c1dd41532d8)],
    [b(0x3fe8ace5422aa0db), b(0x3c86e9f156864b27)],
    [b(0x3fe93737b0cdc5e5), b(0xbc575fc781b57ebc)],
    [b(0x3fe9c49182a3f090), b(0x3c6c7c46b071f2be)],
    [b(0x3fea5503b23e255d), b(0xbc8d2f6edb8d41e1)],
    [b(0x3feae89f995ad3ad), b(0x3c87a1cd345dcc81)],
    [b(0x3feb7f76f2fb5e47), b(0xbc65584f7e54ac3b)],
    [b(0x3fec199bdd85529c), b(0x3c711065895048dd)],
    [b(0x3fecb720dcef9069), b(0x3c6503cbd1e949db)],
    [b(0x3fed5818dcfba487), b(0x3c72ed02d75b3707)],
    [b(0x3fedfc97337b9b5f), b(0xbc81a5cd4f184b5c)],
    [b(0x3feea4afa2a490da), b(0xbc8e9c23179c2893)],
    [b(0x3fef50765b6e4540), b(0x3c89d3e12dd8a18b)],
    [b(0x3ff0000000000000), b(0x0000000000000000)],
    [b(0x3ff059b0d3158574), b(0x3c8d73e2a475b465)],
    [b(0x3ff0b5586cf9890f), b(0x3c98a62e4adc610b)],
    [b(0x3ff11301d0125b51), b(0xbc96c51039449b3a)],
    [b(0x3ff172b83c7d517b), b(0xbc819041b9d78a76)],
    [b(0x3ff1d4873168b9aa), b(0x3c9e016e00a2643c)],
    [b(0x3ff2387a6e756238), b(0x3c99b07eb6c70573)],
    [b(0x3ff29e9df51fdee1), b(0x3c8612e8afad1255)],
    [b(0x3ff306fe0a31b715), b(0x3c86f46ad23182e4)],
    [b(0x3ff371a7373aa9cb), b(0xbc963aeabf42eae2)],
    [b(0x3ff3dea64c123422), b(0x3c8ada0911f09ebc)],
    [b(0x3ff44e086061892d), b(0x3c489b7a04ef80d0)],
    [b(0x3ff4bfdad5362a27), b(0x3c7d4397afec42e2)],
    [b(0x3ff5342b569d4f82), b(0xbc807abe1db13cad)],
    [b(0x3ff5ab07dd485429), b(0x3c96324c054647ad)],
    [b(0x3ff6247eb03a5585), b(0xbc9383c17e40b497)],
    [b(0x3ff6a09e667f3bcd), b(0xbc9bdd3413b26456)],
];
// END GENERATED EXP2_U

/// The polynomial of the fast logarithm, the coefficient of degree i at index i (`P` of `p1`).
// BEGIN GENERATED P1 from binary32/compound/compoundf.c P (tools/tables)
pub(super) const P1: [f64; 8] = [
    b(0x0000000000000000),
    b(0x3ff71547652b82fe),
    b(0xbfe71547652b8d11),
    b(0x3fdec709dc3a5014),
    b(0xbfd715475b144983),
    b(0x3fd2776c3fda300e),
    b(0xbfcec990162358ce),
    b(0x3fca645337c29e27),
];
// END GENERATED P1

/// The polynomial of the fast exponential (`Q` of `q1`).
// BEGIN GENERATED Q1 from binary32/compound/compoundf.c Q (tools/tables)
pub(super) const Q1: [f64; 5] = [
    b(0x3ff0000000000000),
    b(0x3fe62e42fef6d01a),
    b(0x3fcebfbdff7feeba),
    b(0x3fac6b167e579bee),
    b(0x3f83b2b3428d06de),
];
// END GENERATED Q1
