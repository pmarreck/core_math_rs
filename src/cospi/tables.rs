// Correctly-rounded cosine of binary64 value for angles in half-revolutions
//
// Copyright (c) 2023-2026 Alexei Sibidanov <sibid@uvic.ca>.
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
// ExNative translated these tables into Rust from src/binary64/cospi/cospi.c of CORE-MATH at the revision pinned in flake.nix.

//! The tables of the port of cospi/cospi.c.

use crate::b;

/// The table `Sn` of cospi/cospi.c.
// BEGIN GENERATED SN from cospi/cospi.c Sn (tools/tables)
pub(super) const SN: [[f64; 2]; 33] = [
    [b(0x0000000000000000), b(0x0000000000000000)],
    [b(0x3fa91f6600000000), b(0xbe1de44fd832257a)],
    [b(0x3fb917a6c0000000), b(0xbe0eb25ea0f138c7)],
    [b(0x3fc2c81060000000), b(0x3e3d1cc27444c003)],
    [b(0x3fc8f8b840000000), b(0xbe1cb2cfaa4da337)],
    [b(0x3fcf19f980000000), b(0xbe237a839542deef)],
    [b(0x3fd2940630000000), b(0xbe12a60fa574a369)],
    [b(0x3fd58f9a70000000), b(0x3e36ac7f73f84090)],
    [b(0x3fd87de2a0000000), b(0x3e3abaa58b469891)],
    [b(0x3fdb5d1010000000), b(0xbe387a8cff5264ea)],
    [b(0x3fde2b5d40000000), b(0xbe3fe4271387c9dc)],
    [b(0x3fe0738798000000), b(0x3e222ffed9697faf)],
    [b(0x3fe1c73b38000000), b(0x3e2ae68c86c9774a)],
    [b(0x3fe30ff800000000), b(0xbe38f47e58f7e631)],
    [b(0x3fe44cf328000000), b(0xbe37b7114f3fc4af)],
    [b(0x3fe57d6938000000), b(0xbe3b989b02eae413)],
    [b(0x3fe6a09e68000000), b(0xbe280c4336f74d05)],
    [b(0x3fe7b5df20000000), b(0x3e33557d76f0ac85)],
    [b(0x3fe8bc8068000000), b(0x3e38a8ba05a743da)],
    [b(0x3fe9b3e048000000), b(0xbdd8f17e98771434)],
    [b(0x3fea9b6628000000), b(0x3e20ea1a3033ec62)],
    [b(0x3feb728348000000), b(0xbe37348e1378d3e6)],
    [b(0x3fec38b2f0000000), b(0x3e280bdb0d23e9d1)],
    [b(0x3feced7af8000000), b(0xbe3e19c46879edaf)],
    [b(0x3fed906bd0000000), b(0xbe19ae573aea067c)],
    [b(0x3fee212108000000), b(0xbe384bc8da0298ee)],
    [b(0x3fee9f4158000000), b(0xbe239d225a27d387)],
    [b(0x3fef0a7ef8000000), b(0x3e3c9186b952c7ae)],
    [b(0x3fef6297d0000000), b(0xbdd1469faa77a357)],
    [b(0x3fefa75580000000), b(0xbe1eeb5d2bd05465)],
    [b(0x3fefd88da0000000), b(0x3e3e89292cf04139)],
    [b(0x3feff621e0000000), b(0x3e3bcb6bef1d421f)],
    [b(0x3ff0000000000000), b(0x0000000000000000)],
];
// END GENERATED SN

