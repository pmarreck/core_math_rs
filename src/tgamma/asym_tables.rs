// Correctly-rounded true gamma function for binary64 value.
//
// Copyright (c) 2024 Alexei Sibidanov <sibid@uvic.ca>.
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
// ExNative translated these tables into Rust from src/binary64/tgamma/tgamma.c of CORE-MATH at the revision pinned in flake.nix.

//! The corrections of the index of as_logd.

use crate::b;

/// The corrections of the index of as_logd.
// BEGIN GENERATED B from tgamma/tgamma.c B (tools/tables)
pub(super) const B: [(u16, i16); 32] = [
    (301, 27565),
    (7189, 24786),
    (13383, 22167),
    (18923, 19696),
    (23845, 17361),
    (28184, 15150),
    (31969, 13054),
    (35231, 11064),
    (37996, 9173),
    (40288, 7372),
    (42129, 5657),
    (43542, 4020),
    (44546, 2457),
    (45160, 962),
    (45399, -468),
    (45281, -1838),
    (44821, -3151),
    (44032, -4412),
    (42929, -5622),
    (41522, -6786),
    (39825, -7905),
    (37848, -8982),
    (35602, -10020),
    (33097, -11020),
    (30341, -11985),
    (27345, -12916),
    (24115, -13816),
    (20661, -14685),
    (16989, -15526),
    (13107, -16339),
    (9022, -17126),
    (4740, -17889),
];
// END GENERATED B

/// The first factors of the reduction of as_logd.
// BEGIN GENERATED R1 from tgamma/tgamma.c r1 (tools/tables)
pub(super) const R1: [f64; 33] = [
    b(0x3ff0000000000000),
    b(0x3fef508000000000),
    b(0x3feea4a000000000),
    b(0x3fedfca000000000),
    b(0x3fed582000000000),
    b(0x3fecb72000000000),
    b(0x3fec19a000000000),
    b(0x3feb7f8000000000),
    b(0x3feae8a000000000),
    b(0x3fea550000000000),
    b(0x3fe9c4a000000000),
    b(0x3fe9374000000000),
    b(0x3fe8ace000000000),
    b(0x3fe8258000000000),
    b(0x3fe7a12000000000),
    b(0x3fe71f8000000000),
    b(0x3fe6a0a000000000),
    b(0x3fe6248000000000),
    b(0x3fe5ab0000000000),
    b(0x3fe5342000000000),
    b(0x3fe4bfe000000000),
    b(0x3fe44e0000000000),
    b(0x3fe3dea000000000),
    b(0x3fe371a000000000),
    b(0x3fe3070000000000),
    b(0x3fe29ea000000000),
    b(0x3fe2388000000000),
    b(0x3fe1d48000000000),
    b(0x3fe172c000000000),
    b(0x3fe1130000000000),
    b(0x3fe0b56000000000),
    b(0x3fe059c000000000),
    b(0x3fe0000000000000),
];
// END GENERATED R1

/// The second factors of the reduction of as_logd.
// BEGIN GENERATED R2 from tgamma/tgamma.c r2 (tools/tables)
pub(super) const R2: [f64; 33] = [
    b(0x3ff0000000000000),
    b(0x3feffa7000000000),
    b(0x3feff4f000000000),
    b(0x3fefef6000000000),
    b(0x3fefe9e000000000),
    b(0x3fefe45000000000),
    b(0x3fefded000000000),
    b(0x3fefd94000000000),
    b(0x3fefd3c000000000),
    b(0x3fefce4000000000),
    b(0x3fefc8c000000000),
    b(0x3fefc34000000000),
    b(0x3fefbdc000000000),
    b(0x3fefb84000000000),
    b(0x3fefb2c000000000),
    b(0x3fefad4000000000),
    b(0x3fefa7c000000000),
    b(0x3fefa24000000000),
    b(0x3fef9cd000000000),
    b(0x3fef975000000000),
    b(0x3fef91e000000000),
    b(0x3fef8c6000000000),
    b(0x3fef86f000000000),
    b(0x3fef817000000000),
    b(0x3fef7c0000000000),
    b(0x3fef769000000000),
    b(0x3fef711000000000),
    b(0x3fef6ba000000000),
    b(0x3fef663000000000),
    b(0x3fef60c000000000),
    b(0x3fef5b5000000000),
    b(0x3fef55e000000000),
    b(0x3fef507000000000),
];
// END GENERATED R2

