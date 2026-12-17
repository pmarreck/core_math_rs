// Correctly-rounded acospi of binary64 value.
//
// Copyright (c) 2021-2023 Paul Zimmermann and Tom Hubrecht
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
// ExNative translated these tables into Rust from src/binary64/acospi/acospi.c of CORE-MATH at the revision pinned in flake.nix.

//! The tables of the port of acospi/acospi.c.

use crate::b;

/// The table `T2` of acospi/acospi.c.
// BEGIN GENERATED T2_7 from acospi/acospi.c T2 (tools/tables)
pub(super) const T2_7: [[f64; 21]; 8] = [
    [
        b(0x3ff6bd4854f347e8),
        b(0xbc89d419bf9364e0),
        b(0xbfbefc9c6661e5b7),
        b(0x3c179ca5180b55aa),
        b(0x3f9ca1d6a1a9c44c),
        b(0x3c30a5c5f3ffab00),
        b(0xbf8186355ec0ec87),
        b(0xbc290303d250cef9),
        b(0x3f688afcd1153036),
        b(0xbbe3a9e0edf6f748),
        b(0xbf529a406bab1d96),
        b(0xbbeea14f456d8166),
        b(0x3f3db5f1ccb4df3d),
        b(0x3bc1a3725821b685),
        b(0xbf289eca1d981250),
        b(0xbbce6b2a02714afd),
        b(0x3f14f91891514929),
        b(0xbf024097e697ac75),
        b(0x3ef028725fa13a56),
        b(0xbedd0244cc2ecf29),
        b(0x3fee200000000000),
    ], // i=120 125.8
    [
        b(0x3ff6b96a8a6c4633),
        b(0x3c942a5c39fcb368),
        b(0xbfbee014c09c77e1),
        b(0x3c5f519340ee1c51),
        b(0x3f9c6d8d45ef9c47),
        b(0x3c260fa933f748a7),
        b(0xbf81557bd4a96cc6),
        b(0x3c29cb1ad1401493),
        b(0x3f682ed6b78f1df6),
        b(0x3c094ef0a0462522),
        b(0xbf52421ed2c68451),
        b(0x3bf7682e4495ab34),
        b(0x3f3d0bdf948aec3c),
        b(0x3bb38dcd162dd946),
        b(0xbf27f98aee02ddf5),
        b(0x3bb0eecb072f72ec),
        b(0x3f1457a1149b5646),
        b(0xbf01a2165d7cca24),
        b(0x3eef187bcb7cec0e),
        b(0xbedbcd62885527e2),
        b(0x3fee600000000000),
    ], // i=121 125.8
    [
        b(0x3ff6b5904d98702b),
        b(0x3c7c5c8c14396e8e),
        b(0xbfbec3c11b782d7d),
        b(0xbc555d9c781dd3eb),
        b(0x3f9c39d504179bc6),
        b(0x3c3beb33416803ce),
        b(0xbf812578e169baa9),
        b(0x3c12f317c0f1c61c),
        b(0x3f67d46455b2c2a7),
        b(0x3c0d0b40da640496),
        b(0xbf51ebf4baf55160),
        b(0x3bf09e5222f9f050),
        b(0x3f3c6640a11fdc9f),
        b(0x3bd0df674e5e5738),
        b(0xbf275941788f375d),
        b(0x3bcf10d7d854d878),
        b(0x3f13bba112f724ee),
        b(0xbf01098e30810d17),
        b(0x3eeded0aebaf0031),
        b(0xbedaa680478fda34),
        b(0x3feea00000000000),
    ], // i=122 125.7
    [
        b(0x3ff6b1b99800b7ed),
        b(0x3c5059111c409027),
        b(0xbfbea7a0e6eb5564),
        b(0xbc1fafcc82958193),
        b(0x3f9c06abbd6e9d6f),
        b(0x3c2fdad63e8c20ea),
        b(0xbf80f6292751f2e7),
        b(0x3c28de3daf99dec5),
        b(0x3f677b9bf7053288),
        b(0xbbe6014c85b8671f),
        b(0xbf5197b4fde5ce37),
        b(0x3bf5f84ad02da05f),
        b(0x3f3bc4f2d17dae72),
        b(0xbb96a31890a1c8e5),
        b(0xbf26bdc2d57451b6),
        b(0xbbc0c3a401e5228d),
        b(0x3f1324e3e77fc7ab),
        b(0xbf0076c00217d75a),
        b(0x3eeccdfbe5a6c1a3),
        b(0xbed98cee4fcf2bbe),
        b(0x3feee00000000000),
    ], // i=123 125.9
    [
        b(0x3ff6ade6633fef17),
        b(0x3c974599d326bc2e),
        b(0xbfbe8bb39505eead),
        b(0x3c42f918d15b78c3),
        b(0x3f9bd40f5d3daf60),
        b(0x3c39f5d6daa73b06),
        b(0xbf80c7895bda11a4),
        b(0x3c2ef5d186d9b33b),
        b(0x3f67247427ce0ae7),
        b(0x3c0c5fe515b06adc),
        b(0xbf514552d9ec5728),
        b(0x3bf83a44bb07f7e1),
        b(0x3f3b27d52b576204),
        b(0x3bd52fd86cf5c14b),
        b(0xbf2626e5b94a233d),
        b(0x3b949151f8bff16b),
        b(0x3f1293371a9ed843),
        b(0xbeffd2dea23882d9),
        b(0x3eebbabff10714b3),
        b(0xbed880062e044fa3),
        b(0x3fef200000000000),
    ], // i=124 125.9
    [
        b(0x3ff6aa16a9028432),
        b(0xbc9e105283e53b43),
        b(0xbfbe6ff899e7c8fa),
        b(0x3c4cf08f3579cd8e),
        b(0x3f9ba1fdd8915be9),
        b(0xbc36d3e0c710666c),
        b(0xbf80999647225eec),
        b(0xbc23877f3d35e288),
        b(0x3f66cee3b328b9d7),
        b(0xbc0662de2a52623a),
        b(0xbf50f4c1eea00e13),
        b(0xbbceb7e53c5edd40),
        b(0x3f3a8ec7cffe5bd7),
        b(0x3b978003f3783013),
        b(0xbf25948264043c3d),
        b(0xbbcf70afce2d6b3e),
        b(0x3f12066a48ef542e),
        b(0xbefec2c4aa17005d),
        b(0x3eeab2cf15ddfcb6),
        b(0xbed77f2a21fd64c8),
        b(0x3fef600000000000),
    ], // i=125 126.1
    [
        b(0x3ff6a64a6306414d),
        b(0xbc72728c849ad57b),
        b(0xbfbe546f6bb6dcb8),
        b(0xbc59e2f326d92b3b),
        b(0x3f9b70752e026b3c),
        b(0x3c27c0c7ad59433c),
        b(0xbf806c4cc377a7e5),
        b(0xbc2e41cb146c0d66),
        b(0x3f667ae1a12664b1),
        b(0xbc0b0e5b17d509c9),
        b(0xbf50a5f63997fcf1),
        b(0xbbe6b95ad6b086ae),
        b(0x3f39f9abf1cc3708),
        b(0x3bdd6df1c906a040),
        b(0xbf25067290b096f8),
        b(0xbbc3737f8bdc835a),
        b(0x3f117e4f0b59ae7f),
        b(0xbefdbcc3b84025fd),
        b(0x3ee9b5a8297a1a19),
        b(0xbed689c4be4c0070),
        b(0x3fefa00000000000),
    ], // i=126 126.2
    [
        b(0x3ff6a2818c0bd494),
        b(0xbc915b6d202d0da3),
        b(0xbfbe39178965b6c5),
        b(0xbc5082ecfd3bb682),
        b(0x3f9b3f7371afd246),
        b(0x3c3854e6a9a87f2c),
        b(0xbf803fa9c7ef56b4),
        b(0x3c2eccc6e0d8b7cf),
        b(0x3f662865496eebce),
        b(0x3c09bb1c6557ef02),
        b(0xbf5058e426559db1),
        b(0xbbf951a08db4b9fb),
        b(0x3f396863edd5ccb1),
        b(0x3bd325e96755fbd9),
        b(0xbf247c9187e64945),
        b(0xbbc79a6eae9cf927),
        b(0x3f10fab900b19d52),
        b(0xbefcc072944ca63d),
        b(0x3ee8c2d0587a6320),
        b(0xbed59f4887a28d6d),
        b(0x3fefdffff0000000),
    ], // i=127 126.2
];
// END GENERATED T2_7