/// The table `Sm` of cospi/cospi.c.
// BEGIN GENERATED SM from cospi/cospi.c Sm (tools/tables)
pub(super) const SM: [[f64; 2]; 32] = [
    [b(0x0000000000000000), b(0x0000000000000000)],
    [b(0x3f59220000000000), b(0xbe354466e349ee53)],
    [b(0x3f6921f800000000), b(0x3e17d99497495d20)],
    [b(0x3f72d97800000000), b(0x3e017ccb5e27cb43)],
    [b(0x3f7921f000000000), b(0x3e2fcce00e23572d)],
    [b(0x3f7f6a6400000000), b(0x3e3f9a2a3c5885cf)],
    [b(0x3f82d96c00000000), b(0xbe3e35ed1fa23d22)],
    [b(0x3f85fda000000000), b(0x3e1bd602f04014c8)],
    [b(0x3f8921d200000000), b(0xbdd909c3dccf0e28)],
    [b(0x3f8c460000000000), b(0xbe0e1b7526ebf9f2)],
    [b(0x3f8f6a2a00000000), b(0xbe32a8cd06af94a2)],
    [b(0x3f91472700000000), b(0x3e0b5ae26618769e)],
    [b(0x3f92d93700000000), b(0xbe31073c40b25037)],
    [b(0x3f946b4400000000), b(0xbe3f80c5f9200607)],
    [b(0x3f95fd4d00000000), b(0x3e20fd5912ef3f57)],
    [b(0x3f978f5300000000), b(0x3e377727c10d8ca5)],
    [b(0x3f99215600000000), b(0xbe00b933040d8eb2)],
    [b(0x3f9ab35500000000), b(0xbe33abec0d92ae48)],
    [b(0x3f9c454f00000000), b(0x3e33394ec7229c28)],
    [b(0x3f9dd74600000000), b(0xbe3ce6d5319d653e)],
    [b(0x3f9f693700000000), b(0x3e28e8e7807f600b)],
    [b(0x3fa07d9200000000), b(0xbdc9eea00d71246d)],
    [b(0x3fa1468600000000), b(0xbe325e9f40a5121a)],
    [b(0x3fa20f7700000000), b(0x3e19d6238d09f231)],
    [b(0x3fa2d86580000000), b(0xbe14d75465d2f213)],
    [b(0x3fa3a15100000000), b(0xbe137bca0781d73a)],
    [b(0x3fa46a3980000000), b(0xbe20079e86eec954)],
    [b(0x3fa5331f00000000), b(0xbe3e222f8a75de87)],
    [b(0x3fa5fc0100000000), b(0xbe36b7995e4bb32d)],
    [b(0x3fa6c4df80000000), b(0xbdf41523e139c56b)],
    [b(0x3fa78dba80000000), b(0x3e32c3a342eb5f11)],
    [b(0x3fa8569200000000), b(0x3e35da89e0b235c0)],
];
// END GENERATED SM

/// The table `Cm` of cospi/cospi.c.
// BEGIN GENERATED CM from cospi/cospi.c Cm (tools/tables)
pub(super) const CM: [[f64; 2]; 32] = [
    [b(0x3ff0000000000000), b(0x0000000000000000)],
    [b(0x3feffffd88000000), b(0x3e061bb991af64f1)],
    [b(0x3feffff620000000), b(0x3e2621d01d2a6063)],
    [b(0x3fefffe9c8000000), b(0x3e38f17465de1773)],
    [b(0x3fefffd888000000), b(0xbe338bab6d94c71d)],
    [b(0x3fefffc250000000), b(0x3e16bb5dd7625bcd)],
    [b(0x3fefffa730000000), b(0xbe3b439d8a459600)],
    [b(0x3fefff8718000000), b(0x3e237ce2eec7251b)],
    [b(0x3fefff6218000000), b(0xbe2646d24a88970e)],
    [b(0x3fefff3828000000), b(0xbe39bb848bdb041e)],
    [b(0x3fefff0940000000), b(0x3e3e29de85718cc2)],
    [b(0x3feffed570000000), b(0x3e3cc695b5e89e49)],
    [b(0x3feffe9cb8000000), b(0xbe3da572f6a4bcca)],
    [b(0x3feffe5f08000000), b(0xbe30d43929b71f74)],
    [b(0x3feffe1c68000000), b(0x3e0c32ddd89aa147)],
    [b(0x3feffdd4d8000000), b(0x3e3fbc7a9242ccf3)],
    [b(0x3feffd8860000000), b(0x3e1099a19765595d)],
    [b(0x3feffd36f8000000), b(0xbe2dbaff3c93cdc4)],
    [b(0x3feffce0a0000000), b(0xbe38eacc3af7ac55)],
    [b(0x3feffc8558000000), b(0xbe3996f62d2df41d)],
    [b(0x3feffc2520000000), b(0xbe3071603e8582df)],
    [b(0x3feffbbff8000000), b(0x3e07e5454b8225e9)],
    [b(0x3feffb55e8000000), b(0xbe3ed0128d24b027)],
    [b(0x3feffae6e0000000), b(0x3e25569984bd1a7a)],
    [b(0x3feffa72f0000000), b(0xbda08a362d33736d)],
    [b(0x3feff9fa10000000), b(0x3dfa441ba9901fd5)],
    [b(0x3feff97c40000000), b(0x3e304600a0a95596)],
    [b(0x3feff8f988000000), b(0xbe3387d3a589fa3d)],
    [b(0x3feff871d8000000), b(0x3e36dc0ef98b1c67)],
    [b(0x3feff7e540000000), b(0x3e301907c4c59658)],
    [b(0x3feff753b8000000), b(0x3e38dc8b1e83ccff)],
    [b(0x3feff6bd48000000), b(0xbe2c4bbb2c348040)],
];
// END GENERATED CM