/// The logarithms of the first factors.
// BEGIN GENERATED L1 from tgamma/tgamma.c l1 (tools/tables)
pub(super) const L1: [[f64; 2]; 33] = [
    [b(0x0000000000000000), b(0x0000000000000000)],
    [b(0x3da9f5e440f128db), b(0x3f962d07ab000000)],
    [b(0xbda527d64b444fa3), b(0x3fa62f483d000000)],
    [b(0x3d83aff57187d0cf), b(0x3fb0a26721400000)],
    [b(0xbd64634c201e2b9c), b(0x3fb62e04bc000000)],
    [b(0xbdbd46364a8017c7), b(0x3fbbb9db70800000)],
    [b(0xbdb882b6acb3f696), b(0x3fc0a29f69c00000)],
    [b(0x3da5a5833aeff542), b(0x3fc368507da00000)],
    [b(0xbdb3876d32b0cbf5), b(0x3fc62e4116c00000)],
    [b(0x3daf5712171380e6), b(0x3fc8f41d56800000)],
    [b(0x3dbfc0b2e87a92c1), b(0x3fcbb98bc4c00000)],
    [b(0x3db44c7ceb2f93f2), b(0x3fce7f71f0800000)],
    [b(0x3daa147c39e44eba), b(0x3fd0a2bfe2c00000)],
    [b(0x3da36d8fc46707d1), b(0x3fd205afe0300000)],
    [b(0xbda0fd8155ea5850), b(0x3fd3685b58900000)],
    [b(0x3da8954f1c1b010f), b(0x3fd4cb42e1900000)],
    [b(0xbdb5d0bcd7fa4afa), b(0x3fd62e3e78c00000)],
    [b(0xbdbb0a96458bf187), b(0x3fd7912364700000)],
    [b(0x3dbc543eab5348b9), b(0x3fd8f42299600000)],
    [b(0xbda15143e5c177e1), b(0x3fda5711c7e00000)],
    [b(0x3d93be09bf52475c), b(0x3fdbb9c3ceb00000)],
    [b(0xbd79b3b32e71e21d), b(0x3fdd1cd255b00000)],
    [b(0xbd98f02175f93786), b(0x3fde7fb067100000)],
    [b(0xbdbc5fb374b7ddcf), b(0x3fdfe2980ec00000)],
    [b(0xbdb8e174c5571bbd), b(0x3fe0a2aef3500000)],
    [b(0x3dbfa33ff819b3ec), b(0x3fe15420d4900000)],
    [b(0x3d923d2634096ca6), b(0x3fe2058ca7900000)],
    [b(0x3d9c8afc264146b2), b(0x3fe2b7156ff00000)],
    [b(0x3dae21780abaa301), b(0x3fe3686c62000000)],
    [b(0x3db3d67aee28cdc4), b(0x3fe419f01cd00000)],
    [b(0x3dbccd8a77731be8), b(0x3fe4cb504d680000)],
    [b(0x3da0cc7dc4dbbcfd), b(0x3fe57cb333b80000)],
    [b(0x3db1cf79abc9e3b4), b(0x3fe62e42fef80000)],
];
// END GENERATED L1

