// Correctly-rounded natural logarithm of the gamma function for binary64 value.
//
// Copyright (c) 2025 Alexei Sibidanov <sibid@uvic.ca>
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
// ExNative translated these tables into Rust from src/binary64/lgamma/lgamma.c of CORE-MATH at the revision pinned in flake.nix.

//! The coefficients of as_lgamma_asym_accurate for x >= 48.

use crate::b;

/// The coefficients of as_lgamma_asym_accurate for x >= 48.
// BEGIN GENERATED AA_C_LARGE from lgamma/lgamma.c c (tools/tables)
pub(super) const AA_C_LARGE: [[f64; 2]; 8] = [
    [b(0x3fdacfe390c97d69), b(0x3c73494bc9001766)],
    [b(0x3fb5555555555555), b(0x3c555555554133c7)],
    [b(0xbf66c16c16c16c17), b(0x3bff4c03199d8517)],
    [b(0x3f4a01a01a01a016), b(0x3bdfb315e77b4883)],
    [b(0xbf4381381380c1b0), b(0xbbec4cc418316ed1)],
    [b(0x3f4b951e22dd8dfc), b(0x3bee8da392824ecf)],
    [b(0xbf5f6a875bb1ab7b), b(0x3bf27c5fcbab6b5d)],
    [b(0x3f7a0a6926f49920), b(0xbc01f355cbf82229)],
];
// END GENERATED AA_C_LARGE

/// The coefficients of as_lgamma_asym_accurate for 14.5 <= x < 48.
// BEGIN GENERATED AA_C_MEDIUM from lgamma/lgamma.c c (tools/tables)
pub(super) const AA_C_MEDIUM: [[f64; 2]; 12] = [
    [b(0x3fdacfe390c97d69), b(0x3c73494bc9007f28)],
    [b(0x3fb5555555555555), b(0x3c55555554ad7655)],
    [b(0xbf66c16c16c16c17), b(0x3bff4b73ea546bd4)],
    [b(0x3f4a01a01a01a01a), b(0xbbe464e31b1a609a)],
    [b(0xbf43813813813692), b(0x3bd63676fd3c851e)],
    [b(0x3f4b951e2b143b5e), b(0x3becfe48021143d1)],
    [b(0xbf5f6ab0d459cadb), b(0x3bf770df5ee0beea)],
    [b(0x3f7a41a211f4e098), b(0xbc0e00b3c1619519)],
    [b(0xbf9e41f97ad4634d), b(0x3c305ffdbc72560f)],
    [b(0x3fc6f15ef2b47719), b(0xbc65665cba69dbaa)],
    [b(0xbff5762c9f49fe25), b(0x3c9afeff5294ad13)],
    [b(0x4022ea102098f818), b(0x3cc609db97f1bc89)],
];
// END GENERATED AA_C_MEDIUM

/// The coefficients of as_lgamma_asym_accurate for x < 14.5.
// BEGIN GENERATED AA_C_SMALL from lgamma/lgamma.c c (tools/tables)
pub(super) const AA_C_SMALL: [[f64; 2]; 28] = [
    [b(0x3fdacfe390c97d69), b(0x3c73494bce9b5c50)],
    [b(0x3fb5555555555555), b(0x3c555551a0d18a1d)],
    [b(0xbf66c16c16c16c17), b(0x3c007171d4a61bb9)],
    [b(0x3f4a01a01a01a008), b(0xbbe49af39145d6e0)],
    [b(0xbf438138138124cc), b(0xbbdb8f71068f5292)],
    [b(0x3f4b951e2b09b070), b(0xbbd3c8a4c099ae72)],
    [b(0xbf5f6ab0d4de4a5c), b(0xbbefbb4ed542d17e)],
    [b(0x3f7a41a384fafd09), b(0x3bf1510cc5dec148)],
    [b(0xbf9e4277d1a2b2e4), b(0x3c233cdd66b223e7)],
    [b(0x3fc6fdf731005805), b(0xbc6a5a3066922140)],
    [b(0xbff641de6a9b2f1c), b(0x3c727cfac68728a3)],
    [b(0x402aa463d5553a9f), b(0x3cbaeba9a5b525f3)],
    [b(0xc06312d3aa56b6a2), b(0xbcf2b2c4e643e5b9)],
    [b(0x409f3e8a4cd3d268), b(0xbd2ec8b086b0215e)],
    [b(0xc0dba9362f228307), b(0x3d7b8ecae7dba56f)],
    [b(0x4118ed4df00421e4), b(0x3dbc620cd11f44a5)],
    [b(0xc155af889993596d), b(0xbdf23a78dbbfe515)],
    [b(0x4191789aff6ddc93), b(0x3e2fe7e161d8bdb1)],
    [b(0xc1c94353def0e5f8), b(0xbe664a798491c211)],
    [b(0x41fffb9253861b9c), b(0xbe8469d6acfea485)],
    [b(0xc23159c1244c9ee4), b(0xbecf7491d4abcc7b)],
    [b(0x425f991ba9776c6a), b(0x3eccf2c83cfe2e55)],
    [b(0xc28795f45ae3fa72), b(0xbf2a777148d59de4)],
    [b(0x42ac05845a910b48), b(0x3f4433e08525d4bd)],
    [b(0xc2c96c399c145d71), b(0x3f4d495c9370dc8a)],
    [b(0x42e083bb9c79529b), b(0xbf71640e2de8cf9c)],
    [b(0xc2eb53232e707f4b), b(0x3f76d239acd71b5c)],
    [b(0x42e59bad61bd81d5), b(0x3f80e3f2ea42a0e0)],
];
// END GENERATED AA_C_SMALL
