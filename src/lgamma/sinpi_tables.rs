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

//! The sines and cosines of the table of as_sinpipid.

use crate::b;

/// The sines and cosines of the table of as_sinpipid.
// BEGIN GENERATED STPI from lgamma/lgamma.c stpi (tools/tables)
pub(super) const STPI: [[f64; 2]; 65] = [
    [b(0x0000000000000000), b(0x0000000000000000)],
    [b(0x3bfc14eff99a3ff1), b(0x3f7fff2d746c8895)],
    [b(0xbc18c4d4c1bbe38b), b(0x3f8ffcb5e52d1f36)],
    [b(0xbc208ef2408930eb), b(0x3f97fa7329846feb)],
    [b(0xbc314daa07929354), b(0x3f9ff2d8cc5320c7)],
    [b(0x3c3d845cf264d016), b(0x3fa3f3289bb44643)],
    [b(0xbc343aa63f69acea), b(0x3fa7e9d144d37f33)],
    [b(0xbc4bc90382ed68a4), b(0x3fabdcc9ea69fc93)],
    [b(0x3c30fbc215a3c756), b(0x3fafcb76a6ecccab)],
    [b(0x3c572b75e84ab5e2), b(0x3fb1da9e1f36c497)],
    [b(0xbc420d100fccf991), b(0x3fb3ccc01b453709)],
    [b(0xbc0f7aac846eccfd), b(0x3fb5bbd477204be0)],
    [b(0xbc417799578a6651), b(0x3fb7a78edace5e27)],
    [b(0x3c50c85deb5bb812), b(0x3fb98fa372a35c37)],
    [b(0xbc367d2eb81bbf36), b(0x3fbb73c6faf2275c)],
    [b(0xbc014b2141507a9d), b(0x3fbd53aecba7bf00)],
    [b(0xbc58939cffeb036c), b(0x3fbf2f10e3ce6d42)],
    [b(0xbc62f3fbb178d1c5), b(0x3fc082d1fa7b9738)],
    [b(0x3c608479c62d3d77), b(0x3fc16b8fb743c879)],
    [b(0xbc6894149dc3b5f7), b(0x3fc2519dc47527b3)],
    [b(0xbc344dad213ab344), b(0x3fc334d8a850758d)],
    [b(0xbc52d415416bae28), b(0x3fc4151d589a490f)],
    [b(0xbc62e0d0b51ed237), b(0x3fc4f24940025067)],
    [b(0x3c6e8045a3cf3213), b(0x3fc5cc3a43788a30)],
    [b(0x3c6be4e50e1bf91f), b(0x3fc6a2cec76fa4b0)],
    [b(0x3c1b1e18c1f7f635), b(0x3fc775e5b50bb365)],
    [b(0xbc010946c1f6f484), b(0x3fc8455e7f3c6e5a)],
    [b(0x3c4291a88889a4e6), b(0x3fc9111927c231cf)],
    [b(0xbc6bedd6f9a25da4), b(0x3fc9d8f6441cf80b)],
    [b(0xbc6ce108006670c7), b(0x3fca9cd702648a97)],
    [b(0x3c24c65624119572), b(0x3fcb5c9d2e092baa)],
    [b(0xbc6a26e2a2682111), b(0x3fcc182b347bfc21)],
    [b(0x3c4fce159c2bb59b), b(0x3fcccf6429be6621)],
    [b(0xbc559b1cffa69603), b(0x3fcd822bccd7d86e)],
    [b(0x3c6677083288397a), b(0x3fce30668c31224e)],
    [b(0x3c69a49696faa0ec), b(0x3fced9f989d4c415)],
    [b(0x3c5ca323e77a3345), b(0x3fcf7eca9f938c6f)],
    [b(0xbc6c702625d3863b), b(0x3fd00f6031866f76)],
    [b(0x3c7180cf0e52237d), b(0x3fd05ce114cd024a)],
    [b(0xbc74be56fec860b9), b(0x3fd0a7dc060df5ee)],
    [b(0x3c5b5d970e5d9d07), b(0x3fd0f045755560d9)],
    [b(0x3c54c32e06c67499), b(0x3fd1361238136929)],
    [b(0xbc7b512d49aedaa1), b(0x3fd179378ad51274)],
    [b(0xbc5161478130996d), b(0x3fd1b9ab12ed2518)],
    [b(0xbc425feb091e921f), b(0x3fd1f762e00ced83)],
    [b(0x3c73750bc95dae67), b(0x3fd232556dcc945f)],
    [b(0xbc7257966a1044c5), b(0x3fd26a79a522d332)],
    [b(0xbc6ac6af78c05e44), b(0x3fd29fc6ddcbcb72)],
    [b(0x3c771dbd64ba4f95), b(0x3fd2d234df9ec8c9)],
    [b(0x3c6020107d2c17b0), b(0x3fd301bbe3d2b9c7)],
    [b(0xbc79d4016f0b15c4), b(0x3fd32e5496312cfc)],
    [b(0x3c7f557b51b587cc), b(0x3fd357f81637a329)],
    [b(0x3c6c88cee9bad9f9), b(0x3fd37e9ff82709ec)],
    [b(0x3c7ebde6bb284e87), b(0x3fd3a246460134f7)],
    [b(0xbc78b1d8c40ffea3), b(0x3fd3c2e580742eda)],
    [b(0x3c7de48797b477f2), b(0x3fd3e0789fb33cf7)],
    [b(0xbc78bc6105a80fa5), b(0x3fd3fafb143d754b)],
    [b(0xbc79f4cc680744f3), b(0x3fd41268c791c743)],
    [b(0x3c32ed295e9d0ef2), b(0x3fd426be1cd05c06)],
    [b(0xbc34a98b72ed3789), b(0x3fd437f7f1493531)],
    [b(0xbc75c080cdd72ddf), b(0x3fd446139cf7f413)],
    [b(0xbc6b00c622ae015e), b(0x3fd4510ef2ecb654)],
    [b(0x3c78dd5ec4960646), b(0x3fd458e841a1f7da)],
    [b(0x3c7e1f89d1adcbc6), b(0x3fd45d9e533f6cac)],
    [b(0xbc76b01ec5417056), b(0x3fd45f306dc9c883)],
];
// END GENERATED STPI