/// The logarithms of the second factors.
// BEGIN GENERATED L2 from tgamma/tgamma.c l2 (tools/tables)
pub(super) const L2: [[f64; 2]; 32] = [
    [b(0x0000000000000000), b(0x0000000000000000)],
    [b(0x3db2ccace5b018a7), b(0x3f4641ef40000000)],
    [b(0xbdb88a5cd275513a), b(0x3f5623d3f0000000)],
    [b(0xbd90006a77b80a2d), b(0x3f60a45310000000)],
    [b(0x3d881a0ebe451dd0), b(0x3f6627a998000000)],
    [b(0x3da4297627f3b4ac), b(0x3f6bbc0150000000)],
    [b(0x3dbafb8521676db1), b(0x3f70a0a0c8000000)],
    [b(0x3db080b4c8bf43ca), b(0x3f736bc4a0000000)],
    [b(0x3dabbcdc4ef244f5), b(0x3f762f5a48000000)],
    [b(0xbdbeb4354215c794), b(0x3f78f36a44000000)],
    [b(0xbdb020c23741371b), b(0x3f7bb7f4b8000000)],
    [b(0xbdbff1289819f095), b(0x3f7e7cf9d4000000)],
    [b(0x3db9b1383de1a3f4), b(0x3f80a13cde000000)],
    [b(0x3d97fa1788e44213), b(0x3f82043a52000000)],
    [b(0x3daf22c04fdaaa38), b(0x3f83677558000000)],
    [b(0xbdbd9828c736de23), b(0x3f84caee08000000)],
    [b(0xbdb41b9d79946440), b(0x3f862ea474000000)],
    [b(0x3dbaced891ec8e07), b(0x3f879298b2000000)],
    [b(0xbdbe4c5365e893ff), b(0x3f88f2be4e000000)],
    [b(0x3dbe8d32fe7dc6f5), b(0x3f8a572dbe000000)],
    [b(0xbdb3bf707f8ee0b7), b(0x3f8bb7cd50000000)],
    [b(0xbdbc60b95a619b91), b(0x3f8d1cb84a000000)],
    [b(0x3da64cbc2b83b45c), b(0x3f8e7dd224000000)],
    [b(0xbda68543f75f32c6), b(0x3f8fe338fc000000)],
    [b(0x3db421a5be17c2ec), b(0x3f90a266bb000000)],
    [b(0xbdaf6b329a1da537), b(0x3f91534f84000000)],
    [b(0xbda9a217f361c264), b(0x3f92065ff9000000)],
    [b(0x3d73856e49eac8dd), b(0x3f92b78651000000)],
    [b(0x3d8c6c3e72a945a1), b(0x3f9368cb54000000)],
    [b(0xbdbdcfdc96d3a1c6), b(0x3f941a2f0d000000)],
    [b(0x3d9a0da4813daf37), b(0x3f94cbb185000000)],
    [b(0x3dbb4d3084ac1ad1), b(0x3f957d52c8000000)],
];
// END GENERATED L2

/// The coefficients of as_logd.
// BEGIN GENERATED LOG_C from tgamma/tgamma.c c (tools/tables)
pub(super) const LOG_C: [f64; 4] = [
    b(0xbfdfffffffffffd3),
    b(0x3fd55555555543d5),
    b(0xbfd000002bb2d74e),
    b(0x3fc999a692c56e4e),
];
// END GENERATED LOG_C

