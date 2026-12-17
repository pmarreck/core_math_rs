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
// BEGIN GENERATED EXCEPTIONS_2 from acospi/acospi.c exceptions (tools/tables)
pub(super) const EXCEPTIONS_2: [[f64; 2]; 54] = [
    [b(0x3d66c6cbc45dc8de), b(0x3fdffffffffff180)],
    [b(0x3d76c6cbc45dc8de), b(0x3fdfffffffffe300)],
    [b(0x3d867e57cdd4dc54), b(0x3fdfffffffffc6b8)],
    [b(0x3d967e57cdd4dc54), b(0x3fdfffffffff8d71)],
    [b(0x3da0dec1da5fa53f), b(0x3fdfffffffff5429)],
    [b(0x3db93c05c9ed3cbc), b(0x3fdffffffffdfded)],
    [b(0x3dc39c6fd67805a7), b(0x3fdffffffffce0f9)],
    [b(0x3dca9adcc7f96cf0), b(0x3fdffffffffbc405)],
    [b(0x3dd39c6fd67805a7), b(0x3fdffffffff9c1f2)],
    [b(0x3dd44bdb557e1dc1), b(0x3fdffffffff98a1b)],
    [b(0x3ddbf9b3c6059d24), b(0x3fdffffffff7185c)],
    [b(0x3ddca91f450bb53e), b(0x3fdffffffff6e085)],
    [b(0x3df57bfc3f20ac4f), b(0x3fdfffffffe4a533)],
    [b(0x3df74c46decf3374), b(0x3fdfffffffe2560c)],
    [b(0x3e010c87354e03c8), b(0x3fdfffffffd495d2)],
    [b(0x3e07ff87542efc93), b(0x3fdfffffffc2e3a2)],
    [b(0x3e2b09687e430521), b(0x3fdffffffeec9b1d)],
    [b(0x3e2dbbf2a5ec6647), b(0x3fdffffffed12156)],
    [b(0x3e3cc4070a3023a7), b(0x3fdffffffdb5fd43)],
    [b(0x3e48d69f36b1cce6), b(0x3fdffffffc0bfe6f)],
    [b(0x3e4bdbf63f170fe0), b(0x3fdffffffb90e9bb)],
    [b(0x3e5ac57910d7e867), b(0x3fdffffff77a78c9)],
    [b(0x3e671732d4eb3dea), b(0x3fdffffff14cd06a)],
    [b(0x3e724e3786d7459a), b(0x3fdfffffe8b152c5)],
    [b(0x3e894ee8417af86e), b(0x3fdfffffbf8d9921)],
    [b(0x3ea2a4da90d1ca60), b(0x3fdfffff42181c56)],
    [b(0x3ea769cbdfa9e1d8), b(0x3fdfffff1183b0ff)],
    [b(0x3eb427b32daed80d), b(0x3fdffffe656774da)],
    [b(0x3eb73e9e2254c98f), b(0x3fdffffe267702ed)],
    [b(0x3ec8ec2e3d383d64), b(0x3fdffffc08900e2c)],
    [b(0x3ed2226500110692), b(0x3fdffffa3a47a927)],
    [b(0x3ed4c2c402a28e67), b(0x3fdffff96441ee89)],
    [b(0x3ee59abdcf048a9b), b(0x3fdffff23f0548e1)],
    [b(0x3ef5ef5605b74f70), b(0x3fdfffe41255058b)],
    [b(0x3ef969df9fda1b90), b(0x3fdfffdfa476ec5c)],
    [b(0x3f029320aa46f06e), b(0x3fdfffd0b32ac091)],
    [b(0x3f06638f8a2185cb), b(0x3fdfffc6fcb3553b)],
    [b(0x3f0dd61dedc265f5), b(0x3fdfffb405b1eb59)],
    [b(0x3f141c4a3005149f), b(0x3fdfff9993f9b0cf)],
    [b(0x3f217485bab7607b), b(0x3fdfff4e34013127)],
    [b(0x3f2a0ea629bbf420), b(0x3fdffef69553769e)],
    [b(0x3f32878e662f31bc), b(0x3fdffe8685107afe)],
    [b(0x3f3cf88e9268bdcf), b(0x3fdffdb1cf235d97)],
    [b(0x3f60d0c56d741955), b(0x3fdff54b7ee08148)],
    [b(0x3f6f0a606701a3e5), b(0x3fdfec3d2ade0684)],
    [b(0x3f7730786d8eea35), b(0x3fdfe27969253c05)],
    [b(0x3f7bfa7fc1b1e67c), b(0x3fdfdc605a201b7b)],
    [b(0x3f8271adcddb2534), b(0x3fdfd1082e4a2bcd)],
    [b(0x3f91f6bbb1fac712), b(0x3fdfa481a48acace)],
    [b(0x3f920588554d6e24), b(0x3fdfa43642302402)],
    [b(0x3f95fa453f6bb40e), b(0x3fdf900f7075f3f5)],
    [b(0x3fb69a68ac73eaa2), b(0x3fde32ee8bcc5f06)],
    [b(0x3fcda83e335e379a), b(0x3fdb3c936985f665)],
    [b(0x3fdf608aa4e62781), b(0x3fd58fc14707d797)],
];
// END GENERATED EXCEPTIONS_2
