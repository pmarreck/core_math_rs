// Correctly-rounded natural logarithm of the gamma function for binary64 value.
//
// Copyright (c) 2025 Alexei Sibidanov <sibid@uvic.ca>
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
// ExNative translated these tables into Rust from src/binary64/lgamma/lgamma.c of CORE-MATH at the revision pinned in flake.nix.

//! The center of the expansion 10 around a root of lgamma, as a triple-double.

use crate::b;

/// The center of the expansion 10 around a root of lgamma, as a triple-double.
// BEGIN GENERATED X0_10 from lgamma/lgamma.c x0 (tools/tables)
pub(super) const X0_10: [f64; 3] = [
    b(0x401bffcbf76b86f0),
    b(0xbc6853b29347b806),
    b(0x3900fa018051dd41),
];
// END GENERATED X0_10

/// The double-double coefficients of the expansion 10 around a root of lgamma.
// BEGIN GENERATED ROOT_C_10 from lgamma/lgamma.c c (tools/tables)
pub(super) const ROOT_C_10: [[f64; 2]; 25] = [
    [b(0xc0b3abf7a5cea91b), b(0xbd58257b8abd02ce)],
    [b(0x4088349a2550422d), b(0xbd2c6f2ef4105b99)],
    [b(0xc063d91dadc98428), b(0x3cf46605ff1fc41c)],
    [b(0x40424f3d636f3339), b(0x3ce5966a8447ea56)],
    [b(0xc0220427df1b3492), b(0xbcbe9801a53bb06e)],
    [b(0x4002775e857fb69c), b(0x3ca88bd494f9ea51)],
    [b(0xbfe377e70b463c13), b(0xbc82524c9cdd93db)],
    [b(0x3fc4f3d28edba5cd), b(0x3c392d2ac40dac77)],
    [b(0xbfa6e8557168cf8a), b(0x3c40b5cf2a57fc71)],
    [b(0x3f895bb17ce427a4), b(0xbbd0f3a87df6aaa1)],
    [b(0xbf6c5ac12d48f7e4), b(0x3c01d042aabfd8fb)],
    [b(0x3f4ff816dad74e75), b(0x3bc24594bf64f76d)],
    [b(0xbf3225f4a6a0c5b4), b(0xbbde1dd93bdafdda)],
    [b(0x3f14ba3e5c007209), b(0x3b9a47689fcd5098)],
    [b(0xbef7cb738040762c), b(0xbb9f100cc43c4b52)],
    [b(0x3edb701200fca8b8), b(0x3b7d825b96ec4ceb)],
    [b(0xbebfc33bee21552c), b(0x3b4096b388c1821d)],
    [b(0x3ea272cc14fa7a53), b(0x3b3d22fcb28979f7)],
    [b(0xbe857f61caeb3e48), b(0xbb003971054f5156)],
    [b(0x3e691f102889ab68), b(0xbafb9949bdf154e2)],
    [b(0xbe4d641c300c655e), b(0xbad47bf835c77fc5)],
    [b(0x3e31319b4831f0e0), b(0xbab2688b8ef3d8f7)],
    [b(0xbe14c01654897d29), b(0xba95c8d35e08cb51)],
    [b(0x3dfa7ea9eb248f1e), b(0xba9346b798e3ef55)],
    [b(0xbdd8afe498da415b), b(0x3a73f02ddea04afb)],
];
// END GENERATED ROOT_C_10

/// The center of the expansion 11 around a root of lgamma, as a triple-double.
// BEGIN GENERATED X0_11 from lgamma/lgamma.c x0 (tools/tables)
pub(super) const X0_11: [f64; 3] = [
    b(0x401c0033fdedfe1f),
    b(0xbcb20bb7d2324678),
    b(0xb95f5536678d69d3),
];
// END GENERATED X0_11