/// The sines and cosines of as_sinpid.
// BEGIN GENERATED ST from tgamma/tgamma.c st (tools/tables)
pub(super) const ST: [[f64; 2]; 65] = [
    [b(0x0000000000000000), b(0x0000000000000000)],
    [b(0xbbfb1d63091a0130), b(0x3f992155f7a3667e)],
    [b(0xbc2912bd0d569a90), b(0x3fa91f65f10dd814)],
    [b(0xbc49a088a8bf6b2c), b(0x3fb2d52092ce19f6)],
    [b(0xbc3e2718d26ed688), b(0x3fb917a6bc29b42c)],
    [b(0x3c4a2704729ae56d), b(0x3fbf564e56a9730e)],
    [b(0x3c513000a89a11e0), b(0x3fc2c8106e8e613a)],
    [b(0x3c6531ff779ddac6), b(0x3fc5e214448b3fc6)],
    [b(0xbc626d19b9ff8d82), b(0x3fc8f8b83c69a60b)],
    [b(0xbc1af1439e521935), b(0x3fcc0b826a7e4f63)],
    [b(0xbc642deef11da2c4), b(0x3fcf19f97b215f1b)],
    [b(0x3c7824c20ab7aa9a), b(0x3fd111d262b1f677)],
    [b(0xbc75d28da2c4612d), b(0x3fd294062ed59f06)],
    [b(0x3c70c97c4afa2518), b(0x3fd4135c94176601)],
    [b(0xbc1efdc0d58cf620), b(0x3fd58f9a75ab1fdd)],
    [b(0xbc744b19e0864c5d), b(0x3fd7088530fa459f)],
    [b(0xbc672cedd3d5a610), b(0x3fd87de2a6aea963)],
    [b(0x3c66da81290bdbab), b(0x3fd9ef7943a8ed8a)],
    [b(0x3c65b362cb974183), b(0x3fdb5d1009e15cc0)],
    [b(0x3c56850e59c37f8f), b(0x3fdcc66e9931c45e)],
    [b(0x3c5e0d891d3c6841), b(0x3fde2b5d3806f63b)],
    [b(0xbc32ec1fc1b776b8), b(0x3fdf8ba4dbf89aba)],
    [b(0xbc8a5a014347406c), b(0x3fe073879922ffee)],
    [b(0xbc8ef23b69abe4f1), b(0x3fe11eb3541b4b23)],
    [b(0x3c8b25dd267f6600), b(0x3fe1c73b39ae68c8)],
    [b(0xbc85da743ef3770c), b(0x3fe26d054cdd12df)],
    [b(0xbc6efcc626f74a6f), b(0x3fe30ff7fce17035)],
    [b(0x3c7e3e25e3954964), b(0x3fe3affa292050b9)],
    [b(0x3c68076a2cfdc6b3), b(0x3fe44cf325091dd6)],
    [b(0x3c63c293edceb327), b(0x3fe4e6cabbe3e5e9)],
    [b(0xbc875720992bfbb2), b(0x3fe57d69348ceca0)],
    [b(0xbc7251b352ff2a37), b(0x3fe610b7551d2cdf)],
    [b(0xbc8bdd3413b26456), b(0x3fe6a09e667f3bcd)],
    [b(0x3c80d4ef0f1d915c), b(0x3fe72d0837efff96)],
    [b(0xbc70f537acdf0ad7), b(0x3fe7b5df226aafaf)],
    [b(0xbc76f420f8ea3475), b(0x3fe83b0e0bff976e)],
    [b(0xbc82c5e12ed1336d), b(0x3fe8bc806b151741)],
    [b(0x3c83d419a920df0b), b(0x3fe93a22499263fb)],
    [b(0xbc830ee286712474), b(0x3fe9b3e047f38741)],
    [b(0xbc7128bb015df175), b(0x3fea29a7a0462782)],
    [b(0x3c39f630e8b6dac8), b(0x3fea9b66290ea1a3)],
    [b(0xbc8926da300ffcce), b(0x3feb090a58150200)],
    [b(0xbc8bc69f324e6d61), b(0x3feb728345196e3e)],
    [b(0xbc8825a732ac700a), b(0x3febd7c0ac6f952a)],
    [b(0xbc76e0b1757c8d07), b(0x3fec38b2f180bdb1)],
    [b(0xbc52fb761e946603), b(0x3fec954b213411f5)],
    [b(0xbc5e7b6bb5ab58ae), b(0x3feced7af43cc773)],
    [b(0xbc84ef5295d25af2), b(0x3fed4134d14dc93a)],
    [b(0x3c7457e610231ac2), b(0x3fed906bcf328d46)],
    [b(0x3c883c37c6107db3), b(0x3feddb13b6ccc23c)],
    [b(0xbc8014c76c126527), b(0x3fee212104f686e5)],
    [b(0xbc616b56f2847754), b(0x3fee6288ec48e112)],
    [b(0x3c8760b1e2e3f81e), b(0x3fee9f4156c62dda)],
    [b(0x3c7e82c791f59cc2), b(0x3feed740e7684963)],
    [b(0x3c752c7adc6b4989), b(0x3fef0a7efb9230d7)],
    [b(0xbc7d7bafb51f72e6), b(0x3fef38f3ac64e589)],
    [b(0x3c7562172a361fd3), b(0x3fef6297cff75cb0)],
    [b(0x3c7ab256778ffcb6), b(0x3fef8764fa714ba9)],
    [b(0xbc87a0a8ca13571f), b(0x3fefa7557f08a517)],
    [b(0x3c81ec8668ecacee), b(0x3fefc26470e19fd3)],
    [b(0xbc887df6378811c7), b(0x3fefd88da3d12526)],
    [b(0x3c6521ecd0c67e35), b(0x3fefe9cdad01883a)],
    [b(0xbc6c57bc2e24aa15), b(0x3feff621e3796d7e)],
    [b(0xbc81354d4556e4cb), b(0x3feffd886084cd0d)],
    [b(0x0000000000000000), b(0x3ff0000000000000)],
];
// END GENERATED ST