/// The table `Sn` of cospi/cospi.c.
// BEGIN GENERATED SN2 from cospi/cospi.c Sn (tools/tables)
pub(super) const SN2: [[f64; 2]; 33] = [
    [b(0x0000000000000000), b(0x0000000000000000)],
    [b(0x3fa91f65f10dd814), b(0xbc2912bd0d569a90)],
    [b(0x3fb917a6bc29b42c), b(0xbc3e2718d26ed688)],
    [b(0x3fc2c8106e8e613a), b(0x3c513000a89a11e0)],
    [b(0x3fc8f8b83c69a60b), b(0xbc626d19b9ff8d82)],
    [b(0x3fcf19f97b215f1b), b(0xbc642deef11da2c4)],
    [b(0x3fd294062ed59f06), b(0xbc75d28da2c4612d)],
    [b(0x3fd58f9a75ab1fdd), b(0xbc1efdc0d58cf620)],
    [b(0x3fd87de2a6aea963), b(0xbc672cedd3d5a610)],
    [b(0x3fdb5d1009e15cc0), b(0x3c65b362cb974183)],
    [b(0x3fde2b5d3806f63b), b(0x3c5e0d891d3c6841)],
    [b(0x3fe073879922ffee), b(0xbc8a5a014347406c)],
    [b(0x3fe1c73b39ae68c8), b(0x3c8b25dd267f6600)],
    [b(0x3fe30ff7fce17035), b(0xbc6efcc626f74a6f)],
    [b(0x3fe44cf325091dd6), b(0x3c68076a2cfdc6b3)],
    [b(0x3fe57d69348ceca0), b(0xbc875720992bfbb2)],
    [b(0x3fe6a09e667f3bcd), b(0xbc8bdd3413b26456)],
    [b(0x3fe7b5df226aafaf), b(0xbc70f537acdf0ad7)],
    [b(0x3fe8bc806b151741), b(0xbc82c5e12ed1336d)],
    [b(0x3fe9b3e047f38741), b(0xbc830ee286712474)],
    [b(0x3fea9b66290ea1a3), b(0x3c39f630e8b6dac8)],
    [b(0x3feb728345196e3e), b(0xbc8bc69f324e6d61)],
    [b(0x3fec38b2f180bdb1), b(0xbc76e0b1757c8d07)],
    [b(0x3feced7af43cc773), b(0xbc5e7b6bb5ab58ae)],
    [b(0x3fed906bcf328d46), b(0x3c7457e610231ac2)],
    [b(0x3fee212104f686e5), b(0xbc8014c76c126527)],
    [b(0x3fee9f4156c62dda), b(0x3c8760b1e2e3f81e)],
    [b(0x3fef0a7efb9230d7), b(0x3c752c7adc6b4989)],
    [b(0x3fef6297cff75cb0), b(0x3c7562172a361fd3)],
    [b(0x3fefa7557f08a517), b(0xbc87a0a8ca13571f)],
    [b(0x3fefd88da3d12526), b(0xbc887df6378811c7)],
    [b(0x3feff621e3796d7e), b(0xbc6c57bc2e24aa15)],
    [b(0x3ff0000000000000), b(0x0000000000000000)],
];
// END GENERATED SN2

/// The table `Sm` of cospi/cospi.c.
// BEGIN GENERATED SM2 from cospi/cospi.c Sm (tools/tables)
pub(super) const SM2: [[f64; 2]; 32] = [
    [b(0x0000000000000000), b(0x0000000000000000)],
    [b(0x3f5921faaee6472e), b(0xbbfee52e284a9df8)],
    [b(0x3f6921f8becca4ba), b(0x3c02ba407bcab5b2)],
    [b(0x3f72d97822f996bc), b(0x3c13e5a15ed6aa3e)],
    [b(0x3f7921f0fe670071), b(0x3bfab967fe6b7a9b)],
    [b(0x3f7f6a65f9a2a3c6), b(0xbc1de8c48783f3ae)],
    [b(0x3f82d96b0e509703), b(0xbc01e9131ff52dc9)],
    [b(0x3f85fda037ac05e1), b(0xbc2ff59bf4b574ee)],
    [b(0x3f8921d1fcdec784), b(0x3c29878ebe836d9d)],
    [b(0x3f8c45ffe1e48ad9), b(0x3c04060e4bd32e79)],
    [b(0x3f8f6a296ab997cb), b(0xbc2f2943d8fe7033)],
    [b(0x3f9147270dad7133), b(0x3c08769e00e01800)],
    [b(0x3f92d936bbe30efd), b(0x3c2b5f91ee371d64)],
    [b(0x3f946b4381fce81b), b(0x3c3ff9f89fb65be3)],
    [b(0x3f95fd4d21fab226), b(0xbc20c0a91c37851c)],
    [b(0x3f978f535ddc9f04), b(0x3c2b194ad9b1aa97)],
    [b(0x3f992155f7a3667e), b(0xbbfb1d63091a0130)],
    [b(0x3f9ab354b1504fca), b(0xbc32ae47937cbdd3)],
    [b(0x3f9c454f4ce53b1d), b(0xbc3d63d7fef0e36c)],
    [b(0x3f9dd7458c64ab3a), b(0xbc3d653df3fcc281)],
    [b(0x3f9f693731d1cf01), b(0xbbd3fe9bc66286c7)],
    [b(0x3fa07d91ff984580), b(0xbc3ae248da7a9007)],
    [b(0x3fa14685db42c17f), b(0xbc42890d277cb974)],
    [b(0x3fa20f770ceb11c7), b(0xbc4ec1b9d46693b1)],
    [b(0x3fa2d865759455cd), b(0x3c2686f65ba93ac0)],
    [b(0x3fa3a150f6421afc), b(0x3c3f8a318ba775fd)],
    [b(0x3fa46a396ff86179), b(0x3c2136ac00fa2da9)],
    [b(0x3fa5331ec3bba0eb), b(0x3c2442f2a9dac128)],
    [b(0x3fa5fc00d290cd43), b(0x3c4a2669a693a8e1)],
    [b(0x3fa6c4df7d7d5b84), b(0xbc339c56a9bd0a9b)],
    [b(0x3fa78dbaa5874686), b(0xbc34a0ef4035c29c)],
    [b(0x3fa856922bb513c1), b(0x3c491adfd607cb2b)],
];
// END GENERATED SM2

