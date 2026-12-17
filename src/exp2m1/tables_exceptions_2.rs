// Correctly-rounded exp2m1 function for binary64 value.
//
// Copyright (c) 2022-2025 Paul Zimmermann, Tom Hubrecht and Claude-Pierre Jeannerod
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
// ExNative translated these tables into Rust from src/binary64/exp2m1/exp2m1.c of CORE-MATH at the revision pinned in flake.nix.

//! The tables of the port of exp2m1/exp2m1.c.

use crate::b;

/// The table `exceptions` of exp2m1/exp2m1.c.
// BEGIN GENERATED EXCEPTIONS_2 from exp2m1/exp2m1.c exceptions (tools/tables)
pub(super) const EXCEPTIONS_2: [[f64; 3]; 46] = [
    [
        b(0x3fc111c072cd8f6e),
        b(0x3fb8ca9045ba3e95),
        b(0x39680f80d8a8722a),
    ],
    [
        b(0x3fc165c1c6243bee),
        b(0x3fb94a6924c0b159),
        b(0x3c5ffffffffffff9),
    ],
    [
        b(0x3fc182f8cb329d34),
        b(0x3fb976ed12501a66),
        b(0xb96b0e5142b2ec14),
    ],
    [
        b(0x3fc1a8801599f756),
        b(0x3fb9b02639918dcd),
        b(0x394736bd9c878fba),
    ],
    [
        b(0x3fc1bb1b31cf8c98),
        b(0x3fb9cc894e900c64),
        b(0x397218cf2d9f3926),
    ],
    [
        b(0x3fc2ba99934336fc),
        b(0x3fbb5379b9a6155c),
        b(0x39568cdeb7f25f81),
    ],
    [
        b(0x3fc2dbe99fec947a),
        b(0x3fbb869aac963d94),
        b(0x39459f0621f5fc6e),
    ],
    [
        b(0x3fc2eecf76d63cd0),
        b(0x3fbba39ff28e3ea0),
        b(0xb94cb1ddc7fbf64e),
    ],
    [
        b(0x3fc45c447c5552dd),
        b(0x3fbdd721415a4a8d),
        b(0xb93e5111c4062fa9),
    ],
    [
        b(0x3fc502f26bc1aa18),
        b(0x3fbed99608511a69),
        b(0xb95603952f77b6d4),
    ],
    [
        b(0x3fc5856bdae2f08f),
        b(0x3fbfa489ed69464f),
        b(0x39793f08a7946826),
    ],
    [
        b(0x3fc5f38bbc1a9944),
        b(0x3fc028230c4e5389),
        b(0x396313458d3f84a2),
    ],
    [
        b(0x3fc691b76c4b3c1b),
        b(0x3fc0a3d166eacab7),
        b(0x3979a98ee8a745ff),
    ],
    [
        b(0x3fc6c4175ea0c6e1),
        b(0x3fc0cb4b9c7701a4),
        b(0x393a6605f3be564e),
    ],
    [
        b(0x3fc6f6544ef96539),
        b(0x3fc0f2b51ddc90e1),
        b(0x39606e9b6d330dae),
    ],
    [
        b(0x3fc7a3ab625d0dc4),
        b(0x3fc17b04242e48fe),
        b(0x39360215b123bdbd),
    ],
    [
        b(0x3fc7d33f0271269b),
        b(0x3fc1a0842d5b11e4),
        b(0xb955c29b4c0046f9),
    ],
    [
        b(0x3fc887678e0de774),
        b(0x3fc22edc495eb728),
        b(0x396e2651db687d79),
    ],
    [
        b(0x3fc8fe3adec251f6),
        b(0x3fc28d0ae0c0ac4f),
        b(0x397e1bce5201668b),
    ],
    [
        b(0x3fc926961243baba),
        b(0x3fc2ad15442773c8),
        b(0x396112edd525e11c),
    ],
    [
        b(0x3fca066bd757bf54),
        b(0x3fc35f4af72a0a25),
        b(0xb9559b2d13ebb9d3),
    ],
    [
        b(0x3fcb00f80708d157),
        b(0x3fc427c60cc0d217),
        b(0x398344b77789552a),
    ],
    [
        b(0x3fcb8ee8dcb0e797),
        b(0x3fc499d2a386003f),
        b(0xb96e5d43d3c21c2a),
    ],
    [
        b(0x3fcc3b0f79893bfc),
        b(0x3fc5249b249243b7),
        b(0x3961a9819f194524),
    ],
    [
        b(0x3fcd5ac74e107b39),
        b(0x3fc60db0007c78ff),
        b(0xb95a936bca36028f),
    ],
    [
        b(0x3fce9532c87abc5b),
        b(0x3fc70e070f8d9706),
        b(0xb950ab97f38bd529),
    ],
    [
        b(0x3fd16383a5fe20d0),
        b(0x3fca867756a9a8fe),
        b(0xb958ac73f07192e6),
    ],
    [
        b(0x3fd2a381dbbc8f07),
        b(0x3fcca1a3ba1db0eb),
        b(0xb967f5a08441b722),
    ],
    [
        b(0x3fd8690e0aabd12c),
        b(0x3fd35e1034d5ec80),
        b(0x396f00a26c16d035),
    ],
    [
        b(0x3fda246f399a957b),
        b(0x3fd4f22bccd234f1),
        b(0x3c7ffffffffffff6),
    ],
    [
        b(0x3fdb808c857723e7),
        b(0x3fd634ce84a0e79d),
        b(0x3c7ffffffffffff4),
    ],
    [
        b(0x3fdbb2446a7b770f),
        b(0x3fd663466e4bb92b),
        b(0xb95a00681268d32c),
    ],
    [
        b(0x3fdc14d1ce57d7eb),
        b(0x3fd6bfacbdf4334e),
        b(0x3971cfc31c20bd19),
    ],
    [
        b(0x3fdf8432a3c6c453),
        b(0x3fda096f253eca4b),
        b(0x39556c0f7fb6fa16),
    ],
    [
        b(0x3fe16a76ec41b516),
        b(0x3fdd541a1690b18e),
        b(0x39608b48f6466755),
    ],
    [
        b(0x3fe1e5f48d8ba05a),
        b(0x3fde4f0e78affdcd),
        b(0x3c7ffffffffffffe),
    ],
    [
        b(0x3fe4a63ff1d53f53),
        b(0x3fe20cc3b425aa51),
        b(0x396636be28bf2c88),
    ],
    [
        b(0x3fed906bc1caeb3d),
        b(0x3fecb5f21a856e8d),
        b(0x397c737d097094f7),
    ],
    [
        b(0x3ff25dd9eedac79a),
        b(0x3ff37473fe51c7d4),
        b(0xb95cb1ddc7fbf64e),
    ],
    [
        b(0x3ff61a4382aaf44b),
        b(0x3ff9af081a6af640),
        b(0x397f00a26c16d035),
    ],
    [
        b(0x3ff8b53b7620da8b),
        b(0x3ffeaa0d0b4858c7),
        b(0x39708b48f6466755),
    ],
    [
        b(0x40012eecf76d63cd),
        b(0x400b7473fe51c7d4),
        b(0xb96cb1ddc7fbf64e),
    ],
    [
        b(0x40092eecf76d63cd),
        b(0x401f7473fe51c7d4),
        b(0xb97cb1ddc7fbf64e),
    ],
    [
        b(0x404ffef3f31766b7),
        b(0x43efd1ae8d0e6abd),
        b(0xbd55ea4d3ad23cce),
    ],
    [
        b(0x405586b62dc1e8c2),
        b(0x455134d37339fe93),
        b(0xbeb1295610d3deff),
    ],
    [
        b(0x4056f33cdaf56d60),
        b(0x45abde76c2db52fb),
        b(0x3f0564254439c8a9),
    ],
];
// END GENERATED EXCEPTIONS_2
