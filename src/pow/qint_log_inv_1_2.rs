// Correctly-rounded power function for two binary64 values.
//
// Copyright (c) 2022, 2023 CERN and Inria
// Authors: Tom Hubrecht and Paul Zimmermann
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
// ExNative translated this table into Rust from src/binary64/pow/qint.h of CORE-MATH at the pinned revision 4531625f19bbc37c122cb3a6d3084c00db98a70a.
// Source map: `LOG_INV_3_1_2` is rows 56 to 92 of the table `LOG_INV_3_1` of qint.h (lines 1142-1235).

//! The table `_LOG_INV_3_1` of `cr_pow` (`qint.h`): `LOG_INV_3_1[i-90]` approximates -log(INVERSE_3_1[i-90]).
//! Part 2: rows 56 to 92.

use super::qint::{Qint, q};

// BEGIN GENERATED LOG_INV_3_1_2 from pow/qint.h _LOG_INV_3_1 (tools/tables)
pub(super) const LOG_INV_3_1_2: [Qint; 37] = [
    q(
        0x842cc5acf1d03445,
        0x1fecdfa819b96097,
        0xe362c7f8dd18e5cb,
        0x2c885ebb0a67bc24,
        -3,
        0x0,
    ), // i=145
    q(
        0x8b064012593d85a5,
        0x52013c7a80ad089b,
        0x42ada32f6b02af2d,
        0x88cfab3b8ffc09bc,
        -3,
        0x0,
    ), // i=146
    q(
        0x91eb89524e100d23,
        0x8fd3df5c52d67e7b,
        0x2024f18ebc9b8af6,
        0x81f936979eefae26,
        -3,
        0x0,
    ), // i=147
    q(
        0x98dcca69d27c263b,
        0x8e94203f336fc8c4,
        0xcfe4e777e9932f10,
        0x9ed7ba1820b6ff5,
        -3,
        0x0,
    ), // i=148
    q(
        0x9fda2d2cc9465c4f,
        0x32b9565f5355181,
        0xdc751798a72b3dc9,
        0x56eca518e7d2fe44,
        -3,
        0x0,
    ), // i=149
    q(
        0xa6e3dc4bde0e3cdb,
        0x570ff874170d2a8,
        0xc7be23c834886156,
        0xbd706a5a2627f5aa,
        -3,
        0x0,
    ), // i=150
    q(
        0xab9be6480c66ea9e,
        0x9ae21fd871b8d27c,
        0x7851f4e516e5c9bf,
        0xc1c5a79f56e96b76,
        -3,
        0x0,
    ), // i=151
    q(
        0xb2ba75f46099cf8b,
        0x2c3c2e77904afa78,
        0x77fa400e7e689a3,
        0x30a5f043d61bad59,
        -3,
        0x0,
    ), // i=152
    q(
        0xb9e5c83a7e8a655b,
        0xcbffe9661fe72421,
        0x2096b17331fac5dc,
        0x7775b110db2591bd,
        -3,
        0x0,
    ), // i=153
    q(
        0xc11e0b2a8d1e0ddb,
        0x9a631e830fd30903,
        0xd59edb68f6b3f63b,
        0x9ede162ed215bb6b,
        -3,
        0x0,
    ), // i=154
    q(
        0xc8636dcfe5e6ca0a,
        0x88e72835b3292d4f,
        0xd07fb98b088395ee,
        0x10b2726db3c15971,
        -3,
        0x0,
    ), // i=155
    q(
        0xcd43bc6f5d51c3e8,
        0xfbfb0e3f0fd23074,
        0x435c6598be364fab,
        0x938d2827ce902e72,
        -3,
        0x0,
    ), // i=156
    q(
        0xd49f69e456cf1b79,
        0x5f53bd2e406e66e7,
        0x7188af8f4f45b9ee,
        0x7ec0d7bfb6b65f0d,
        -3,
        0x0,
    ), // i=157
    q(
        0xdc08b985c11e9068,
        0x3b9cd767c3b1ac52,
        0x81fdd139ee15996c,
        0xdf9da9ae69110ecb,
        -3,
        0x0,
    ), // i=158
    q(
        0xe1014558bfcda3e2,
        0x35470a74be1230ec,
        0x7ea4f73313d9cef6,
        0x7a6dd1127f07bf9a,
        -3,
        0x0,
    ), // i=159
    q(
        0xe881bf932af3dac0,
        0xc524848e3443e03f,
        0xc22bd8fede6ee351,
        0x93f48308bc589a07,
        -3,
        0x0,
    ), // i=160
    q(
        0xed89ed86a44a01aa,
        0x11d49f96cb88317a,
        0xb09cac07eab378a8,
        0xe6342851611cc8be,
        -3,
        0x0,
    ), // i=161
    q(
        0xf52224f82557a459,
        0x8dcca8d7f17fa2a9,
        0x330d7e7fe8c1c62a,
        0x18d25c613e0e9a6d,
        -3,
        0x0,
    ), // i=162
    q(
        0xfa3a589a6f9146d8,
        0x388212895529a6fa,
        0x937d820ed16d615e,
        0x6bf1e0ae92585a10,
        -3,
        0x0,
    ), // i=163
    q(
        0x80f572b1363487b9,
        0xf5bd0b5b3479d5f4,
        0x501b8b4a63fd6f67,
        0x6e9f54a7361289b3,
        -2,
        0x0,
    ), // i=164
    q(
        0x8389c3026ac3139b,
        0x62dda9d2270fa1f4,
        0x29aec44c9ebb0731,
        0xee2b9479c54b01fb,
        -2,
        0x0,
    ), // i=165
    q(
        0x86216b3b0b17188b,
        0x163ceae88f720f1d,
        0x9a8ffa0ca490b651,
        0x815baea454ee87ca,
        -2,
        0x0,
    ), // i=166
    q(
        0x8a0b3f79b3bc180f,
        0x49b55ea7d3730d7,
        0x1f95d048ae9871b6,
        0xb7eb0007a2dfe5c0,
        -2,
        0x0,
    ), // i=167
    q(
        0x8cab69dcde17d2f7,
        0x3ad1aa142b94f169,
        0x82d7e38d0ce7657c,
        0x800bbe6769b633e0,
        -2,
        0x0,
    ), // i=168
    q(
        0x8f4f0b3c44cfa2a2,
        0x586e9343c9cfdbac,
        0x1fee2e686760d584,
        0xc0243088b56a6c0f,
        -2,
        0x0,
    ), // i=169
    q(
        0x934b1089a6dc93c1,
        0xdf5bb3b60554e151,
        0x87a486e65aa1bcd5,
        0xad047f998c197d96,
        -2,
        0x0,
    ), // i=170
    q(
        0x95f783e6e49a9cfa,
        0x4a5004f3ef063312,
        0xcac9f0589aff46a5,
        0x3b2136f4975a446e,
        -2,
        0x0,
    ), // i=171
    q(
        0x98a78f0e9ae71d85,
        0x2cdec34784707839,
        0x4861cab8c5ee1c94,
        0xb0ddc91e9b86138f,
        -2,
        0x0,
    ), // i=172
    q(
        0x9b5b3bb5f088b766,
        0xd878bbe3d392be25,
        0x24f04843d0f8f41,
        0xd27746bfed0adcfe,
        -2,
        0x0,
    ), // i=173
    q(
        0x9e1293b9998c1daa,
        0x5b035eae273a855e,
        0xf58182e4db06261c,
        0x73db477d896b83f5,
        -2,
        0x0,
    ), // i=174
    q(
        0xa22c8f029cfa45a9,
        0xdb5b709e0b69e773,
        0x5e171935b5381c36,
        0x930e7dec83978f45,
        -2,
        0x0,
    ), // i=175
    q(
        0xa4ed3f9de620f666,
        0x9b5e973353638c10,
        0xd81763d28db5c039,
        0xaef301c1c91f3649,
        -2,
        0x0,
    ), // i=176
    q(
        0xa7b1bf5dd4c07d4e,
        0x699db68db75e9a7e,
        0x8e98852150ea76b5,
        0x2d4a158846053fd7,
        -2,
        0x0,
    ), // i=177
    q(
        0xaa7a18dbdf0d44aa,
        0x604884a8dd76d08a,
        0x6c40e044972eeeb2,
        0x8d4e70541a83bec5,
        -2,
        0x0,
    ), // i=178
    q(
        0xad4656ddf6fd070c,
        0x9ea10260fe452ba2,
        0x59b0b64abac9cb07,
        0x30a999bf35a66756,
        -2,
        0x0,
    ), // i=179
    q(
        0xb0168457848f5f48,
        0xbb6f9fb246068d52,
        0x3e567a3312c2443d,
        0xe963d8ddfd9f7f8b,
        -2,
        0x0,
    ), // i=180
    q(
        0xb2eaac6a67005513,
        0xf4b716f6fec8156b,
        0x2c74b8f4ed61d394,
        0x1166335bb2b54fe0,
        -2,
        0x0,
    ), // i=181
];
// END GENERATED LOG_INV_3_1_2
