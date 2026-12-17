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

//! The coefficients of the leading terms of the accurate path (branch 160).

use crate::b;

/// The coefficients of the leading terms of the accurate path (branch 160).
// BEGIN GENERATED CH_160 from tgamma/tgamma.c ch (tools/tables)
pub(super) const CH_160: [f64; 14] = [
    b(0x3ff0079000000000),
    b(0x4004569000000000),
    b(0x4009cfb000000000),
    b(0x4005d7e800000000),
    b(0x3ffbbc2000000000),
    b(0x3fec2de000000000),
    b(0x3fd7dd4000000000),
    b(0x3fc1540000000000),
    b(0x3fa6060000000000),
    b(0x3f88e00000000000),
    b(0x3f69600000000000),
    b(0x3f47800000000000),
    b(0x3f24000000000000),
    b(0x3f00000000000000),
];
// END GENERATED CH_160

/// The double-double coefficients of the trailing terms of the accurate path (branch 160).
// BEGIN GENERATED CL_160 from tgamma/tgamma.c cl (tools/tables)
pub(super) const CL_160: [[f64; 2]; 34] = [
    [b(0xbe835efdada260f0), b(0xbb28f77d4b23a815)],
    [b(0x3ed7df9be2dd4bfe), b(0xbb757dcebb38b14a)],
    [b(0xbedf2ea2f115251d), b(0x3b75db7a1637f6f9)],
    [b(0xbedba2ee68beb692), b(0xbb6379a1eea94b56)],
    [b(0xbec453a3cbf93b46), b(0xbb5caedf955a404f)],
    [b(0xbed0705e77cba500), b(0x3b77c27c7f017abb)],
    [b(0x3ec85047ccb18f1e), b(0x3b648c618ef405c2)],
    [b(0xbed7af537fc58007), b(0xbb4b513687e96fb8)],
    [b(0xbec6b0d2669b1e53), b(0x3b6818f0e8415250)],
    [b(0x3ed3ffea7715e965), b(0x3b76db8e88404f0a)],
    [b(0xbedf63410ae5ac04), b(0x3b5e58afac170173)],
    [b(0xbec5d6da3bdb1b14), b(0xbb33b475b11ba7a4)],
    [b(0xbeb22c3a134bb9e5), b(0xbb2fac524517c258)],
    [b(0xbeacd01e4fcf1000), b(0xbb393b7c28c25e10)],
    [b(0x3ed69e4ebf3e520a), b(0x3b6c8120c75b1cd4)],
    [b(0x3eaeb6d0cfb27c49), b(0xbb41ecce3a7c4930)],
    [b(0x3e838e164032e836), b(0xbb2962783da9a188)],
    [b(0x3e5770fa90c60f7a), b(0x3af5d7127e890bc4)],
    [b(0x3e2a8b8bd80a645d), b(0xbac74eeaf30435a1)],
    [b(0x3dfc7c03bc5e8d14), b(0x3a92c25a03df992a)],
    [b(0x3dcd0b4225377931), b(0x3a3ddb1297fb3cc9)],
    [b(0x3d9c35fd7323a155), b(0x3a3d4774c8e26f90)],
    [b(0x3d6a298bcbc155fa), b(0xba0650026f575bee)],
    [b(0x3d373684debaa9f6), b(0x39d58d03f212eaec)],
    [b(0x3d03be174b363d46), b(0x3988a28d3d4b2148)],
    [b(0x3cd01f81326f4e6b), b(0xb9591908a55064f3)],
    [b(0x3c9953cbad515517), b(0xb92420ffc1db04c7)],
    [b(0x3c632925a5ea9c65), b(0xb909e94d39e65107)],
    [b(0x3c2bf668201467f3), b(0x38c56890ec45063c)],
    [b(0x3bf3b3c32c75d257), b(0x389dfaa5f59e084e)],
    [b(0x3bbad258392d239d), b(0x385cb0d9ef739c01)],
    [b(0x3b81c4de9410ecad), b(0x3826792403d59171)],
    [b(0x3b47ae04b02dd534), b(0x37e93a2496f85817)],
    [b(0x3b0acbc408b92b88), b(0x37a7ad0987f2e913)],
];
// END GENERATED CL_160

