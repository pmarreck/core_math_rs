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

/// The table `T` of acospi/acospi.c.
// BEGIN GENERATED T_7 from acospi/acospi.c T (tools/tables)
pub(super) const T_7: [[f64; 8]; 16] = [
    [
        b(0x3ff6be40567cbc8b),
        b(0xbfbf03c68101d418),
        b(0x3f9caeffe53529e0),
        b(0xbf819280afb10e73),
        b(0x3f68a24cfc32e37f),
        b(0xbf52b09a8a98a8d4),
        b(0x3fee0fffffff7195),
        b(0x0000000000000000),
    ], // i=240 69.163
    [
        b(0x3ff6bc508cad8c84),
        b(0xbfbef57594ec74e8),
        b(0x3f9c94b6923e919e),
        b(0xbf8179f5ae3b3467),
        b(0x3f6873cb49a058af),
        b(0xbf52840988971172),
        b(0x3fee2fffffffe1d7),
        b(0x0000000000000000),
    ], // i=241 67.258
    [
        b(0x3ff6ba61a784300f),
        b(0xbfbee731c4526d7a),
        b(0x3f9c7a91ed050647),
        b(0xbf816198f6f4a30a),
        b(0x3f6845b860cef905),
        b(0xbf5257f8ed783e0c),
        b(0x3fee4fffffffe605),
        b(0x0000000000000000),
    ], // i=242 67.616
    [
        b(0x3ff6b873a62f7b52),
        b(0xbfbed8fafcedfd4f),
        b(0x3f9c6091b06bb024),
        b(0xbf81496a1bb335b5),
        b(0x3f68181302adce42),
        b(0xbf522c670778b71c),
        b(0x3fee6fffffffe98f),
        b(0x0000000000000000),
    ], // i=243 68.171
    [
        b(0x3ff6b68687df638f),
        b(0xbfbecad12c9bb975),
        b(0x3f9c46b597f9ec6e),
        b(0xbf813168af8974b9),
        b(0x3f67ead9f49835eb),
        b(0xbf5201522b5672af),
        b(0x3fee900000007c9e),
        b(0x0000000000000000),
    ], // i=244 72.216
    [
        b(0x3ff6b49a4bc4fb60),
        b(0xbfbebcb4415a2f0c),
        b(0x3f9c2cfd5fd96014),
        b(0xbf81199446c255f4),
        b(0x3f67be0c0028a30f),
        b(0xbf51d6b8b470eb93),
        b(0x3feeb00000026f7c),
        b(0x0000000000000000),
    ], // i=245 68.179
    [
        b(0x3ff6b2aef112d00e),
        b(0xbfbeaea4294c4d8a),
        b(0x3f9c1368c4d91cc1),
        b(0xbf8101ec76e1b770),
        b(0x3f6791a7f2f3835e),
        b(0xbf51ac990460631f),
        b(0x3feed00000009a30),
        b(0x0000000000000000),
    ], // i=246 69.91
    [
        b(0x3ff6b0c476fbe603),
        b(0xbfbea0a0d2b1b796),
        b(0x3f9bf9f7845e6a74),
        b(0xbf80ea70d693e964),
        b(0x3f6765ac9e3dffd1),
        b(0xbf5182f182c24270),
        b(0x3feef00000009eb2),
        b(0x0000000000000000),
    ], // i=247 69.004
    [
        b(0x3ff6aedadcb4d608),
        b(0xbfbe92aa2beeaea9),
        b(0x3f9be0a95c71fc7a),
        b(0xbf80d320fdb78e7d),
        b(0x3f673a18d7c2fff8),
        b(0xbf5159c09dd51ced),
        b(0x3fef1000000035e2),
        b(0x0000000000000000),
    ], // i=248 68.261
    [
        b(0x3ff6acf221732c71),
        b(0xbfbe84c023873904),
        b(0x3f9bc77e0bb5eb3d),
        b(0xbf80bbfc85520676),
        b(0x3f670eeb78ead8ad),
        b(0xbf513104c96b09cc),
        b(0x3fef2fffffff84fb),
        b(0x0000000000000000),
    ], // i=249 68.02
    [
        b(0x3ff6ab0a446d8578),
        b(0xbfbe76e2a81fb3cf),
        b(0x3f9bae75516591d6),
        b(0xbf80a503078d0a00),
        b(0x3f66e4235ef1b0f1),
        b(0xbf5108bc7f6b7ce9),
        b(0x3fef4fffffff243d),
        b(0x0000000000000000),
    ], // i=250 68.024
    [
        b(0x3ff6a92344db8424),
        b(0xbfbe6911a87c53d3),
        b(0x3f9b958eed537f21),
        b(0xbf808e341fb28929),
        b(0x3f66b9bf6aaea580),
        b(0xbf50e0e63fb4c524),
        b(0x3fef70000000970a),
        b(0x0000000000000000),
    ], // i=251 68.899
    [
        b(0x3ff6a73d21f61d80),
        b(0xbfbe5b4d13830a31),
        b(0x3f9b7cca9febb7c7),
        b(0xbf80778f6a2c8577),
        b(0x3f668fbe8132a293),
        b(0xbf50b9808f9b60c4),
        b(0x3fef900000013790),
        b(0x0000000000000000),
    ], // i=252 68.528
    [
        b(0x3ff6a557daf74927),
        b(0xbfbe4d94d8390583),
        b(0x3f9b64282a2e11b8),
        b(0xbf806114847db6b8),
        b(0x3f66661f8a9de40f),
        b(0xbf509289fa315b09),
        b(0x3fefafffffff4a35),
        b(0x0000000000000000),
    ], // i=253 71.829
    [
        b(0x3ff6a3736f19a9c5),
        b(0xbfbe3fe8e5bfff7f),
        b(0x3f9b4ba74da84296),
        b(0xbf804ac30d39fd77),
        b(0x3f663ce173306a02),
        b(0xbf506c01103127f8),
        b(0x3fefcfffffffa751),
        b(0x0000000000000000),
    ], // i=254 70.154
    [
        b(0x3ff6a18fde8aede9),
        b(0xbfbe32493228aa7e),
        b(0x3f9b3347d8a64a17),
        b(0xbf80349aaf167477),
        b(0x3f6614033ed086e9),
        b(0xbf5045e47a89e4c0),
        b(0x3fefefffeffffb0f),
        b(0x0000000000000000),
    ], // i=255 69.757
];
// END GENERATED T_7
