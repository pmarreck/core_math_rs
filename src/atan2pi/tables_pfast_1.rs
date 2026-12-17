// Correctly-rounded atan2pi function for two binary64 values.
//
// Copyright (c) 2023-2025 Paul Zimmermann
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
// ExNative translated these tables into Rust from src/binary64/atan2pi/atan2pi.c of CORE-MATH at the revision pinned in flake.nix.

//! The tables of the port of atan2pi/atan2pi.c.

use crate::b;

/// The table `Pfast` of atan2pi/atan2pi.c.
// BEGIN GENERATED PFAST_1 from atan2pi/atan2pi.c Pfast (tools/tables)
pub(super) const PFAST_1: [[f64; 10]; 30] = [
    [
        b(0x0000000000000000),
        b(0x0000000000000000),
        b(0x3ff0000000000000),
        b(0x0000000000000000),
        b(0x0000000000000000),
        b(0xbfd5555555555555),
        b(0x0000000000000000),
        b(0x3fc9999999992c29),
        b(0x0000000000000000),
        b(0xbfc249247c670632), // , 0, 0x1.c6e5d41706f0dp-4
    ], // i=0 71.798
    [
        b(0x3f97fee0184a5c36),
        b(0xbc343d22cd70f533),
        b(0x3feffb80a1e93b34),
        b(0xbc846d03098af947),
        b(0xbf97f9416c3bb28a),
        b(0xbfd5435ba7ac7b4b),
        b(0x3f97ef26a1277a3d),
        b(0x3fc963bcfff26a3b),
        b(0xbf97dfd6148d6a5b),
        b(0xbfc201e9fb0fd027),
    ], // i=1 62.976
    [
        b(0x3fa3fd65f169c9d9),
        b(0x3c26fc5a390a776c),
        b(0x3feff384e0187672),
        b(0xbc80ba36e06dfbca),
        b(0xbfa3f06922fd9dbe),
        b(0xbfd5238605d11307),
        b(0x3fa3d91a94508185),
        b(0x3fc904a9cf742939),
        b(0xbfa3b6f8b816234c),
        b(0xbfc183e25c225415),
    ], // i=2 63.019
    [
        b(0x3fabf8ddf139c444),
        b(0xbc48ad3c565de617),
        b(0x3fefe792b3ae6e73),
        b(0x3c8c468eda95f788),
        b(0xbfabd5510b2c113b),
        b(0xbfd4f40fde893214),
        b(0x3fab95b44f7aca20),
        b(0x3fc877aab2d771dc),
        b(0xbfab39bf8a4f8a7b),
        b(0xbfc0ca4b8b10bff0),
    ], // i=3 63.055
    [
        b(0x3fb1f86dbf082d59),
        b(0xbc40a6844090e290),
        b(0x3fefd7b301722b81),
        b(0xbc5b7c4b456d9f10),
        b(0xbfb1d2c5ee4e9bef),
        b(0xbfd4b55137eb84cd),
        b(0x3fb18fa7698d952e),
        b(0x3fc7bea5f9a87b2b),
        b(0xbfb12f82c7547b43),
        b(0xbfbfb24a1e8f998e),
    ], // i=4 63.101
    [
        b(0x3fb5f2324fd2d7b2),
        b(0x3c589f034812ae7c),
        b(0x3fefc3f18b549418),
        b(0x3c400afc5c42a070),
        b(0xbfb5adb99cdd91ac),
        b(0xbfd467bd93f8f73f),
        b(0x3fb53443bd1d3a39),
        b(0x3fc6dc1392d00dff),
        b(0xbfb487c8d1053674),
        b(0xbfbd6b208b39950d),
    ], // i=5 63.152
    [
        b(0x3fb9e94153cfdcf1),
        b(0x3c5a2814938690c5),
        b(0x3fefac5cdace3776),
        b(0xbc8c4388d05d39c0),
        b(0xbfb978c88054ac12),
        b(0xbfd40be2665b040e),
        b(0x3fb8b26b120d0147),
        b(0x3fc5d2ef98a24997),
        b(0xbfb79b51526f4a39),
        b(0xbfbacb56dcce4cf5),
    ], // i=6 63.218
    [
        b(0x3fbddd21701eba6e),
        b(0x3c5942d2aa4bb587),
        b(0x3fef9106266112ba),
        b(0x3c756a0454b4533a),
        b(0xbfbd315457777fe6),
        b(0xbfd3a26537a90d91),
        b(0x3fbc045a086b6955),
        b(0x3fc4a6aa4e4e7f6c),
        b(0xbfba6128dbb72b99),
        b(0xbfb7e0b919987108),
    ], // i=7 63.291
    [
        b(0x3fc0e6adccf40882),
        b(0xbc6d7826fb4da63b),
        b(0x3fef720132978bad),
        b(0x3c81b41823c3fdc2),
        b(0xbfc06a70011b812d),
        b(0xbfd32c01802fc580),
        b(0x3fbf24deb38dcd5c),
        b(0x3fc35b160baffcc4),
        b(0xbfbcd1f00d45f80d),
        b(0xbfb4ba41d5a77389),
    ], // i=8 63.373
    [
        b(0x3fc2dcbdb2fba1ff),
        b(0x3c58e4f6ab5e1a94),
        b(0x3fef4f642ee76e94),
        b(0x3c8138258ed07804),
        b(0xbfc23089b322f78e),
        b(0xbfd2a98645802708),
        b(0x3fc107b3349ac9d1),
        b(0x3fc1f453a05a7f64),
        b(0xbfbee7f64ad21f5a),
        b(0xbfb167aa665241c4),
    ], // i=9 63.473
    [
        b(0x3fc4d087a9da4f17),
        b(0x3c61ec34ee1b5804),
        b(0x3fef29478eeb3352),
        b(0x3c876602e96f901c),
        b(0xbfc3e9df6e36e67e),
        b(0xbfd21bd38700903d),
        b(0x3fc260043570b7fb),
        b(0x3fc076bdbe517f54),
        b(0xbfc04fa40112f2e7),
        b(0xbfabf1ec6d24067f),
    ], // i=10 63.584
    [
        b(0x3fc6c1d4898933d9),
        b(0xbc52a337ec184b44),
        b(0x3feeffc5e06cfb34),
        b(0xbc857d623c96a6df),
        b(0xbfc5956f0f53a44d),
        b(0xbfd183d78655a040),
        b(0x3fc399c6a6f83968),
        b(0x3fbdcda7fd1cfe9f),
        b(0xbfc0fad8c8089fe1),
        b(0xbfa4fc17bcce4393),
    ], // i=11 63.707
    [
        b(0x3fc8b06ee2879c29),
        b(0xbc611fb58ccc22b4),
        b(0x3feed2fb9ec57f51),
        b(0xbc83bfadbf20c9a6),
        b(0xbfc7324d58b40c4a),
        b(0xbfd0e28bf8b8a6ac),
        b(0x3fc4b3b98ee0d9b0),
        b(0x3fba924c1a7f8140),
        b(0xbfc1755afe4dcc0b),
        b(0xbf9c193045932f6f),
    ], // i=12 63.836
    [
        b(0x3fca9c231b403279),
        b(0x3c60e2051101d4b8),
        b(0x3feea30704157b4f),
        b(0x3c8b10a71f45d3b4),
        b(0xbfc8bfa6e285e227),
        b(0xbfd038f32e3900d0),
        b(0x3fc5acf7245187c4),
        b(0x3fb7447f06cb0afb),
        b(0xbfc1bfbdd3a7739c),
        b(0xbf8d01cb4c7be3a8),
    ], // i=13 63.985
    [
        b(0x3fcc84bf8a742e6e),
        b(0xbc5968989ac4b246),
        b(0x3fee7007d8e205ea),
        b(0x3c81964d0594119e),
        b(0xbfca3cc0c751a788),
        b(0xbfcf102a76f4427b),
        b(0x3fc684f3be1ad4f2),
        b(0x3fb3ed29cc3090d1),
        b(0xbfc1db5775367695),
        b(0xbf56491e54c130da),
    ], // i=14 64.151
    [
        b(0x3fce6a148e96ec4d),
        b(0x3c6860ad4159da26),
        b(0x3fee3a1f429bd423),
        b(0xbc85e7743342406e),
        b(0xbfcba8f90ce18a18),
        b(0xbfcda1fa63927e48),
        b(0x3fc73b7b53c7e3c2),
        b(0x3fb094e467695623),
        b(0xbfc1ca2e645cb80f),
        b(0x3f8618b376e792a8),
    ], // i=15 64.334
    [
        b(0x3fd025fa510665b6),
        b(0xbc7675a8ef337f35),
        b(0x3fee016f9196b776),
        b(0x3c8205573d9a13f8),
        b(0xbfcd03c6cb8472c3),
        b(0xbfcc296ce0dbfe5b),
        b(0x3fc7d0adb41cc5de),
        b(0x3faa87ad50b8da88),
        b(0xbfc18ee465a8217e),
        b(0x3f96a8e00f5842f0),
    ], // i=16 64.533
    [
        b(0x3fd1151a362431ca),
        b(0xbc74df150a9ed6ec),
        b(0x3fedc61c0ef1f116),
        b(0xbc8fbd1fd5c1e556),
        b(0xbfce4cba1681d227),
        b(0xbfcaa89431d9270d),
        b(0x3fc844f9995dc4e6),
        b(0x3fa4033ab3b632b9),
        b(0xbfc12c9e261d1c67),
        b(0x3fa0a78fc7f68ba7),
    ], // i=17 64.752
    [
        b(0x3fd2025567e47c96),
        b(0xbc6187a733e2fd4a),
        b(0x3fed8848caeb6c2a),
        b(0x3c820915bb96c5dc),
        b(0xbfcf837ba96c2702),
        b(0xbfc921795d35217d),
        b(0x3fc89916c80d4eeb),
        b(0x3f9b54d022444b7b),
        b(0xbfc0a6ea1928dc1c),
        b(0x3fa57245ecb178c3),
    ], // i=18 64.994
    [
        b(0x3fd2ed987a823cfe),
        b(0x3c6b8d2b39cce27a),
        b(0x3fed481a6c0fd782),
        b(0x3c82fb4656cb84c5),
        b(0xbfd053e62f5c1dd9),
        b(0xbfc79617d0ee4253),
        b(0x3fc8cdff6758c97c),
        b(0x3f8e271cb5a00f62),
        b(0xbfc001a6bd96adca),
        b(0x3fa9aafbde2911bf),
    ], // i=19 65.249
    [
        b(0x3fd3d6d129271134),
        b(0x3c71362914968139),
        b(0x3fed05b5ffb0304c),
        b(0xbc8faf67bf651fd2),
        b(0xbfd0dcc23a49e21f),
        b(0xbfc60859757088a3),
        b(0x3fc8e4e8c376e12e),
        b(0x3f6ac6b469cdc98f),
        b(0xbfbe81d29d13c3a6),
        b(0x3fad4bac43f65c1f),
    ], // i=20 65.563
    [
        b(0x3fd4bdee586890e7),
        b(0xbc6e50865cbcaeec),
        b(0x3fecc140cbfae3a7),
        b(0xbc3f5190b0998840),
        b(0xbfd15c4952b34cb0),
        b(0xbfc47a1337fb3d0c),
        b(0x3fc8df3ba9bbd359),
        b(0xbf7f213587a92bcb),
        b(0xbfbcd1c852733798),
        b(0x3fb028e79b3fee1a),
    ], // i=21 65.916
    [
        b(0x3fd5a2e0175e0f4e),
        b(0x3c713a6a91a764a8),
        b(0x3fec7ae0240b83ae),
        b(0xbc884929ee2f31d5),
        b(0xbfd1d27d8cdb4d8e),
        b(0xbfc2ed02114257eb),
        b(0x3fc8be8c8c875f84),
        b(0xbf923ffdc48e4c12),
        b(0xbfbafba2bf913442),
        b(0x3fb15ef7d9554d9b),
    ], // i=22 66.347
    [
        b(0x3fd685979f5fa6fe),
        b(0xbc425dc3c56dd1f0),
        b(0x3fec32b93e386c7f),
        b(0x3c757dc62db0dc40),
        b(0xbfd23f6b1ca84e60),
        b(0xbfc162c88a71566e),
        b(0x3fc884939a10b1dc),
        b(0xbf9c0182366f7a2c),
        b(0xbfb907b85c4fefcf),
        b(0x3fb249bf8e75e9c0),
    ], // i=23 66.846
    [
        b(0x3fd7660752817502),
        b(0xbc4dd53027530ca0),
        b(0x3febe8f10cd9e1fe),
        b(0xbc7a7f1300ae90b2),
        b(0xbfd2a327b0d161d9),
        b(0xbfbfb9d9803f90de),
        b(0x3fc83324ed94b28b),
        b(0xbfa2819be404dc45),
        b(0xbfb6fe1e7394650b),
        b(0x3fb2ec312a38b33a),
    ], // i=24 67.512
    [
        b(0x3fd84422b8df95d7),
        b(0x3c7d765e81bde4d3),
        b(0x3feb9dac19ba64d6),
        b(0xbc4ed559ae54f800),
        b(0xbfd2fdd1c390a5c1),
        b(0xbfbcb9adc0e99a34),
        b(0x3fc7cc28fdb88554),
        b(0xbfa69f39154faed7),
        b(0xbfb4e68876b64cd6),
        b(0x3fb34a4bf4351fd0),
    ], // i=25 68.56
    [
        b(0x3fd91fde7cd0c662),
        b(0x3c71073840f922f8),
        b(0x3feb510e6454751c),
        b(0xbc1785b026009280),
        b(0xbfd34f8fe3b081f3),
        b(0xbfb9c7a03f5e2ed9),
        b(0x3fc75195662609b2),
        b(0xbfaa57a8f2790cf3),
        b(0xbfb2c82d97c3a38b),
        b(0x3fb368f01ca8cfdd),
    ], // i=26 71.364
    [
        b(0x3fd9f93066168002),
        b(0xbc7c82391f85371e),
        b(0x3feb033b42f6e2c9),
        b(0xbc6ea710fd840c44),
        b(0xbfd3988ff8a7633e),
        b(0xbfb6e60439212c9f),
        b(0x3fc6c566252f4071),
        b(0xbfadaa48d15a6686),
        b(0xbfb0a9b468b4c4b3),
        b(0x3fb34d7ee0aa3766),
    ], // i=27 68.912
    [
        b(0x3fdad00f5422058b),
        b(0x3c7fc52e6394419c),
        b(0x3feab45546de51cf),
        b(0xbc5b70e27dffe780),
        b(0xbfd3d906844a38f8),
        b(0xbfb416ed5993cbed),
        b(0x3fc629976103382e),
        b(0xbfb04bd3325f188e),
        b(0xbfad2244b5868804),
        b(0x3fb2fe05131f0c40),
    ], // i=28 68.001
    [
        b(0x3fdba473378624a5),
        b(0x3c751a3a1ca24953),
        b(0x3fea647e2348d9a3),
        b(0xbc84f623cfe87868),
        b(0xbfd4112de46b4ca4),
        b(0xbfb15c3010e3d605),
        b(0x3fc5801fc2f29cae),
        b(0xbfb190b04c2a6b8a),
        b(0xbfa907a583abf58c),
        b(0x3fb280b0dde3049e),
    ], // i=29 67.537
];
// END GENERATED PFAST_1