/// The double-double coefficients of the expansion 11 around a root of lgamma.
// BEGIN GENERATED ROOT_C_11 from lgamma/lgamma.c c (tools/tables)
pub(super) const ROOT_C_11: [[f64; 2]; 24] = [
    [b(0x40b3b407aa387bd1), b(0x3d4da1e57343b1db)],
    [b(0x40783e85daafbad6), b(0xbd1f37538d99bd29)],
    [b(0x4043e552b5e3c226), b(0xbce07b1550d11cf4)],
    [b(0x40125e42a45e905b), b(0x3c961a63054c47c5)],
    [b(0x3fe216a3560743ee), b(0x3c6f5024887fdb9d)],
    [b(0x3fb28e1c70ef5313), b(0x3c43234af5080105)],
    [b(0x3f8393e2bc330081), b(0xbc145ef9ada326ba)],
    [b(0x3f55164141f5ae6a), b(0xbbe802404a8fab89)],
    [b(0x3f2712b3a86e1bdf), b(0xbbab2f4283e8796e)],
    [b(0x3ef98fd36b906e08), b(0xbb9c84ad8d8481b7)],
    [b(0x3ecc9ae6ef6262f6), b(0x3b6ff0ee333033bf)],
    [b(0x3ea02382a958b63d), b(0xbb499f49c2b45652)],
    [b(0x3e7256845ec9b6b1), b(0x3af822bd9a29ab32)],
    [b(0x3e44f5ff36087486), b(0xbaddc262e92f86f3)],
    [b(0x3e1814f9ce48442f), b(0x3ab544e6fd9ac4be)],
    [b(0x3debca89f844ac84), b(0xba863ceb4f54c669)],
    [b(0x3dc01946c9b7b26a), b(0xba59b4cb6a88b6fc)],
    [b(0x3d92b75936f37bc3), b(0xba1d8809500cd622)],
    [b(0x3d65d3d0a2486470), b(0xba0061c56c047c1d)],
    [b(0x3d398297f709854f), b(0x3984cc4272ef2e04)],
    [b(0x3d0dd4cc8e9d77b5), b(0x3990103a0db6c049)],
    [b(0x3ce1ce46c495fa62), b(0x398622087cd95f2a)],
    [b(0x3cb678ec65743609), b(0xb94850d52cb53a9f)],
    [b(0x3c85fe290153bcaa), b(0x392a8b6414621298)],
];
// END GENERATED ROOT_C_11

/// The center of the expansion 12 around a root of lgamma, as a triple-double.
// BEGIN GENERATED X0_12 from lgamma/lgamma.c x0 (tools/tables)
pub(super) const X0_12: [f64; 3] = [
    b(0x401ffff97f8159cf),
    b(0x3c8e54f415a91586),
    b(0x39253a5d106f9a3e),
];
// END GENERATED X0_12

/// The double-double coefficients of the expansion 12 around a root of lgamma.
// BEGIN GENERATED ROOT_C_12 from lgamma/lgamma.c c (tools/tables)
pub(super) const ROOT_C_12: [[f64; 2]; 27] = [
    [b(0xc0e3af76fe4c2fab), b(0xbd77cc92f0b999e0)],
    [b(0x40b838e76caaf123), b(0x3d5292e15f502d1f)],
    [b(0xc093de68b3256526), b(0x3d35456a490ea6e3)],
    [b(0x407255c052530c71), b(0xbcf6700425996a73)],
    [b(0xc0520c2a8418126a), b(0x3cd1d5e3d82023c1)],
    [b(0x40328139342cef00), b(0x3cc0238cfdd7475d)],
    [b(0xc01384066c322246), b(0x3cace82f225b48d1)],
    [b(0x3ff502bc4dad47d3), b(0x3c5f45416fab08da)],
    [b(0xbfd6faadfece0e30), b(0xbc76c5874c40cd48)],
    [b(0x3fb9724323c89909), b(0xbc527460acd35293)],
    [b(0xbf9c7684c96f2430), b(0x3c15d749ebbd28fe)],
    [b(0x3f800d1f48743fb8), b(0x3c2ad60125333897)],
    [b(0xbf623af6dd470e5c), b(0xbbf1d084246f0eda)],
    [b(0x3f44d416958eec41), b(0xbbcdfeda2a7c037e)],
    [b(0xbf27eb3eb405269f), b(0xbba95169511f695d)],
    [b(0x3f0b972ec5a016f0), b(0x3ba0a9a114630056)],
    [b(0xbeeff35af33eaac0), b(0xbb873922358a5b41)],
    [b(0x3ed290662f9abea1), b(0xbb78a5267d544bb7)],
    [b(0xbeb5a395633f9d69), b(0xbb3377120c488d2e)],
    [b(0x3e994b2a8f6b566e), b(0x3b0685bd8f7318c7)],
    [b(0xbe7da517a6c7ab89), b(0xbb1940f32a9a6413)],
    [b(0x3e6168992efa74a9), b(0xbaebb9b7bf492795)],
    [b(0xbe44665c665b014e), b(0x3ae91ef4857aca34)],
    [b(0x3e27f49e136d0e91), b(0x3aa9d7da1584fe90)],
    [b(0xbe0df48e4db635ef), b(0xbaaac6dd06d9a112)],
    [b(0x3df3665697708dd0), b(0xba5e15f660c03e5b)],
    [b(0xbdd015f65348c21a), b(0xba5e45b91e0267c0)],
];
// END GENERATED ROOT_C_12

