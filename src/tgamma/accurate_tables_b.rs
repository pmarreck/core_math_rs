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

//! The coefficients of the leading terms of the accurate path (branch 64).

use crate::b;

/// The coefficients of the leading terms of the accurate path (branch 64).
// BEGIN GENERATED CH_64 from tgamma/tgamma.c ch (tools/tables)
pub(super) const CH_64: [f64; 13] = [
    b(0x3fefd48000000000),
    b(0x40008c2000000000),
    b(0x4001386000000000),
    b(0x3ff7ea5000000000),
    b(0x3fe8eea000000000),
    b(0x3fd4d00000000000),
    b(0x3fbcfb0000000000),
    b(0x3fa1500000000000),
    b(0x3f82200000000000),
    b(0x3f60e00000000000),
    b(0x3f3c000000000000),
    b(0x3f14000000000000),
    b(0x3ef0000000000000),
];
// END GENERATED CH_64

/// The double-double coefficients of the trailing terms of the accurate path (branch 64).
// BEGIN GENERATED CL_64 from tgamma/tgamma.c cl (tools/tables)
pub(super) const CL_64: [[f64; 2]; 32] = [
    [b(0x3ed5707d010a8f9e), b(0x3b31cd385e4fc0f9)],
    [b(0xbed58b73a5631c60), b(0x3b61d3603c734ffd)],
    [b(0xbed3140a3ad6ae57), b(0xbb6da8e7c85d715e)],
    [b(0x3eb6b0c5338e5384), b(0x3b5efc2c921fa207)],
    [b(0x3ed824ecd8850473), b(0xbb7509b36bf6318f)],
    [b(0xbe939fae2bb0a7b8), b(0xbb25c1a0cae8774e)],
    [b(0x3ec76aadfd438322), b(0x3b6045572bdbb76c)],
    [b(0xbecf99e20df21f82), b(0xbb6e66544233f3bd)],
    [b(0xbede66db8450df87), b(0xbb7899ca09ee0617)],
    [b(0xbec36a70e91aaa64), b(0xbb695f52cb796fc7)],
    [b(0x3ed0e5fa77b36437), b(0x3b7dc1d5188b6ee8)],
    [b(0x3ed8f82eddfdf12d), b(0x3b1f96b0393cd92e)],
    [b(0xbead2517c38f4223), b(0x3b3ef82090bb6937)],
    [b(0x3ec383219e9f6c6d), b(0xbb6d5f4e489d4b4c)],
    [b(0x3e9772f83f07674a), b(0xbb31078add968846)],
    [b(0x3e6a52d1ce181a4c), b(0xbb05cfd72cddd6f6)],
    [b(0x3e3bb9f07f338f7a), b(0x3adf815d2263f4a0)],
    [b(0x3e0b8236b99402e9), b(0x3aa6ad738311aa1c)],
    [b(0x3dd9cc29e9133bec), b(0xba7fb04c2e039096)],
    [b(0x3da6f02b67c4c01a), b(0x3a396ee3d672ff9c)],
    [b(0x3d7364416a73a182), b(0xba1c471b8d12f423)],
    [b(0x3d3f402cfa1d2176), b(0xb9d09eb27385e9c1)],
    [b(0x3d080e4505fae2a2), b(0xb9a89b3ab7c8cfc8)],
    [b(0x3cd1b9ee5ece1b68), b(0xb9634f81a87fae7e)],
    [b(0x3c990e43d92e9cb4), b(0x39354bb8ddddd531)],
    [b(0x3c61034e7e674987), b(0xb90027786f083934)],
    [b(0x3c263b88b2da3df3), b(0x38b50e6876f58749)],
    [b(0x3bebff6e7ec38ee2), b(0x388d26042ee70922)],
    [b(0x3bb100e634de8248), b(0xb85742620952ba9a)],
    [b(0x3b74046bb4643d14), b(0x377f7bc9779b9709)],
    [b(0x3b377deb8521aacf), b(0x37d8523ae2540fa8)],
    [b(0x3af82bcd04f34df6), b(0x3799c7c0c516c99f)],
];
// END GENERATED CL_64

/// The coefficients of the leading terms of the accurate path (branch 32).
// BEGIN GENERATED CH_32 from tgamma/tgamma.c ch (tools/tables)
pub(super) const CH_32: [f64; 12] = [
    b(0x3ff1d8e000000000),
    b(0x3ffeed6000000000),
    b(0x3ffaddd000000000),
    b(0x3fef32c000000000),
    b(0x3fdb3d4000000000),
    b(0x3fc3130000000000),
    b(0x3fa6500000000000),
    b(0x3f86700000000000),
    b(0x3f63c00000000000),
    b(0x3f3f000000000000),
    b(0x3f18000000000000),
    b(0x3ef0000000000000),
];
// END GENERATED CH_32

