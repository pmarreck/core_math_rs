// Correctly-rounded power function for binary32 values.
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
// ExNative translated these tables into Rust from src/binary32/pow/powf.c of CORE-MATH at the revision pinned in flake.nix.

//! The coefficients of the double-double polynomial for the logarithm (`ch` of `as_powf_accurate2`).

use crate::b;

/// The coefficients of the double-double polynomial for the logarithm (`ch` of `as_powf_accurate2`).
// BEGIN GENERATED CH from binary32/pow/powf.c ch (tools/tables)
pub(super) const CH: [[f64; 2]; 13] = [
    [b(0x40071547652b82fe), b(0x3c8777d0ffda2b89)],
    [b(0x3feec709dc3a03fd), b(0x3c8d27f04ff73b3a)],
    [b(0x3fe2776c50ef9bfe), b(0x3c8e4b514251d0ec)],
    [b(0x3fda61762a7aded9), b(0x3c6de632dc7f6998)],
    [b(0x3fd484b13d7c02ae), b(0x3c7a320ec342ddb3)],
    [b(0x3fd0c9a84993fd48), b(0xbc6e6425ce9a74a4)],
    [b(0x3fcc68f568d8beaf), b(0xbc603a175487feab)],
    [b(0x3fc89f3b14657dfb), b(0x3c6f04a3acf0bcf7)],
    [b(0x3fc5b9ad2f2d12a0), b(0xbc568fdff6815a6f)],
    [b(0x3fc3702165b88acb), b(0x3c345b052ace6c8e)],
    [b(0x3fc1998f60f2f005), b(0xbc679a94f62fb524)],
    [b(0x3fbf9bc428e30809), b(0xbc451f063387e470)],
    [b(0x3fc1ac0ab871296a), b(0x3c62ba6a2e1a625b)],
];
// END GENERATED CH

/// The coefficients of the double-double polynomial for the exponential (`ce` of `as_powf_accurate2`).
// BEGIN GENERATED CE2 from binary32/pow/powf.c ce (tools/tables)
pub(super) const CE2: [[f64; 2]; 18] = [
    [b(0x3ff0000000000000), b(0x39df7d70599926c4)],
    [b(0x3fe62e42fefa39ef), b(0x3c7abc9e3b39856b)],
    [b(0x3fcebfbdff82c58f), b(0xbc65e43a540c283d)],
    [b(0x3fac6b08d704a0c0), b(0xbc4d3316277451e6)],
    [b(0x3f83b2ab6fba4e77), b(0x3c14e66003ba7f85)],
    [b(0x3f55d87fe78a6731), b(0x3bd07183d46a9697)],
    [b(0x3f2430912f86c787), b(0x3bcbc81afca4c930)],
    [b(0x3eeffcbfc588b0c7), b(0xbb8e63f6f0116f4c)],
    [b(0x3eb62c0223a5c826), b(0xbb530542d98ea4a5)],
    [b(0x3e7b5253d395e7c6), b(0xbaf9285a132ce05e)],
    [b(0x3e3e4cf5158b7b01), b(0xbac9ac1facae1b88)],
    [b(0x3dfe8cac7351a7a8), b(0xba44fb82adebd76b)],
    [b(0x3dbc3bd65182746d), b(0x3a484ad0689d30e0)],
    [b(0x3d78161931d765c3), b(0xba0254c6535279ce)],
    [b(0x3d3314943a26c9e2), b(0xb9df4f2fdc14fb82)],
    [b(0x3cec36e53b459602), b(0x398f0d06a5a63c41)],
    [b(0x3ca397637b3876a4), b(0xb945632c551ae458)],
    [b(0x3c598fbfefdddb51), b(0xb8cfd134923d52b4)],
];
// END GENERATED CE2

/// For 1 <= y <= 15, the largest odd m such that m^y fits in 24 bits (`xmax` of `is_exact`).
// BEGIN GENERATED XMAX from binary32/pow/powf.c xmax (tools/tables)
pub(super) const XMAX: [u32; 16] = [
    0, 0xffffff, 4095, 255, 63, 27, 15, 9, 7, 5, 5, 3, 3, 3, 3, 3,
];
// END GENERATED XMAX