/// The center of the expansion 13 around a root of lgamma, as a triple-double.
// BEGIN GENERATED X0_13 from lgamma/lgamma.c x0 (tools/tables)
pub(super) const X0_13: [f64; 3] = [
    b(0x402000034028b3f9),
    b(0x3cbf60cb3cec1ced),
    b(0xb95ea26620d6b1ca),
];
// END GENERATED X0_13

/// The double-double coefficients of the expansion 13 around a root of lgamma.
// BEGIN GENERATED ROOT_C_13 from lgamma/lgamma.c c (tools/tables)
pub(super) const ROOT_C_13: [[f64; 2]; 27] = [
    [b(0x40e3b088fed67718), b(0xbd8505613ba29893)],
    [b(0x40b83a3893550edc), b(0x3d5f52e3b240db30)],
    [b(0x4093e0078db8ada4), b(0x3d3506573eecc6e3)],
    [b(0x407257bec9464251), b(0x3ce8c4ea8394aa1e)],
    [b(0x40520e9ea0755a47), b(0xbcf978e59e1a3d9f)],
    [b(0x4032843e1313c83b), b(0xbc850610d6737717)],
    [b(0x401387bd6a785478), b(0xbcb1f1fff3fa1b4b)],
    [b(0x3ff5074e788de770), b(0x3c8aeeb83580ea25)],
    [b(0x3fd7004dd990d7da), b(0x3c43f7f554ffc670)],
    [b(0x3fb9792ed5f6dfb4), b(0xbc51f23ec3a02887)],
    [b(0x3f9c7f08cdaef32f), b(0xbc11e18e4c767de0)],
    [b(0x3f80125c81121f59), b(0xbc2a6731270f4d3f)],
    [b(0x3f62416931f22d22), b(0xbbf2bc2867243e45)],
    [b(0x3f44dc0543bea659), b(0x3bd635ca3a9b1a8d)],
    [b(0x3f27f501645b2fde), b(0xbbce45b9db4c7680)],
    [b(0x3f0ba331549d971d), b(0x3ba97379411be4a6)],
    [b(0x3ef001110caa210f), b(0x3b968ce3f9f57bc4)],
    [b(0x3ed2997db55cba74), b(0xbb50f0fa5ac41b0a)],
    [b(0x3eb5aec550050044), b(0x3b57fdca933bee56)],
    [b(0x3e9958ee8d695040), b(0x3b3c28e192bc3ba4)],
    [b(0x3e7db608c6ccccc8), b(0xbaf71a440ef759be)],
    [b(0x3e6173059c7e38cf), b(0x3b040d18009e343f)],
    [b(0x3e44731fe682342c), b(0xbac535cdcf9e608b)],
    [b(0x3e28043ec54aba15), b(0xbab62d6d36f1d19e)],
    [b(0x3e0e08fc2d5d4a00), b(0xbaa6e4b1587c874e)],
    [b(0x3df3742f9e468b63), b(0x3a74c5c5de4449bf)],
    [b(0x3dd021df5d9d312d), b(0x3a5b2da076b6955f)],
];
// END GENERATED ROOT_C_13

