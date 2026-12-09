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
// Source map: `C_4` is rows 73 to 94 of the table `C` (lines 171-192 of erfc.c).

//! The table `C` of the fast path of `cr_erf_fast` in `cr_erfc`: for 1 <= i < 95, `C[i-1]` is a degree-10 polynomial approximation of erf(i/16+1/32+x) for -1/32 <= x <= 1/32.
//! Part 4: rows 73 to 94.

use crate::b;

// BEGIN GENERATED C_4 from erfc/erfc.c C (tools/tables)
pub(super) const C_4: [[f64; 13]; 22] = [
    [
        b(0x3feffffffff4b453),
        b(0x3c859b25048a61cc),
        b(0x3e0a887bd2b4404f),
        b(0xba82556d8ad4dd44),
        b(0xbe2e78be33fb01da),
        b(0x3e46c6ef0b68629e),
        b(0xbe58e36e9a44c497),
        b(0x3e65286ee37c531e),
        b(0xbe6d146395886537),
        b(0x3e7090902855d5f0),
        b(0xbe6fd0d1e8fcb6df),
        b(0x3e6a10f65c3c5a7b),
        b(0xbe624888c323daf3),
    ], // i=73 90.536
    [
        b(0x3feffffffff9bec8),
        b(0xbc76755054654b62),
        b(0x3dfdc479de0ef004),
        b(0xba9c3434581af3b8),
        b(0xbe21535aee3eb1b2),
        b(0x3e3a4547ed264758),
        b(0xbe4d2308d0dead0f),
        b(0x3e5929d46a9a7edc),
        b(0xbe6195dbfd4afd19),
        b(0x3e646630f49ccd2f),
        b(0xbe63fa4637c64ebc),
        b(0x3e60b98a6e0cfc02),
        b(0xbe58093f032972f3),
    ], // i=74 91.092
    [
        b(0x3feffffffffc901c),
        b(0x3c69c951c943961c),
        b(0x3df0916f04b6e18d),
        b(0x3a81bdf9650721ea),
        b(0xbe138b90f78fbe14),
        b(0x3e2e0d7765326885),
        b(0xbe40e9760d0ac127),
        b(0x3e4daad91166722d),
        b(0xbe5513c51b9838ed),
        b(0x3e58e27fb85ba534),
        b(0xbe58d6f6bd99eaff),
        b(0x3e553c31e52fff08),
        b(0xbe4f3bfd31796bc0),
    ], // i=75 91.685
    [
        b(0x3feffffffffe202d),
        b(0x3c8a54841f566a61),
        b(0x3de24caf2c32af16),
        b(0x3a802e3358112fa1),
        b(0xbe05dfa962d49548),
        b(0x3e210ca1ff2af812),
        b(0xbe3377c7e98dd9b4),
        b(0x3e4156649e0b5dd2),
        b(0xbe49092f4db426c5),
        b(0x3e4e12a29b227972),
        b(0xbe4e94e18d5271a9),
        b(0x3e4aae38927ee69b),
        b(0xbe441121b0293be1),
    ], // i=76 92.286
    [
        b(0x3feffffffffefc57),
        b(0xbc68225a9658ef84),
        b(0x3dd40dfd87456f4f),
        b(0xba7a6d5c55f8e63b),
        b(0xbdf848f101ce14c8),
        b(0x3e132fed47f8dd28),
        b(0xbe2638ff4a6975f2),
        b(0x3e3416d25168a6b8),
        b(0xbe3d78fb22f58668),
        b(0x3e42009c6b4e61ea),
        b(0xbe42a459e59c850b),
        b(0x3e4096a3e8dac0ea),
        b(0xbe397fba69de37d8),
    ], // i=77 92.91
    [
        b(0x3fefffffffff748e),
        b(0x3c6ae15e36044aac),
        b(0x3dc5ce9ab1670dd6),
        b(0x3a4cc9bbfb723fc4),
        b(0xbdeabf69bd9866f7),
        b(0x3e056ae1e8abbbbf),
        b(0xbe1927ca04d1a7a8),
        b(0x3e2713d3b07d7a36),
        b(0xbe31318f5d7d717b),
        b(0x3e355ab94fdfd1f4),
        b(0xbe368216fb90717a),
        b(0x3e346ad5ce577d65),
        b(0xbe30065a20073e81),
    ], // i=78 93.545
    [
        b(0x3fefffffffffb5b0),
        b(0xbc850fb19119064f),
        b(0x3db7872d9fa10ab2),
        b(0xba57760afdf543a4),
        b(0xbddd39eaac4a0b47),
        b(0x3df7b67ab8af33d6),
        b(0xbe0c3ced54e694ea),
        b(0x3e1a4875d8a47f12),
        b(0xbe23e213e6f5c296),
        b(0x3e2919137301f897),
        b(0xbe2aea6bd9b34930),
        b(0x3e28e06e4ab5925f),
        b(0xbe23ed1d979421b2),
    ], // i=79 94.198
    [
        b(0x3fefffffffffd8b3),
        b(0xbc65182469c211e0),
        b(0x3da92ff33023d5c3),
        b(0xba42932180032bd1),
        b(0xbdcfae4fe28d12dd),
        b(0x3dea0a80964d6e97),
        b(0xbdff6f47be478e2a),
        b(0x3e0dad968cdacb13),
        b(0xbe16ca68a8bfdb81),
        b(0x3e1d3a79e5305b4a),
        b(0xbe1fe1534ebf69c7),
        b(0x3e1e01ee76d92779),
        b(0xbe1883ed9069f3fd),
    ], // i=80 94.867
    [
        b(0x3fefffffffffeb60),
        b(0xbc74d3f53e684bf8),
        b(0x3d9ac0f5f322937a),
        b(0xba38e8ab19224e58),
        b(0xbdc108dc99cf03e5),
        b(0x3ddc5db17016a0c6),
        b(0xbdf159f41ea079c3),
        b(0x3e009ced3e9b7204),
        b(0xbe09e4dace066800),
        b(0x3e10dd5e0e9749b6),
        b(0xbe12b3aa6599d0b5),
        b(0x3e11eb5e8e4ffe8f),
        b(0xbe0dd8955967ed31),
    ], // i=81 95.555
    [
        b(0x3feffffffffff542),
        b(0x3c6b57ed63ed8110),
        b(0x3d8c324c20e337e5),
        b(0x3a253fd8abf42ed9),
        b(0xbdb22c6b11327305),
        b(0x3dcea5f66f89cbd4),
        b(0xbde2ff1e0a81bedc),
        b(0x3df270ddbd8e501f),
        b(0xbdfd2992b5c25c93),
        b(0x3e03492d76bdf266),
        b(0xbe05bc7361853dde),
        b(0x3e053121ae3f1d2e),
        b(0xbe01fb0f7e3f242b),
    ], // i=82 96.256
    [
        b(0x3feffffffffffa73),
        b(0xbc76fead614b7934),
        b(0x3d7d7c593130dd16),
        b(0xba08e78574fe0514),
        b(0xbda33c1e2f16e037),
        b(0x3dc06c53fdc74764),
        b(0xbdd4a029a87915ac),
        b(0x3de44bd86238ff0d),
        b(0xbdf0474ac3a80072),
        b(0x3df5db2a89e9bc47),
        b(0xbdf906f4b51a7f75),
        b(0x3df8d189784c1f50),
        b(0xbdf571a4760f483d),
    ], // i=83 96.973
    [
        b(0x3feffffffffffd27),
        b(0x3c719e1a84064c56),
        b(0x3d6e9810295890f9),
        b(0x3a0f998d55766fdb),
        b(0xbd943262ab4b77b2),
        b(0x3db1756eae580a28),
        b(0xbdc6359d5b0d251e),
        b(0x3dd626391bd58994),
        b(0xbde203efc6c9f556),
        b(0x3de88c0b111be900),
        b(0xbdec8ca211a38811),
        b(0x3decc911f684d612),
        b(0xbde950e3edf09a71),
    ], // i=84 97.706
    [
        b(0x3feffffffffffe8d),
        b(0x3c5e766e2c801398),
        b(0x3d5f7f338086a87b),
        b(0xb9ddfa0c27b527e0),
        b(0xbd8509f766d9f287),
        b(0x3da268e278ede221),
        b(0xbdb7b7b43e9a1b0e),
        b(0x3dc7f7aadab6b398),
        b(0xbdd3c3cc6aafba0b),
        b(0x3ddb52c69b4ab6de),
        b(0xbde0222c438d1182),
        b(0x3de0888e14314f83),
        b(0xbddd96aaea63b362),
    ], // i=85 98.453
    [
        b(0x3fefffffffffff45),
        b(0xbc85948eec884df5),
        b(0x3d501647ba79874e),
        b(0x3986d5d39dabc300),
        b(0xbd75be1cf20840dc),
        b(0x3d93418096320daf),
        b(0xbda91e9beb94b447),
        b(0x3db9b762261756a7),
        b(0xbdc57f320a630c91),
        b(0x3dce24b78ce82b11),
        b(0xbdd2112fff5c77aa),
        b(0x3dd2cfdd93a41786),
        b(0xbdd11ea1f35b4d2b),
    ], // i=86 99.218
    [
        b(0x3fefffffffffffa2),
        b(0x3c6d07509a1a9440),
        b(0x3d404e15ecc7f401),
        b(0xb9d0858e34f7a6a6),
        b(0xbd664ac1f9b95f96),
        b(0x3d83fa8302ade993),
        b(0xbd9a62b70897719e),
        b(0x3dab5c619266e9f0),
        b(0xbdb72de32129cbb8),
        b(0x3dc07ae94305c398),
        b(0xbdc40c45a9e95152),
        b(0x3dc533d127efdf16),
        b(0xbdc39dc242ba4cda),
    ], // i=87 99.994
    [
        b(0x3fefffffffffffd1),
        b(0x3c83b6fc0b729759),
        b(0x3d3065b9616170e1),
        b(0xb9c49459f5147526),
        b(0xbd56acaa58a8be12),
        b(0x3d748fb92d0947e7),
        b(0xbd8b7ce1a1ea8ea5),
        b(0x3d9cddc552bbebeb),
        b(0xbda8c751cc1a5784),
        b(0x3db1dc79b52007b0),
        b(0xbdb60b3d17e7714c),
        b(0x3db7ac1d379afc28),
        b(0xbdb641ca84798564),
    ], // i=88 100.787
    [
        b(0x3fefffffffffffe9),
        b(0xbc55fe91226dd510),
        b(0x3d205ca50205d279),
        b(0xb9c7a281f9edb8e6),
        b(0xbd46e18ec0d42451),
        b(0x3d64fdb051100a15),
        b(0xbd7c66b3f3fe565e),
        b(0x3d8e331281475b54),
        b(0xbd9a42e6965b2b9a),
        b(0x3da3301ef4931960),
        b(0xbda804fcc1524d74),
        b(0x3daa2ef0c13a3daa),
        b(0xbda9028a915f98d3),
    ], // i=89 101.591
    [
        b(0x3feffffffffffff5),
        b(0xbc8238f8ed17d9b3),
        b(0x3d10330f0fd69931),
        b(0x39ba2c00e0c6dcba),
        b(0xbd36e8334c65749d),
        b(0x3d5541d561058477),
        b(0xbd6d1ac042ada69e),
        b(0x3d7f54864c5a530e),
        b(0xbd8b984c73c1d301),
        b(0x3d946ec7009c291f),
        b(0xbd99efc2df737760),
        b(0x3d9cb12ac38f37ca),
        b(0xbd9bd54fcd67b8d4),
    ], // i=90 102.407
    [
        b(0x3feffffffffffffb),
        b(0xbc8efa4d64f59f62),
        b(0x3cffd3de10d6287a),
        b(0xb99e1fdae91c5cfe),
        b(0xbd26c073be0916e6),
        b(0x3d455a8eab9e129a),
        b(0xbd5d94c87c1bc304),
        b(0x3d701db0818bec24),
        b(0xbd7cbfbe4c0ef6ee),
        b(0x3d859179d8c519c4),
        b(0xbd8bc172710440bd),
        b(0x3d8f26a4f726814e),
        b(0xbd8ead889e052555),
    ], // i=91 103.247
    [
        b(0x3feffffffffffffd),
        b(0x3c86be96953fe014),
        b(0x3cef05e82aae2be2),
        b(0xb98070a8237b4337),
        b(0xbd166b44c6d7ddb6),
        b(0x3d35474bd9d072f3),
        b(0xbd4dd1e8c33100cc),
        b(0x3d60711486984913),
        b(0xbd6db2522b66a6ce),
        b(0x3d76919a06329739),
        b(0xbd7d6fe8f87926e8),
        b(0x3d80c1488010ff5c),
        b(0xbd80bf9fa407e9ab),
    ], // i=92 104.083
    [
        b(0x3fefffffffffffff),
        b(0xbc80fecc5ed770de),
        b(0x3cde00e9148a1d52),
        b(0x394f7a503c7a2ad8),
        b(0xbd05eaaa4200e355),
        b(0x3d25088b6566fced),
        b(0xbd3dd0b48e0f634e),
        b(0x3d50a27116d7478e),
        b(0xbd5e6a3e1d5c214f),
        b(0x3d6769249755a4bc),
        b(0xbd6ef16049050b69),
        b(0x3d71dbf2744f66db),
        b(0xbd721c636bd8f5a9),
    ], // i=93 104.933
    [
        b(0x3fefffffffffffff),
        b(0x3c8989c6c5d51227),
        b(0x3ccccaaea71ab110),
        b(0x394152f323a1f3b4),
        b(0xbcf541a2f15eb476),
        b(0x3d149fd53e85cdf3),
        b(0xbd2d9144beee6b4a),
        b(0x3d40b09b02f533a1),
        b(0xbd4ee312fcf48076),
        b(0x3d5812ed2f01f60a),
        b(0xbd601e6391f47ad7),
        b(0x3d62dce8f6b8c896),
        b(0xbd6365d5011db0df),
    ], // i=94 105.705
];
// END GENERATED C_4