/// The cosine coefficients of as_sinpid.
// BEGIN GENERATED SINPI_C from tgamma/tgamma.c c (tools/tables)
pub(super) const SINPI_C: [f64; 4] = [
    b(0xbf33bd3cc9be45de),
    b(0x3e503c1f081b5ac4),
    b(0xbd555d3c7e3bd8bf),
    b(0x3c4e1f4826790653),
];
// END GENERATED SINPI_C

/// The sine coefficients of as_sinpid.
// BEGIN GENERATED SINPI_S from tgamma/tgamma.c s (tools/tables)
pub(super) const SINPI_S: [f64; 4] = [
    b(0x3f9921fb54442d18),
    b(0xbec4abbce625be53),
    b(0x3dd466bc67748efc),
    b(0xbcd32d26e446373a),
];
// END GENERATED SINPI_S

/// The first table of as_expd.
// BEGIN GENERATED E0 from tgamma/tgamma.c E0 (tools/tables)
pub(super) const E0: [[f64; 2]; 32] = [
    [b(0x0000000000000000), b(0x3ff0000000000000)],
    [b(0x3c8d73e2a475b465), b(0x3ff059b0d3158574)],
    [b(0x3c98a62e4adc610b), b(0x3ff0b5586cf9890f)],
    [b(0xbc96c51039449b3a), b(0x3ff11301d0125b51)],
    [b(0xbc819041b9d78a76), b(0x3ff172b83c7d517b)],
    [b(0x3c9e016e00a2643c), b(0x3ff1d4873168b9aa)],
    [b(0x3c99b07eb6c70573), b(0x3ff2387a6e756238)],
    [b(0x3c8612e8afad1255), b(0x3ff29e9df51fdee1)],
    [b(0x3c86f46ad23182e4), b(0x3ff306fe0a31b715)],
    [b(0xbc963aeabf42eae2), b(0x3ff371a7373aa9cb)],
    [b(0x3c8ada0911f09ebc), b(0x3ff3dea64c123422)],
    [b(0x3c489b7a04ef80d0), b(0x3ff44e086061892d)],
    [b(0x3c7d4397afec42e2), b(0x3ff4bfdad5362a27)],
    [b(0xbc807abe1db13cad), b(0x3ff5342b569d4f82)],
    [b(0x3c96324c054647ad), b(0x3ff5ab07dd485429)],
    [b(0xbc9383c17e40b497), b(0x3ff6247eb03a5585)],
    [b(0xbc9bdd3413b26456), b(0x3ff6a09e667f3bcd)],
    [b(0xbc816e4786887a99), b(0x3ff71f75e8ec5f74)],
    [b(0xbc841577ee04992f), b(0x3ff7a11473eb0187)],
    [b(0xbc9d4c1dd41532d8), b(0x3ff82589994cce13)],
    [b(0x3c96e9f156864b27), b(0x3ff8ace5422aa0db)],
    [b(0xbc675fc781b57ebc), b(0x3ff93737b0cdc5e5)],
    [b(0x3c7c7c46b071f2be), b(0x3ff9c49182a3f090)],
    [b(0xbc9d2f6edb8d41e1), b(0x3ffa5503b23e255d)],
    [b(0x3c97a1cd345dcc81), b(0x3ffae89f995ad3ad)],
    [b(0xbc75584f7e54ac3b), b(0x3ffb7f76f2fb5e47)],
    [b(0x3c811065895048dd), b(0x3ffc199bdd85529c)],
    [b(0x3c7503cbd1e949db), b(0x3ffcb720dcef9069)],
    [b(0x3c82ed02d75b3707), b(0x3ffd5818dcfba487)],
    [b(0xbc91a5cd4f184b5c), b(0x3ffdfc97337b9b5f)],
    [b(0xbc9e9c23179c2893), b(0x3ffea4afa2a490da)],
    [b(0x3c99d3e12dd8a18b), b(0x3fff50765b6e4540)],
];
// END GENERATED E0