/// The center of the expansion 14 around a root of lgamma, as a triple-double.
// BEGIN GENERATED X0_14 from lgamma/lgamma.c x0 (tools/tables)
pub(super) const X0_14: [f64; 3] = [
    b(0x4021ffffa3884bd0),
    b(0x3caff90c9d2ae925),
    b(0xb9430c0efef78c04),
];
// END GENERATED X0_14

/// The double-double coefficients of the expansion 14 around a root of lgamma.
// BEGIN GENERATED ROOT_C_14 from lgamma/lgamma.c c (tools/tables)
pub(super) const ROOT_C_14: [[f64; 2]; 28] = [
    [b(0xc11625edfc63db2f), b(0x3dada7fc3ed68f99)],
    [b(0x40eea8c150480a7a), b(0x3d8344e4cbf6d2a1)],
    [b(0xc0cc4b30e4bc55c1), b(0xbd69ec40fdd810d7)],
    [b(0x40ad5fe468dbbf03), b(0xbd480705f1856688)],
    [b(0xc09043d21bc24dec), b(0xbd2b0db95c85f28b)],
    [b(0x4072c334ae535e1d), b(0x3d1530b0b83f8e20)],
    [b(0xc0564314b431cd64), b(0xbce5d7e4374b5c05)],
    [b(0x403af6ed589b3a86), b(0xbcc622e836ea2287)],
    [b(0xc02096e446edcfb4), b(0x3ccf849c504338f9)],
    [b(0x4004aaf49e713c0c), b(0x3cabbab832e792a1)],
    [b(0xbfea0246d9c1b57f), b(0xbc718f4c5d12b8b5)],
    [b(0x3fd0806315c1a365), b(0x3c5074a0bafc599f)],
    [b(0xbfb515dd6b891094), b(0xbc4bcca3edb6dc58)],
    [b(0x3f9b1a5fe76de3d4), b(0xbc0f8d7b8e44c315)],
    [b(0xbf8182229539b98c), b(0x3c15c2ae71e11bfe)],
    [b(0x3f66b8b31630a98c), b(0xbbec5c500af742da)],
    [b(0xbf4d9a3c6789b8e8), b(0x3be7160288934ba5)],
    [b(0x3f3359c2ea889b3e), b(0x3bae44b62289b60b)],
    [b(0xbf19606a9f683511), b(0xbbb3a3c7889c7af5)],
    [b(0x3f00af84fb66238e), b(0xbba3d487a70215da)],
    [b(0xbee5ff88107d908a), b(0x3b60c4172ceada86)],
    [b(0x3ecd14070a537453), b(0x3b6964ddb3dba2ba)],
    [b(0xbeb33eaa64e4654e), b(0x3b5e6deb19e51b4e)],
    [b(0x3e9957ef375ea2ab), b(0x3b2065699585b36c)],
    [b(0xbe80cd5c9d34a242), b(0xbb26f2ed041b79a1)],
    [b(0x3e6836d31552e5d6), b(0xbb0789b28b32b093)],
    [b(0xbe519aeee4b34ef6), b(0xbaec45d882aaae00)],
    [b(0x3e2eb1912eaced35), b(0x3abe9842f288e554)],
];
// END GENERATED ROOT_C_14

/// The center of the expansion 15 around a root of lgamma, as a triple-double.
// BEGIN GENERATED X0_15 from lgamma/lgamma.c x0 (tools/tables)
pub(super) const X0_15: [f64; 3] = [
    b(0x402200005c7768fb),
    b(0x3c9b5b610ffb70d4),
    b(0x393deb7ad09ec5ea),
];
// END GENERATED X0_15