/// The coefficients of the leading terms of the accurate path (branch 128).
// BEGIN GENERATED CH_128 from tgamma/tgamma.c ch (tools/tables)
pub(super) const CH_128: [f64; 14] = [
    b(0x3fe9496000000000),
    b(0x3ffeac5000000000),
    b(0x40029c0800000000),
    b(0x3ffe1e3000000000),
    b(0x3ff248f000000000),
    b(0x3fe1c46000000000),
    b(0x3fccc88000000000),
    b(0x3fb3fe0000000000),
    b(0x3f984c0000000000),
    b(0x3f7a400000000000),
    b(0x3f59800000000000),
    b(0x3f37000000000000),
    b(0x3f14000000000000),
    b(0x3ef0000000000000),
];
// END GENERATED CH_128

/// The double-double coefficients of the trailing terms of the accurate path (branch 128).
// BEGIN GENERATED CL_128 from tgamma/tgamma.c cl (tools/tables)
pub(super) const CL_128: [[f64; 2]; 33] = [
    [b(0x3ed8e707e9176d4e), b(0x3b718eb4b2587c6b)],
    [b(0x3eac647adb963f23), b(0xbb4b26e8986d3017)],
    [b(0x3ed6886696cb9659), b(0xbb7697ce1c89986f)],
    [b(0x3ed16285b78f812a), b(0xbb38ee808b24a62b)],
    [b(0xbed68335ce0107ea), b(0xbb77e002876bc274)],
    [b(0x3ec9cb055b4f8942), b(0x3b6c94d03e5eb637)],
    [b(0xbea4c6bf6842f51d), b(0xbb23e43b6edbaaca)],
    [b(0xbedc7106a068341f), b(0x3b7195285bab5ec2)],
    [b(0x3edf5998fe3d915f), b(0xbb65948c0e9510eb)],
    [b(0x3ed97b0180d0c5f5), b(0xbb611410994a517a)],
    [b(0x3ed2a21a8d31c72b), b(0xbb619ad99344e42d)],
    [b(0xbed76ac336149616), b(0xbb7e86bde11a9a81)],
    [b(0xbeda15f563f0b167), b(0x3b636b11fc19411c)],
    [b(0xbec1deb5989b9a30), b(0xbb6bfdc7707da2ea)],
    [b(0x3ec32a52525f4863), b(0x3b3f85b217b7d774)],
    [b(0x3e98e93c045c1cf8), b(0x3b29cad2ac270a72)],
    [b(0x3e6e5d8b386f2d64), b(0xbae820c77564cd71)],
    [b(0x3e416c8506f985d5), b(0x3aee7e180d6fac2a)],
    [b(0x3e12e41d5e5f0a4b), b(0x3ab360871c61556e)],
    [b(0x3de368f32a797fba), b(0xba687cc8925213b6)],
    [b(0x3db2f3b3045158f1), b(0xba5b42574ac644aa)],
    [b(0x3d81a10f6a02627a), b(0xb9c5e6cc913c895b)],
    [b(0x3d4f5100472f2101), b(0x39de485e076a616b)],
    [b(0x3d1a9d3f94b0e784), b(0x39b0e407c106b58e)],
    [b(0x3ce5aeb873725533), b(0x398482c0d148c26b)],
    [b(0x3cb0f69e30b483c5), b(0x395674f383d8090c)],
    [b(0x3c79879f300bf8a1), b(0xb8e19ca77e2fe1e5)],
    [b(0x3c42816bf4968093), b(0xb8ec16acd78f35e5)],
    [b(0x3c09dffd9c4fa0d7), b(0xb89b4280170f91a4)],
    [b(0x3bd1751481bc6761), b(0xb86d0b5cdc9e8b59)],
    [b(0x3b96e40af3edb3b8), b(0x3813da803a35bf4c)],
    [b(0x3b5e1e8285879a4d), b(0xb7ee0ba5a096ee05)],
    [b(0x3b20ec77abc3346a), b(0xb7cac5f2c2aa6632)],
];
// END GENERATED CL_128