/// The double-double coefficients of the trailing terms of the accurate path (branch 32).
// BEGIN GENERATED CL_32 from tgamma/tgamma.c cl (tools/tables)
pub(super) const CL_32: [[f64; 2]; 30] = [
    [b(0x3ed08788e5afe5de), b(0x3b53ee3cd2a75802)],
    [b(0x3ea858860fe7bccb), b(0x3b20ceddfcb3586c)],
    [b(0xbe8e32f925f74881), b(0xbb2c8be268af7c68)],
    [b(0xbed9a65ca00dc604), b(0x3b73664b3fa1f36e)],
    [b(0x3ebc5c11cd8da405), b(0xbb5e2437a70d9247)],
    [b(0xbed7d49b382dc165), b(0x3b769f02bb1656e9)],
    [b(0x3ec14365c1b9a8dc), b(0xbb564190c0310f4e)],
    [b(0xbed264ca62f5b521), b(0xbb7d054f7489b23d)],
    [b(0x3ec72e83cdc675dc), b(0x3b689c0b0a3674dc)],
    [b(0x3eaf355500214418), b(0x3b2303e6a2bb42aa)],
    [b(0xbedfe131bca3fe2e), b(0x3b036c088eef6972)],
    [b(0xbebcae961f5880f4), b(0xbb59b584ebcee700)],
    [b(0x3ec0da3a3b8dd7b6), b(0x3b6de0818c1103d1)],
    [b(0x3e927e24b54f5efc), b(0x3b3c16bcb66079d6)],
    [b(0x3e62e24b46ea5b9c), b(0x3af6ae734aab6297)],
    [b(0x3e320948894ade9e), b(0xbadce21f3b3e69d3)],
    [b(0x3e002f1573b1894f), b(0xbaa2885bf7979555)],
    [b(0x3dcb6453cc9db81c), b(0x3a5b885dc6a6e672)],
    [b(0x3d95f01b66699e4f), b(0xba386d1947a5527d)],
    [b(0x3d60adc466fcfcc4), b(0x3a010184dbc0aa14)],
    [b(0x3d28240d0955089f), b(0xb9c3e1359fb3cb01)],
    [b(0x3cf0abe8782bcb76), b(0x396898bdd66d4264)],
    [b(0x3cb605c88eb0b0e2), b(0x394d367940f1eaf7)],
    [b(0x3c7be13c09b8cb35), b(0x391b0d6934f0969d)],
    [b(0x3c40f1bb7e179b3b), b(0xb8e4758d0f583b01)],
    [b(0x3c03cf0d7e4564b9), b(0xb89ab7dacbe5a77c)],
    [b(0x3bc64cd2b355bd94), b(0x3853300f36dbdb1b)],
    [b(0x3b88440addcd6f88), b(0xb7d2983c9b95f530)],
    [b(0x3b4a288c864c407e), b(0x37aeaeadc5c2a302)],
    [b(0x3b0936e038d60b53), b(0xb7a3364d18a07032)],
];
// END GENERATED CL_32

/// The coefficients of the leading terms of the accurate path (branch 26).
// BEGIN GENERATED CH_26 from tgamma/tgamma.c ch (tools/tables)
pub(super) const CH_26: [f64; 12] = [
    b(0x3ff0470000000000),
    b(0x3ffa846800000000),
    b(0x3ff5ad7000000000),
    b(0x3fe7b64000000000),
    b(0x3fd3852000000000),
    b(0x3fb9cc8000000000),
    b(0x3f9c820000000000),
    b(0x3f7b180000000000),
    b(0x3f56a00000000000),
    b(0x3f31000000000000),
    b(0x3f08000000000000),
    b(0x3ee0000000000000),
];
// END GENERATED CH_26

/// The double-double coefficients of the trailing terms of the accurate path (branch 26).
// BEGIN GENERATED CL_26 from tgamma/tgamma.c cl (tools/tables)
pub(super) const CL_26: [[f64; 2]; 29] = [
    [b(0x3eca7b3763fc86d4), b(0x3b6f2bfe298eb76d)],
    [b(0xbec9edf082edd847), b(0xbb4637eef57fb3bc)],
    [b(0x3ec1e50c072b2042), b(0xbb5b999e1b7bd929)],
    [b(0xbea6e1a698fec4bd), b(0x3b43e7cf3aa75219)],
    [b(0x3ecec7eb3251126e), b(0xbb6fccfa136951d6)],
    [b(0xbeb75133f02463cc), b(0x3b255b27a0ab7fc2)],
    [b(0xbe91dde62b18b04c), b(0x3b30b84d6dcb215a)],
    [b(0xbeb4ce23b6fb3257), b(0x3b10b3ec4cc119df)],
    [b(0xbebf24694600ef28), b(0x3b3a624cef9a725e)],
    [b(0xbec90a6a37c3c06d), b(0xbb62adc4f450bc1c)],
    [b(0xbec6f4bf9bfd39db), b(0xbb622773d6af9d2f)],
    [b(0xbeb17bbbc341037a), b(0xbae5d251c8d425d8)],
    [b(0x3eaf1a0eb7f8d730), b(0xbb43bcfc3d5e17c3)],
    [b(0x3e8034a47489d445), b(0xbb2ab4fc357d6378)],
    [b(0x3e4f73d5e00b50b9), b(0xbad4bc0e702e7c20)],
    [b(0x3e1c911b4728cbd3), b(0x3a97b2b1db2787a5)],
    [b(0x3de8641cdcbb6b73), b(0xba87e342f0e64af3)],
    [b(0x3db3a74f6feade5b), b(0x3a4c4dbbf00254da)],
    [b(0x3d7dfe03d3b95b87), b(0xba1779af9dd23ca5)],
    [b(0x3d45bca6f9345035), b(0xb9e9809863c46a40)],
    [b(0x3d0e025d291bb213), b(0x39886bfdbab2a35b)],
    [b(0x3cd3c73ef8cc9fe0), b(0xb958487fb03e56bd)],
    [b(0x3c98f298b5a16d77), b(0x3932d1e9f80d0656)],
    [b(0x3c5e2c7aa7139c29), b(0xb8f6194ec5ebbc6c)],
    [b(0x3c218760ee1fd378), b(0x38cb04b22c0b3000)],
    [b(0x3be3976787052c12), b(0xb8894e76e07a7345)],
    [b(0x3ba523d7c6d6d11e), b(0xb84f07495c35a672)],
    [b(0x3b668e0a8901c32e), b(0xb809b92b26f525f1)],
    [b(0x3b259a8bf4071da2), b(0xb7cded899b17529f)],
];
// END GENERATED CL_26