/// The double-double coefficients of the expansion 15 around a root of lgamma.
// BEGIN GENERATED ROOT_C_15 from lgamma/lgamma.c c (tools/tables)
pub(super) const ROOT_C_15: [[f64; 2]; 28] = [
    [b(0x4116261203919440), b(0x3d97d5e8272ce41d)],
    [b(0x40eea8f32fb7f586), b(0xbd8345b1cc20d4a5)],
    [b(0x40cc4b75ee68e2ba), b(0xbd5812d7bcedccb5)],
    [b(0x40ad6043fa1ffaa5), b(0xbd45a4eaff5f008a)],
    [b(0x40904414411db7f4), b(0x3d3d742c54011402)],
    [b(0x4072c3903ec9c90c), b(0x3d173da27a4b1b20)],
    [b(0x40564393744bb9bd), b(0xbcf482bcb016f26f)],
    [b(0x403af79ccdc71d33), b(0x3cd0a7a439456745)],
    [b(0x4020975db7d71fc6), b(0x3ccbd477ffdd39f6)],
    [b(0x4004ab9cba1e3478), b(0x3c91c929f5a50618)],
    [b(0x3fea032f8f114635), b(0x3c892279b6d57eb2)],
    [b(0x3fd0810426bfa5a1), b(0x3c70cd3cd3381e06)],
    [b(0x3fb516bc616eaf53), b(0xbc50ebc405b4871a)],
    [b(0x3f9b1b948b11a02d), b(0x3c38b0ffc5af8ce1)],
    [b(0x3f8182f8343c9e61), b(0xbc2de95c6fadf8bb)],
    [b(0x3f66b9dacc2e40d0), b(0x3c07d2afb82825d1)],
    [b(0x3f4d9bd5c016a05a), b(0x3beafdd41ec7d841)],
    [b(0x3f335ade3d85cd0e), b(0xbbd5080702a55ab7)],
    [b(0x3f1961f2d2659b02), b(0x3bbf377d9fd7df3a)],
    [b(0x3f00b0946f97b203), b(0x3ba9ecb24ffa7674)],
    [b(0x3ee600ffd56f5733), b(0x3b82ffa0ff103bfd)],
    [b(0x3ecd160f5b944255), b(0xbb46f04901227877)],
    [b(0x3eb3401289d10771), b(0xbb3b2fca86443a23)],
    [b(0x3e9959dec69f88ed), b(0x3b31945258ad2d80)],
    [b(0x3e80ceb1d5fdcfdb), b(0xbb2e1bf43eb8d61f)],
    [b(0x3e6838cdbbcfd467), b(0xbaf948ada050fa52)],
    [b(0x3e519c71e9accac3), b(0x3ae74cb4459f6b90)],
    [b(0x3e2eb4678e3fcf16), b(0xbac66454030f804f)],
];
// END GENERATED ROOT_C_15

/// The center of the expansion 16 around a root of lgamma, as a triple-double.
// BEGIN GENERATED X0_16 from lgamma/lgamma.c x0 (tools/tables)
pub(super) const X0_16: [f64; 3] = [
    b(0x4023fffff6c0d7c0),
    b(0xbcc197cea8c42d7d),
    b(0xb967072c5a292198),
];
// END GENERATED X0_16

/// The double-double coefficients of the expansion 16 around a root of lgamma.
// BEGIN GENERATED ROOT_C_16 from lgamma/lgamma.c c (tools/tables)
pub(super) const ROOT_C_16: [[f64; 2]; 27] = [
    [b(0xc14baf7da5f3795d), b(0xbde16a79518c8367)],
    [b(0x4117f3e8791fa0d2), b(0xbdb2aec811c9609e)],
    [b(0xc0eba18befcaaa63), b(0xbd8d18c4e2604650)],
    [b(0x40c1ede14765dc0c), b(0x3d613bc952384f0f)],
    [b(0xc098d1a9ab5a5050), b(0xbd1904ee4f738385)],
    [b(0x4071e4d8c35d22cc), b(0xbcf3b56f0fecec54)],
    [b(0xc04a8a191db10900), b(0xbcc11eec467fa814)],
    [b(0x4024174f65ff8680), b(0x3ccc939d4bfd1404)],
    [b(0xbffee6d90f2332c7), b(0x3c83b18f44783de9)],
    [b(0x3fd80fd3420fba09), b(0x3c655812b31052fb)],
    [b(0xbfb2ecd481762eae), b(0xbc1d974aa28e0c70)],
    [b(0x3f8e04a0b28db4c5), b(0xbc2f0d1f410ed5c5)],
    [b(0xbf67f91af3f1200f), b(0x3c0da2dc770582dd)],
    [b(0x3f4342652fcfe1b6), b(0xbbd7744fdcaebcfa)],
    [b(0xbf1f1a88f796a348), b(0x3b5a8bb92c660ef4)],
    [b(0x3ef93a68769f8a0f), b(0xbb9f24bb59f0e5da)],
    [b(0xbed48af467f6d621), b(0x3b57948f005903ca)],
    [b(0x3eb0c92181e40e32), b(0x3b565951755e7adf)],
    [b(0xbe8b842459ce40bf), b(0x3b24503ca5bb9422)],
    [b(0x3e669db729e3b047), b(0xbb0c0423483dea32)],
    [b(0xbe42a3762889a1eb), b(0xbaec935e18265a70)],
    [b(0x3e1ec8fbfde50a33), b(0x3a698aa5e946ac0f)],
    [b(0xbdf95dcfae4547bc), b(0xba8c04aac4c4ba01)],
    [b(0x3dd4f21457a90c36), b(0xba7e01d7e3277c24)],
    [b(0xbdb26aacbe779418), b(0x3a3e6b067bac93ac)],
    [b(0x3d90c603e5994262), b(0x3a2d6144d3f2ef17)],
    [b(0xbd638f713b1343d3), b(0xba00c3eef336946b)],
];
// END GENERATED ROOT_C_16

