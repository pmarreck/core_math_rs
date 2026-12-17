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

/// The table `exceptions_rnd` of acospi/acospi.c.
// BEGIN GENERATED EXCEPTIONS_RND from acospi/acospi.c exceptions_rnd (tools/tables)
pub(super) const EXCEPTIONS_RND: [i8; 114] = [
    1,  // -0x1.ac26cc49b0264p-3
    -1, // -0x1.f8374b05d52b2p-5
    -1, // -0x1.7b9482807fe3cp-5
    -1, // -0x1.df5c9cfec76e3p-6
    -1, // -0x1.d8a6b018a513dp-7
    -1, // -0x1.f0a606701a3e5p-9
    1,  // -0x1.f7b97997721efp-10
    -1, // -0x1.1c68c1ab0ea57p-10
    1,  // -0x1.59ec5d1d2e86p-11
    1,  // -0x1.2878e662f31bcp-12
    1,  // -0x1.83d790f27f3e5p-14
    1,  // -0x1.dd61dedc265f5p-15
    1,  // -0x1.29320aa46f06ep-15
    -1, // -0x1.99bc3ca2a27p-17
    -1, // -0x1.8ec2e3d383d64p-19
    -1, // -0x1.7679a41f39c67p-19
    1,  // -0x1.427b32daed80dp-20
    1,  // -0x1.2a4da90d1ca6p-21
    -1, // -0x1.c0149992fc291p-22
    -1, // -0x1.783beb73b1516p-23
    -1, // -0x1.5b9604ff5f529p-23
    -1, // -0x1.3a21ab6af61a5p-23
    1,  // -0x1.71732d4eb3deap-25
    -1, // -0x1.c68b45cd67cb4p-28
    1,  // -0x1.dbbf2a5ec6647p-29
    -1, // -0x1.d0e597b6ba3b6p-30
    1,  // -0x1.10c87354e03c8p-31
    1,  // -0x1.c277920f3fbadp-32
    1,  // -0x1.74c46decf3374p-32
    -1, // -0x1.65a1dd290660fp-36
    -1, // -0x1.635e3d74befcap-38
    1,  // -0x1.635e3d74befcap-39
    1,  // -0x1.6c6cbc45dc8dep-40
    1,  // -0x1.5a4fbea3a16b6p-40
    1,  // -0x1.6c6cbc45dc8dep-41
    1,  // -0x1.6c6cbc45dc8dep-42
    1,  // -0x1.6c6cbc45dc8dep-43
    1,  // -0x1.6c6cbc45dc8dep-44
    1,  // -0x1.6c6cbc45dc8dep-45
    1,  // -0x1.6c6cbc45dc8dep-46
    1,  // -0x1.6c6cbc45dc8dep-47
    -1, // -0x1.921fb54442d18p-51
    1,  // -0x1.2d97c7f3321d2p-51
    -1, // -0x1.921fb54442d18p-52
    -1, // -0x1.921fb54442d18p-53
    0,  // 0x0p+0
    1,  // 0x1.921fb54442d19p-54
    1,  // 0x1.3a28c59d5433bp-49
    1,  // 0x1.6c6cbc45dc8dep-49
    -1, // 0x1.3a28c59d5433bp-48
    -1, // 0x1.6c6cbc45dc8dep-48
    -1, // 0x1.6c6cbc45dc8dep-47
    -1, // 0x1.6c6cbc45dc8dep-46
    1,  // 0x1.21cfda23b228p-45
    -1, // 0x1.6c6cbc45dc8dep-45
    -1, // 0x1.6c6cbc45dc8dep-44
    -1, // 0x1.6c6cbc45dc8dep-43
    1,  // 0x1.b4e0b2cec917ep-43
    -1, // 0x1.6c6cbc45dc8dep-42
    1,  // 0x1.90a6b78a52d2ep-42
    -1, // 0x1.6c6cbc45dc8dep-41
    -1, // 0x1.6c6cbc45dc8dep-40
    1,  // 0x1.67e57cdd4dc54p-39
    -1, // 0x1.67e57cdd4dc54p-38
    1,  // 0x1.0dec1da5fa53fp-37
    1,  // 0x1.93c05c9ed3cbcp-36
    -1, // 0x1.39c6fd67805a7p-35
    -1, // 0x1.a9adcc7f96cfp-35
    -1, // 0x1.39c6fd67805a7p-34
    1,  // 0x1.44bdb557e1dc1p-34
    -1, // 0x1.bf9b3c6059d24p-34
    1,  // 0x1.ca91f450bb53ep-34
    1,  // 0x1.57bfc3f20ac4fp-32
    -1, // 0x1.74c46decf3374p-32
    -1, // 0x1.10c87354e03c8p-31
    -1, // 0x1.7ff87542efc93p-31
    1,  // 0x1.b09687e430521p-29
    -1, // 0x1.dbbf2a5ec6647p-29
    1,  // 0x1.cc4070a3023a7p-28
    1,  // 0x1.8d69f36b1cce6p-27
    -1, // 0x1.bdbf63f170fep-27
    -1, // 0x1.ac57910d7e867p-26
    -1, // 0x1.71732d4eb3deap-25
    1,  // 0x1.24e3786d7459ap-24
    1,  // 0x1.94ee8417af86ep-23
    -1, // 0x1.2a4da90d1ca6p-21
    -1, // 0x1.769cbdfa9e1d8p-21
    -1, // 0x1.427b32daed80dp-20
    -1, // 0x1.73e9e2254c98fp-20
    1,  // 0x1.8ec2e3d383d64p-19
    -1, // 0x1.2226500110692p-18
    -1, // 0x1.4c2c402a28e67p-18
    1,  // 0x1.59abdcf048a9bp-17
    1,  // 0x1.5ef5605b74f7p-16
    -1, // 0x1.969df9fda1b9p-16
    1,  // 0x1.29320aa46f06ep-15
    -1, // 0x1.6638f8a2185cbp-15
    1,  // 0x1.dd61dedc265f5p-15
    1,  // 0x1.41c4a3005149fp-14
    -1, // 0x1.17485bab7607bp-13
    -1, // 0x1.a0ea629bbf42p-13
    -1, // 0x1.2878e662f31bcp-12
    -1, // 0x1.cf88e9268bdcfp-12
    -1, // 0x1.0d0c56d741955p-9
    1,  // 0x1.f0a606701a3e5p-9
    1,  // 0x1.730786d8eea35p-8
    1,  // 0x1.bfa7fc1b1e67cp-8
    1,  // 0x1.271adcddb2534p-7
    -1, // 0x1.1f6bbb1fac712p-6
    -1, // 0x1.20588554d6e24p-6
    -1, // 0x1.5fa453f6bb40ep-6
    -1, // 0x1.69a68ac73eaa2p-4
    -1, // 0x1.da83e335e379ap-3
    1,  // 0x1.f608aa4e62781p-2
];
// END GENERATED EXCEPTIONS_RND