/// The coefficients of the leading terms of the accurate path (branch 96).
// BEGIN GENERATED CH_96 from tgamma/tgamma.c ch (tools/tables)
pub(super) const CH_96: [f64; 13] = [
    b(0x3fef9ee000000000),
    b(0x40020a8000000000),
    b(0x400498c000000000),
    b(0x3fff5e4000000000),
    b(0x3ff1ec7000000000),
    b(0x3fe0650000000000),
    b(0x3fc9018000000000),
    b(0x3fb05a0000000000),
    b(0x3f92b80000000000),
    b(0x3f73100000000000),
    b(0x3f51800000000000),
    b(0x3f2e000000000000),
    b(0x3f08000000000000),
];
// END GENERATED CH_96

/// The double-double coefficients of the trailing terms of the accurate path (branch 96).
// BEGIN GENERATED CL_96 from tgamma/tgamma.c cl (tools/tables)
pub(super) const CL_96: [[f64; 2]; 32] = [
    [b(0x3ecc78cd57b8f02e), b(0xbb58c6c3dfa6aafe)],
    [b(0xbea141e76cd562bb), b(0xbb37a6effaf310ff)],
    [b(0xbe8b3bfffd9645f9), b(0x3b1d0be736d9ea75)],
    [b(0xbec74a101cbcea97), b(0xbb6bd3aa654f0d59)],
    [b(0x3ed1f7115750e069), b(0xbb595d25b304262a)],
    [b(0x3e8b91c47e155385), b(0xbb28e4d746fd0075)],
    [b(0xbecbb86f8f5c65c2), b(0x3b6381bdbd4c1c5b)],
    [b(0x3edcd0650618cb0a), b(0x3b79688706a3db21)],
    [b(0x3edaa7f4480b06b5), b(0xbb76db50a59f90bb)],
    [b(0x3eb7268062231b9b), b(0xbb53fb68176b596f)],
    [b(0xbeb04f22e54f0afb), b(0x3b4e02ebcb9e86e2)],
    [b(0xbedacd49a07fb2b5), b(0xbb6309feee83299b)],
    [b(0xbecb201681361e3c), b(0xbb1159c15b7d4d21)],
    [b(0x3edf8279d8aa1d7b), b(0xbb698f1053b36c68)],
    [b(0x3eb4ad47fe92e846), b(0x3b19c7afd69fcdc2)],
    [b(0x3e8956f032ef399e), b(0xbb2a69375bda764d)],
    [b(0x3e5d2072b342925a), b(0xbacf392ab37bca41)],
    [b(0x3e2f868142b56aa9), b(0xbacb6cee9e438fbf)],
    [b(0x3e001ede1370ca43), b(0x3aaffd62a5b184f4)],
    [b(0x3dcf409c99b792a5), b(0xba6f2131330468a5)],
    [b(0x3d9ccaefeaee2271), b(0x3a2c8f2629b8d1f6)],
    [b(0x3d694676dbf25420), b(0xba093363fe2f6303)],
    [b(0x3d35305612768bb2), b(0x39b1a5310aba4ab9)],
    [b(0x3d00ffa5b925ce6f), b(0xb9a37b6a905b0ef1)],
    [b(0x3cca2656e8fad62d), b(0xb963a327c3656cff)],
    [b(0x3c93516bc8a6740d), b(0x392414cf70cf8d99)],
    [b(0x3c5b7514d20d05f2), b(0xb8f716a9bf7fc4df)],
    [b(0x3c22cc1700d2e504), b(0xb8b48bce98e6490b)],
    [b(0x3be8cfd88b5e7cf7), b(0xb884a7ab42096b4f)],
    [b(0x3bafc50fc5a359f9), b(0x384813d73fa7c688)],
    [b(0x3b74595e9eb5cd68), b(0x37e0cbcc598f3247)],
    [b(0x3b367509ddcf771e), b(0x37c2afe131ae173d)],
];
// END GENERATED CL_96