/// The table `Cm` of cospi/cospi.c.
// BEGIN GENERATED CM2 from cospi/cospi.c Cm (tools/tables)
pub(super) const CM2: [[f64; 2]; 32] = [
    [b(0x0000000000000000), b(0x0000000000000000)],
    [b(0x3eb3bd3c88cdca13), b(0x3b5874628d2b6835)],
    [b(0x3ed3bd3bc5fc5ab4), b(0xbb48a1bebf665cef)],
    [b(0x3ee634e1d173443d), b(0x3b6198ff5804d8dc)],
    [b(0x3ef3bd38bab6d94c), b(0x3b9c73be2184804e)],
    [b(0x3efed7a51288a277), b(0xbb9bcd47bf19555b)],
    [b(0x3f0634da1cec522d), b(0xbba3fff35c1bdb61)],
    [b(0x3f0e39b20c7444e3), b(0x3baae49f0be31e8c)],
    [b(0x3f13bd2c8da49511), b(0x3ba70df810bcc0e2)],
    [b(0x3f18fb66ee122f6c), b(0x3b9079ff34bffa7e)],
    [b(0x3f1ed7875885ea3a), b(0xbba983278baa11c2)],
    [b(0x3f22a8c672d4942f), b(0xbbbe4938f661aa14)],
    [b(0x3f2634bb4ae5ed49), b(0x3bce64c904cc8156)],
    [b(0x3f2a0fa1a872536e), b(0x3bbf7469ecc1331f)],
    [b(0x3f2e3978f34889d9), b(0x3bc5eb897cdc1b0d)],
    [b(0x3f31592043856dbd), b(0x3bc9865d9cdc3744)],
    [b(0x3f33bcfbd9979a27), b(0xbbd595d548d9a586)],
    [b(0x3f36484edd7f9e4a), b(0xbbb91df31aaa6f7f)],
    [b(0x3f38fb18eacc3af8), b(0xbbd4eaa508eec2b7)],
    [b(0x3f3bd55996f62d2e), b(0xbba7c51f7d8f9f71)],
    [b(0x3f3ed71071603e86), b(0xbbdf4827ccb50b62)],
    [b(0x3f41001e81abab48), b(0xbbd12f4a2e3616d5)],
    [b(0x3f42a86f68094692), b(0x3be604e1f8f76c27)],
    [b(0x3f44647aaa599ed1), b(0xbbe1a79a86fb8ff5)],
    [b(0x3f46344004228d8b), b(0x3be33736c96557c9)],
    [b(0x3f4817bf2ddf22b3), b(0x3befc0555a81d729)],
    [b(0x3f4a0ef7dcffafab), b(0x3be54d46b817bca4)],
    [b(0x3f4c19e9c3e9d2c5), b(0xbb970a980659e790)],
    [b(0x3f4e389491f8833a), b(0x3bec7313beeab883)],
    [b(0x3f50357bf9be0ecf), b(0xbbf965827f33d907)],
    [b(0x3f515889c8dd385f), b(0x3bc98094fab77b42)],
    [b(0x3f52857389776587), b(0xbbfbfdfce09aea7b)],
];
// END GENERATED CM2