/// The second table of as_expd.
// BEGIN GENERATED E1 from tgamma/tgamma.c E1 (tools/tables)
pub(super) const E1: [[f64; 2]; 32] = [
    [b(0x0000000000000000), b(0x3ff0000000000000)],
    [b(0xbc8d7c96f201bb2f), b(0x3ff002c605e2e8cf)],
    [b(0xbc75e00e62d6b30d), b(0x3ff0058c86da1c0a)],
    [b(0x3c7da93f90835f75), b(0x3ff0085382faef83)],
    [b(0xbc84f6b2a7609f71), b(0x3ff00b1afa5abcbf)],
    [b(0xbc6406ac4e81a645), b(0x3ff00de2ed0ee0f5)],
    [b(0x3c9c1d0660524e08), b(0x3ff010ab5b2cbd11)],
    [b(0xbc72b6aeb6176892), b(0x3ff0137444c9b5b5)],
    [b(0x3c9b61299ab8cdb7), b(0x3ff0163da9fb3335)],
    [b(0xbc7008eff5142bf9), b(0x3ff019078ad6a19f)],
    [b(0x3c75e7626621eb5b), b(0x3ff01bd1e77170b4)],
    [b(0xbc8c11f5239bf535), b(0x3ff01e9cbfe113ef)],
    [b(0xbc82bf310fc54eb6), b(0x3ff02168143b0281)],
    [b(0xbc9314aa16278aa3), b(0x3ff02433e494b755)],
    [b(0xbc7082ef51b61d7e), b(0x3ff027003103b10e)],
    [b(0x3c564cbba902ca27), b(0x3ff029ccf99d720a)],
    [b(0xbc719083535b085d), b(0x3ff02c9a3e778061)],
    [b(0xbc8b8db0e9dbd87e), b(0x3ff02f67ffa765e6)],
    [b(0x3c9fea8d61ed6016), b(0x3ff032363d42b027)],
    [b(0x3c9bc2ee8e5799ac), b(0x3ff03504f75ef071)],
    [b(0x3c656811eeade11a), b(0x3ff037d42e11bbcc)],
    [b(0xbc9f1a93c1b824d3), b(0x3ff03aa3e170aafe)],
    [b(0x3c9b7c00e7b751da), b(0x3ff03d7411915a8a)],
    [b(0x3c99dc3add8f9c02), b(0x3ff04044be896ab6)],
    [b(0xbc90a31c1977c96e), b(0x3ff04315e86e7f85)],
    [b(0x3c735bc86af4ee9a), b(0x3ff045e78f5640b9)],
    [b(0x3c621cd53d5e8b66), b(0x3ff048b9b35659d8)],
    [b(0xbc7e7992580447b0), b(0x3ff04b8c54847a28)],
    [b(0x3c84c3793aa0d08d), b(0x3ff04e5f72f654b1)],
    [b(0x3c979a8be239ca45), b(0x3ff051330ec1a03f)],
    [b(0xbc9abcae24b819df), b(0x3ff0540727fc1762)],
    [b(0x3c806c87433776c9), b(0x3ff056dbbebb786b)],
];
// END GENERATED E1

