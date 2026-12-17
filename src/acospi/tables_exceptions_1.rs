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

/// The table `exceptions` of acospi/acospi.c.
// BEGIN GENERATED EXCEPTIONS_1 from acospi/acospi.c exceptions (tools/tables)
pub(super) const EXCEPTIONS_1: [[f64; 2]; 60] = [
    [b(0xbfcac26cc49b0264), b(0x3fe22530cb92c8f1)],
    [b(0xbfaf8374b05d52b2), b(0x3fe0a09933a4589a)],
    [b(0xbfa7b9482807fe3c), b(0x3fe078de0c9ad10c)],
    [b(0xbf9df5c9cfec76e3), b(0x3fe04c4dbe40b566)],
    [b(0xbf8d8a6b018a513d), b(0x3fe0259d1a82f985)],
    [b(0xbf6f0a606701a3e5), b(0x3fe009e16a90fcbe)],
    [b(0xbf5f7b97997721ef), b(0x3fe00502b98793ed)],
    [b(0xbf51c68c1ab0ea57), b(0x3fe002d43e032ad6)],
    [b(0xbf459ec5d1d2e860), b(0x3fe001b87178f037)],
    [b(0xbf32878e662f31bc), b(0x3fe000bcbd77c281)],
    [b(0xbf183d790f27f3e5), b(0x3fe0003dba1b6271)],
    [b(0xbf0dd61dedc265f5), b(0x3fe00025fd270a53)],
    [b(0xbf029320aa46f06e), b(0x3fe00017a66a9fb7)],
    [b(0xbee99bc3ca2a2700), b(0x3fe0000826c3c68f)],
    [b(0xbec8ec2e3d383d64), b(0x3fe00001fbb7f8ea)],
    [b(0xbec7679a41f39c67), b(0x3fe00001dccbecdc)],
    [b(0xbeb427b32daed80d), b(0x3fe00000cd4c4593)],
    [b(0xbea2a4da90d1ca60), b(0x3fe000005ef3f1d5)],
    [b(0xbe9c0149992fc291), b(0x3fe00000475070d1)],
    [b(0xbe8783beb73b1516), b(0x3fe000001df093ce)],
    [b(0xbe85b9604ff5f529), b(0x3fe000001ba8f6d1)],
    [b(0xbe83a21ab6af61a5), b(0x3fe0000018ff6f50)],
    [b(0xbe671732d4eb3dea), b(0x3fe00000075997cb)],
    [b(0xbe3c68b45cd67cb4), b(0x3fe0000001215f29)],
    [b(0xbe2dbbf2a5ec6647), b(0x3fe0000000976f55)],
    [b(0xbe1d0e597b6ba3b6), b(0x3fe000000049fd9a)],
    [b(0xbe010c87354e03c8), b(0x3fe000000015b517)],
    [b(0xbdfc277920f3fbad), b(0x3fe000000011ec6b)],
    [b(0xbdf74c46decf3374), b(0x3fe00000000ed4fa)],
    [b(0xbdb65a1dd290660f), b(0x3fe000000000e3ad)],
    [b(0xbd9635e3d74befca), b(0x3fe000000000388f)],
    [b(0xbd8635e3d74befca), b(0x3fe0000000001c47)],
    [b(0xbd76c6cbc45dc8de), b(0x3fe0000000000e80)],
    [b(0xbd75a4fbea3a16b6), b(0x3fe0000000000dc7)],
    [b(0xbd66c6cbc45dc8de), b(0x3fe0000000000740)],
    [b(0xbd56c6cbc45dc8de), b(0x3fe00000000003a0)],
    [b(0xbd46c6cbc45dc8de), b(0x3fe00000000001d0)],
    [b(0xbd36c6cbc45dc8de), b(0x3fe00000000000e8)],
    [b(0xbd26c6cbc45dc8de), b(0x3fe0000000000074)],
    [b(0xbd16c6cbc45dc8de), b(0x3fe000000000003a)],
    [b(0xbd06c6cbc45dc8de), b(0x3fe000000000001d)],
    [b(0xbcc921fb54442d18), b(0x3fe0000000000002)],
    [b(0xbcc2d97c7f3321d2), b(0x3fe0000000000001)],
    [b(0xbcb921fb54442d18), b(0x3fe0000000000001)],
    [b(0xbca921fb54442d18), b(0x3fe0000000000000)],
    [b(0x0000000000000000), b(0x3fe0000000000000)],
    [b(0x3c9921fb54442d19), b(0x3fdfffffffffffff)],
    [b(0x3ce3a28c59d5433b), b(0x3fdffffffffffff3)],
    [b(0x3ce6c6cbc45dc8de), b(0x3fdffffffffffff1)],
    [b(0x3cf3a28c59d5433b), b(0x3fdfffffffffffe7)],
    [b(0x3cf6c6cbc45dc8de), b(0x3fdfffffffffffe3)],
    [b(0x3d06c6cbc45dc8de), b(0x3fdfffffffffffc6)],
    [b(0x3d16c6cbc45dc8de), b(0x3fdfffffffffff8c)],
    [b(0x3d221cfda23b2280), b(0x3fdfffffffffff47)],
    [b(0x3d26c6cbc45dc8de), b(0x3fdfffffffffff18)],
    [b(0x3d36c6cbc45dc8de), b(0x3fdffffffffffe30)],
    [b(0x3d46c6cbc45dc8de), b(0x3fdffffffffffc60)],
    [b(0x3d4b4e0b2cec917e), b(0x3fdffffffffffba7)],
    [b(0x3d56c6cbc45dc8de), b(0x3fdffffffffff8c0)],
    [b(0x3d590a6b78a52d2e), b(0x3fdffffffffff807)],
];
// END GENERATED EXCEPTIONS_1