/// The center of the expansion 17 around a root of lgamma, as a triple-double.
// BEGIN GENERATED X0_17 from lgamma/lgamma.c x0 (tools/tables)
pub(super) const X0_17: [f64; 3] = [
    b(0x40240000093f2777),
    b(0x3cb927b45d95e154),
    b(0x3950780c21b6e452),
];
// END GENERATED X0_17

/// The double-double coefficients of the expansion 17 around a root of lgamma.
// BEGIN GENERATED ROOT_C_17 from lgamma/lgamma.c c (tools/tables)
pub(super) const ROOT_C_17: [[f64; 2]; 27] = [
    [b(0x414baf825a0c63b2), b(0xbdc20323f1015cdf)],
    [b(0x4117f3ec8ae05f2e), b(0x3db2aec80d23ccb8)],
    [b(0x40eba192fa62a5c8), b(0xbd825660ae99a81c)],
    [b(0x40c1ede75ef431b0), b(0xbd6a691cbd9c9beb)],
    [b(0x4098d1b435ece20f), b(0x3d05b052a017c6d3)],
    [b(0x4071e4e1e218c99c), b(0x3d1775895e089534)],
    [b(0x404a8a28e596ccce), b(0xbceaa094ee6e63a1)],
    [b(0x4024175d0d35b3d4), b(0xbcc0cf2eb638feb3)],
    [b(0x3ffee6f0af10b985), b(0xbc97d3173e84c277)],
    [b(0x3fd80fe7b2913e68), b(0x3c758aa6aa5a2a1d)],
    [b(0x3fb2ece6307c7cb0), b(0x3c5812bbc72b9bf4)],
    [b(0x3f8e04bf4be02590), b(0x3c1b2fdc34bbffbe)],
    [b(0x3f67f9356d1f8f5d), b(0x3c0200577f2d649b)],
    [b(0x3f43427c173faa4e), b(0x3be963e715185901)],
    [b(0x3f1f1ab0995dd7aa), b(0xbb9982b6a256e922)],
    [b(0x3ef93a8ac07adde7), b(0x3b91938f0da933ad)],
    [b(0x3ed48b1212550a17), b(0xbb773810e7394dec)],
    [b(0x3eb0c93b2c55f9b3), b(0x3b4b11c8bd5d36ca)],
    [b(0x3e8b8450c2eb24f2), b(0x3acb77d60943d51a)],
    [b(0x3e669ddd961f0eb9), b(0x3af26555b649e2b9)],
    [b(0x3e42a39767b036bd), b(0xbadff547cf250c2c)],
    [b(0x3e1ec935873525f3), b(0xbab56d39c71ef428)],
    [b(0x3df95e014a90402e), b(0x3a7ff041edd80219)],
    [b(0x3dd4f23f078ebd25), b(0x3a622e3191f74383)],
    [b(0x3db26ad387c7d522), b(0xba40581274dbf440)],
    [b(0x3d90c628e2dc8b58), b(0x39e4473a911adb21)],
    [b(0x3d638f9f8f1d99a8), b(0xba06893c733787d0)],
];
// END GENERATED ROOT_C_17