/// The coefficients of as_expd.
// BEGIN GENERATED EXP_C from tgamma/tgamma.c c (tools/tables)
pub(super) const EXP_C: [[f64; 2]; 5] = [
    [b(0x3f462e42fefa39ef), b(0x3bdabc9e3bf9d4d1)],
    [b(0x3e8ebfbdff82c58e), b(0x3b2ec07243b4e585)],
    [b(0x3dcc6b08d704a0bf), b(0x3a694bac118264d5)],
    [b(0x3d03b2ab719edc2d), b(0x39ab530cee32e3de)],
    [b(0x3c35d87fe98a5fc4), b(0xb8c63e85fdbde1ca)],
];
// END GENERATED EXP_C

/// The coefficients of as_lgamma_asym for arguments above 11.5.
// BEGIN GENERATED ASYM_C_LARGE from tgamma/tgamma.c c (tools/tables)
pub(super) const ASYM_C_LARGE: [[f64; 2]; 8] = [
    [b(0x3fdacfe390c97d69), b(0x3c734acf208a22c4)],
    [b(0x3fb5555555555555), b(0x3c531799ffbcdddb)],
    [b(0xbf66c16c16c165a9), b(0x3c01eefaee02f690)],
    [b(0x3f4a01a019ada522), b(0xbbd4d52971deb155)],
    [b(0xbf4381377e3a546d), b(0x3befd1b354a8db62)],
    [b(0x3f4b9486dc1c9886), b(0xbbe2dac4b8cca031)],
    [b(0xbf5f3ecd8799f337), b(0x3bfda5dd745e3963)],
    [b(0x3f76d399e5618390), b(0x3c115e3000de141a)],
];
// END GENERATED ASYM_C_LARGE

/// The coefficients of as_lgamma_asym for the other arguments.
// BEGIN GENERATED ASYM_C_SMALL from tgamma/tgamma.c c (tools/tables)
pub(super) const ASYM_C_SMALL: [[f64; 2]; 13] = [
    [b(0x3fdacfe390c97d69), b(0x3c7f06a157d44d5b)],
    [b(0x3fb5555555555541), b(0x3c59d5fc10df4161)],
    [b(0xbf66c16c16bfb733), b(0xbbf557d8fba9e97a)],
    [b(0x3f4a01a01651819c), b(0xbbedd3c0f402122a)],
    [b(0xbf438136b229bfb4), b(0xbbc879990edddc5f)],
    [b(0x3f4b94c0472d00a0), b(0x3be215a15f7d9289)],
    [b(0xbf5f619a122c3918), b(0x3bf13405abdba76d)],
    [b(0x3f79edef47081644), b(0x3c1d9d833b12b9b0)],
    [b(0xbf9bfc20185bf7cc), b(0xbc38aa555605e3b1)],
    [b(0x3fc0e832a9372330), b(0x3c5871cbde1ab342)],
    [b(0xbfe2beb46518ed4a), b(0xbc50298c44c99cee)],
    [b(0x3ffe5717107e0999), b(0x3c75bdfe7ac38f81)],
    [b(0xc0090c04fbd840a6), b(0xbc95d2fbfe47e148)],
];
// END GENERATED ASYM_C_SMALL
