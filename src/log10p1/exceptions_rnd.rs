// Correctly rounded log10(1+x) for binary64 values.
//
// Copyright (c) 2022-2025 INRIA and CERN.
// Authors: Paul Zimmermann and Tom Hubrecht.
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
// ExNative translated these tables into Rust from src/binary64/log10p1/log10p1.c of CORE-MATH at the revision pinned in flake.nix.

//! For each exceptional case, 0 if the result is exact, -1 if the exact result is below `h` and +1 if it is above.

/// For each exceptional case, 0 if the result is exact, -1 if the exact result is below `h` and +1 if it is above.
// BEGIN GENERATED EXCEPTIONS_RND from log10p1/log10p1.c exceptions_rnd (tools/tables)
pub(super) const EXCEPTIONS_RND: [i8; 222] = [
    1,  // -0x1.e0648eff3dad8p-6
    -1, // -0x1.8dd157e27ade5p-6
    1,  // -0x1.739b846071578p-6
    1,  // -0x1.a3d1b9ce5737fp-7
    1,  // -0x1.6755766dea6c8p-8
    -1, // -0x1.602d6acef178ap-8
    1,  // -0x1.26ffe1529fb7p-8
    -1, // -0x1.be50b576d2dcbp-9
    -1, // -0x1.1279455abcf43p-9
    -1, // -0x1.0828a8bbb67a6p-9
    1,  // -0x1.e5bc53490e628p-11
    -1, // -0x1.817b775a8e65cp-11
    1,  // -0x1.cf968a9b81e41p-12
    -1, // -0x1.13f6403cf8b55p-12
    1,  // -0x1.f5ec2799a555p-18
    1,  // -0x1.b8e37862e8ea5p-20
    1,  // -0x1.afbdf68019c4p-21
    -1, // -0x1.a7ab033c58b46p-23
    1,  // -0x1.8c14a6409f43bp-23
    -1, // -0x1.9c74c219ae88fp-30
    -1, // -0x1.cb033247d6af5p-31
    1,  // -0x1.8da6667882dcep-32
    -1, // -0x1.8358a7e7e36dfp-34
    -1, // -0x1.07a54aa3098b2p-36
    1,  // -0x1.8b3f17bc52fep-37
    1,  // -0x1.066ca101bf96fp-38
    -1, // -0x1.be1f254f3131fp-39
    1,  // -0x1.109e8e5411922p-39
    -1, // -0x1.b169f3f07565bp-40
    1,  // -0x1.ebee0a568ac68p-41
    1,  // -0x1.4d089375ad275p-41
    -1, // -0x1.7ba91f831d839p-45
    1,  // -0x1.ed9433cd12dfep-47
    1,  // -0x1.011108c573ad1p-49
    -1, // -0x1.b806fbada31eep-50
    -1, // -0x1.9dd7565d325e4p-52
    1,  // -0x1.84f828be9e9f3p-55
    1,  // -0x1.fa19033240b03p-57
    1,  // -0x1.5b97ae0171027p-57
    1,  // -0x1.50060db4d7c31p-57
    1,  // -0x1.191ff3e3d56e7p-62
    1,  // -0x1.01f6630b953f2p-62
    1,  // -0x1.1d16bd3e005a9p-63
    1,  // -0x1.f4e57e1eadaf2p-64
    1,  // -0x1.eda036363f823p-64
    1,  // -0x1.3ef3ee3f1171dp-66
    1,  // -0x1.b356682c47d4cp-67
    1,  // -0x1.2684e330dcfcfp-67
    1,  // -0x1.17133b2d0251p-67
    1,  // -0x1.1223eea2a0873p-68
    1,  // -0x1.ede211e678806p-69
    1,  // -0x1.d148e85c20981p-70
    1,  // -0x1.7829cd77bf34ep-71
    1,  // -0x1.041ec1d294952p-75
    -1, // -0x1.bd58bcace9d65p-79
    1,  // -0x1.b731f404a5e5fp-79
    1,  // -0x1.a55ec4a3bc202p-79
    -1, // -0x1.97f1eac52ac07p-79
    1,  // -0x1.9110b1168be32p-79
    1,  // -0x1.f1d2145ff142ep-84
    1,  // -0x1.1f5de53a357d4p-84
    1,  // -0x1.06dca67f311a5p-86
    -1, // -0x1.e6f45d7354495p-87
    1,  // -0x1.13c9a89fe407fp-87
    1,  // -0x1.88fb6cbee3cf8p-89
    1,  // -0x1.0cd7d95208b86p-96
    -1, // -0x1.2cae25a71122fp-98
    1,  // -0x1.1d4b74fda34aap-100
    1,  // 0x1.2968419e1831fp-105
    1,  // 0x1.36568740cb558p-105
    1,  // 0x1.4344cce37e791p-105
    1,  // 0x1.50331286319cap-105
    1,  // 0x1.5d215828e4c03p-105
    1,  // 0x1.6a0f9dcb97e3cp-105
    1,  // 0x1.76fde36e4b075p-105
    1,  // 0x1.83ec2910fe2aep-105
    1,  // 0x1.90da6eb3b14e7p-105
    1,  // 0x1.9dc8b4566472p-105
    1,  // 0x1.aab6f9f917959p-105
    1,  // 0x1.b7a53f9bcab92p-105
    1,  // 0x1.c493853e7ddcbp-105
    1,  // 0x1.d181cae131004p-105
    1,  // 0x1.de701083e423dp-105
    1,  // 0x1.eb5e562697476p-105
    1,  // 0x1.f84c9bc94a6afp-105
    1,  // 0x1.029d70b5fec74p-104
    1,  // 0x1.0f8bb658b1eadp-104
    1,  // 0x1.1c79fbfb650e6p-104
    1,  // 0x1.2968419e1831fp-104
    1,  // 0x1.36568740cb558p-104
    1,  // 0x1.4344cce37e791p-104
    1,  // 0x1.50331286319cap-104
    1,  // 0x1.5d215828e4c03p-104
    1,  // 0x1.6a0f9dcb97e3cp-104
    1,  // 0x1.76fde36e4b075p-104
    1,  // 0x1.83ec2910fe2aep-104
    1,  // 0x1.90da6eb3b14e7p-104
    1,  // 0x1.9dc8b4566472p-104
    1,  // 0x1.aab6f9f917959p-104
    1,  // 0x1.b7a53f9bcab92p-104
    1,  // 0x1.c493853e7ddcbp-104
    1,  // 0x1.d181cae131004p-104
    1,  // 0x1.de701083e423dp-104
    1,  // 0x1.eb5e562697476p-104
    1,  // 0x1.f84c9bc94a6afp-104
    1,  // 0x1.029d70b5fec74p-103
    1,  // 0x1.0f8bb658b1eadp-103
    1,  // 0x1.1c79fbfb650e6p-103
    1,  // 0x1.2968419e1831fp-103
    1,  // 0x1.36568740cb558p-103
    -1, // 0x1.4344cce37e791p-103
    -1, // 0x1.50331286319cap-103
    -1, // 0x1.5d215828e4c03p-103
    1,  // 0x1.dd9e9781a5e79p-101
    1,  // 0x1.b6024d974e40ap-100
    1,  // 0x1.c2f0933a01643p-100
    1,  // 0x1.34b3953c4eddp-99
    1,  // 0x1.0d174b51f7361p-98
    1,  // 0x1.3310a337d2648p-98
    1,  // 0x1.0aa2e04b3c815p-97
    1,  // 0x1.efcb4cb07acf9p-96
    -1, // 0x1.5642fb14919d5p-95
    1,  // 0x1.768203eab926p-95
    1,  // 0x1.6043faa94344ep-93
    1,  // 0x1.6777f13c42c2bp-93
    1,  // 0x1.7d7e8dd9fb4d8p-91
    1,  // 0x1.460fc5b3d0553p-90
    1,  // 0x1.5f9fc4ef6b8f9p-90
    1,  // 0x1.ea9ddc27a6265p-90
    1,  // 0x1.1af022242c32dp-89
    1,  // 0x1.20ad75b02af2ap-89
    1,  // 0x1.288c9f4083265p-89
    1,  // 0x1.eca766ae1c14fp-89
    1,  // 0x1.96d8e16c2415bp-88
    -1, // 0x1.c51a0b95b13b9p-88
    1,  // 0x1.d6e305234d12cp-88
    1,  // 0x1.41aa857242e05p-84
    1,  // 0x1.8c5b2f454a901p-84
    -1, // 0x1.e25876de33b0cp-84
    1,  // 0x1.a290d06c2930dp-83
    1,  // 0x1.9b62f82306ed5p-81
    -1, // 0x1.86c621927ea1dp-80
    -1, // 0x1.6a2944b547b54p-74
    1,  // 0x1.06dfe1920e02ap-73
    1,  // 0x1.28c0939e3c4a1p-71
    1,  // 0x1.402e17b9ceb1dp-71
    1,  // 0x1.42cf56d59d69ep-71
    1,  // 0x1.b515c3d97841fp-70
    1,  // 0x1.29f6fd191d3f8p-69
    1,  // 0x1.ff117ee23d90cp-69
    1,  // 0x1.1402bd3997de6p-68
    -1, // 0x1.d796634d9b938p-68
    1,  // 0x1.2047f49b947dbp-67
    1,  // 0x1.4c3d24ca6e1fep-67
    -1, // 0x1.4da1834c5c59ep-67
    1,  // 0x1.90f3223325299p-67
    1,  // 0x1.a27d1e6b578afp-66
    1,  // 0x1.69f4417ded8fcp-65
    1,  // 0x1.6dade523142d8p-65
    1,  // 0x1.c1e176fc7fa1p-65
    1,  // 0x1.e0ab9adf159p-65
    1,  // 0x1.08c9f0d7b2f8dp-64
    -1, // 0x1.1b928fa39c09ep-64
    -1, // 0x1.1f32ca3aec2c6p-64
    1,  // 0x1.bb0b2a5a28b2fp-64
    -1, // 0x1.22f984b11eaa8p-63
    -1, // 0x1.7a3aacf87970ep-62
    -1, // 0x1.d512e0d50be54p-61
    1,  // 0x1.16e41f9dc2092p-60
    1,  // 0x1.52288c851532ap-60
    1,  // 0x1.d3ddc26e4823ap-60
    1,  // 0x1.187b0ff7df629p-58
    -1, // 0x1.3808b59a5e23ep-58
    -1, // 0x1.4d7591583c99bp-58
    1,  // 0x1.ab8a597feec6fp-58
    1,  // 0x1.9343d1b20205ap-57
    -1, // 0x1.12e914b171384p-55
    -1, // 0x1.de0a6b501ba08p-55
    1,  // 0x1.5e371fd65b154p-54
    -1, // 0x1.77844e5a866d3p-54
    1,  // 0x1.7ad01bd0d00fep-50
    -1, // 0x1.9cdf2a6fc8274p-50
    1,  // 0x1.5ece71bdb9a78p-48
    -1, // 0x1.f7c0c8ddfa561p-47
    1,  // 0x1.6004d91a3c121p-46
    -1, // 0x1.8f2da848b6c4p-46
    1,  // 0x1.ccb172a1af7dbp-44
    1,  // 0x1.058f40c3fe6f9p-43
    1,  // 0x1.9c0f689015cedp-42
    1,  // 0x1.c835a792c7d28p-42
    1,  // 0x1.541734d99aa3dp-41
    1,  // 0x1.c264bef2a8545p-37
    -1, // 0x1.4805e5b5690fdp-36
    1,  // 0x1.5c60678e63895p-35
    -1, // 0x1.04413d5862a05p-34
    1,  // 0x1.dab201bddf297p-34
    -1, // 0x1.25098367f0da8p-33
    1,  // 0x1.6c7773f94688ap-31
    1,  // 0x1.ffc754901a621p-31
    1,  // 0x1.1dcf2156216fcp-30
    1,  // 0x1.3c517a92b1982p-30
    -1, // 0x1.d6daed91d1de7p-30
    -1, // 0x1.f373a6544d592p-26
    -1, // 0x1.26cde5952cfc1p-22
    1,  // 0x1.d72ff21133ed1p-22
    -1, // 0x1.7bdeb19dea952p-18
    -1, // 0x1.0ff50ee40d0fp-16
    1,  // 0x1.88520d43748bap-16
    1,  // 0x1.15fb6a34fb176p-15
    1,  // 0x1.44ae28262d96cp-14
    -1, // 0x1.01124eefc36a4p-12
    -1, // 0x1.41b5c94e3c3dep-12
    -1, // 0x1.a2f556d47c36fp-12
    -1, // 0x1.ce41567084f6cp-11
    -1, // 0x1.fb9e9f5433b54p-11
    1,  // 0x1.59b3702e04487p-10
    -1, // 0x1.c3ccf9f41e6aap-10
    -1, // 0x1.6850da9c8ae72p-9
    1,  // 0x1.df0174571328cp-9
    -1, // 0x1.ba50183dc2a68p-8
    -1, // 0x1.69039159cbd42p-7
    1,  // 0x1.b9ecff4fdee34p-6
];
// END GENERATED EXCEPTIONS_RND