/// The constants of as_sinpipid near the zero of sin(pi x) at 1.
// BEGIN GENERATED SP_TINY_C from lgamma/lgamma.c c (tools/tables)
pub(super) const SP_TINY_C: [f64; 2] = [b(0xbffa51a6625307d3), b(0xbc816cc8f2044a4a)];
// END GENERATED SP_TINY_C

/// The coefficients of as_sinpipid near that zero.
// BEGIN GENERATED SP_TINY_CL from lgamma/lgamma.c cl (tools/tables)
pub(super) const SP_TINY_CL: [f64; 3] = [
    b(0x3fe9f9cb402bc42a),
    b(0xbfc86a8e46ddf78d),
    b(0x3f9ac644e7aa33e6),
];
// END GENERATED SP_TINY_CL

/// The cosine coefficients of as_sinpipid.
// BEGIN GENERATED SP_C from lgamma/lgamma.c c (tools/tables)
pub(super) const SP_C: [f64; 4] = [
    b(0xbf33bd3cc9be45de),
    b(0x3e503c1f081b5ac4),
    b(0xbd555d3c7e3bd8bf),
    b(0x3c4e1f4826790653),
];
// END GENERATED SP_C

/// The sine coefficients of as_sinpipid.
// BEGIN GENERATED SP_S from lgamma/lgamma.c s (tools/tables)
pub(super) const SP_S: [f64; 4] = [
    b(0x3f9921fb54442d18),
    b(0xbec4abbce625be53),
    b(0x3dd466bc67748efc),
    b(0xbcd32d26e446373a),
];
// END GENERATED SP_S

/// The cosine coefficients of as_sinpipid_accurate.
// BEGIN GENERATED SPA_C from lgamma/lgamma.c c (tools/tables)
pub(super) const SPA_C: [[f64; 2]; 5] = [
    [b(0xbf33bd3cc9be45de), b(0xbbd692b71366c792)],
    [b(0x3e503c1f081b5ac4), b(0xbaf32b342c5da62e)],
    [b(0xbd555d3c7e3cbffa), b(0x39d17fcb68af9aae)],
    [b(0x3c4e1f506890e556), b(0xb8d56c9658a7cfd5)],
    [b(0xbb3a6d193ca649a0), b(0x37961669b56f0275)],
];
// END GENERATED SPA_C

/// The sine coefficients of as_sinpipid_accurate.
// BEGIN GENERATED SPA_S from lgamma/lgamma.c s (tools/tables)
pub(super) const SPA_S: [[f64; 2]; 6] = [
    [b(0x3f9921fb54442d18), b(0x3c31a62633145c07)],
    [b(0xbec4abbce625be53), b(0x3b605511c6847960)],
    [b(0x3dd466bc6775aae2), b(0xba66dc0d14c26b21)],
    [b(0xbcd32d2cce62bd86), b(0x3972ba6dbc4b37c0)],
    [b(0x3bc50783487e6b5c), b(0xb85b77efed0f9c1f)],
    [b(0xbaae306ec8cf7c02), b(0x3745d2601f85289a)],
];
// END GENERATED SPA_S
