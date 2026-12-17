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
// BEGIN GENERATED PFAST_2 from atan2pi/atan2pi.c Pfast (tools/tables)
pub(super) const PFAST_2: [[f64; 10]; 30] = [
    [
        b(0x3fdc76550aad71f9),
        b(0xbc774acc61ee02c1),
        b(0x3fea13d6977fc070),
        b(0xbc86c52248551401),
        b(0xbfd441459682eef9),
        b(0xbfad6ec52b58dec2),
        b(0x3fc4caeb7248540a),
        b(0xbfb2a50380bfa7de),
        b(0xbfa50ce1c6b4bec7),
        b(0x3fb1dbd61de8c0ba),
    ], // i=30 67.248
    [
        b(0x3fdd45aec9ec862b),
        b(0x3c6895ce7f329bb8),
        b(0x3fe9c27e5bcb52c7),
        b(0xbc892fab46b4bc48),
        b(0xbfd469917f43c00b),
        b(0xbfa853bcf9f19d52),
        b(0x3fc40bd7b3cdb116),
        b(0xbfb38a7c5ad9949a),
        b(0xbfa139ed999abe43),
        b(0x3fb115c0be05198f),
    ], // i=31 67.125
    [
        b(0x3fde127b6b0744b0),
        b(0xbc52acd0fdf79750),
        b(0x3fe97094113dcc5a),
        b(0xbc842a9795ad7bf2),
        b(0xbfd48a5937beb903),
        b(0xbfa36985a7f2a7e7),
        b(0x3fc344af2efd8fe9),
        b(0xbfb44321a6832a33),
        b(0xbf9b2ac3a28b25a8),
        b(0x3fb034919aa579fd),
    ], // i=32 66.992
    [
        b(0x3fdedcb6d43f8435),
        b(0xbc5fc59394a45038),
        b(0x3fe91e35343c31e5),
        b(0xbc8fd869c730b292),
        b(0xbfd4a3e7617d19c1),
        b(0xbf9d63da9b55cdfb),
        b(0x3fc27726d650bc45),
        b(0xbfb4d1415c94be5c),
        b(0xbf944909d78793fc),
        b(0x3fae7c528f25edad),
    ], // i=33 66.936
    [
        b(0x3fdfa45dd3029259),
        b(0xbc7ca45f1fa0d73d),
        b(0x3fe8cb7e11a6de80),
        b(0x3c60f9692effe0dc),
        b(0xbfd4b68902b948ab),
        b(0xbf945caf821fcd46),
        b(0x3fc1a4db6d27b1c0),
        b(0xbfb537613e0921ab),
        b(0xbf8bad8045dcc6dc),
        b(0x3fac7018191d5cee),
    ], // i=34 66.898
    [
        b(0x3fe034b709250488),
        b(0x3c78fac2baf4d23c),
        b(0x3fe87889be7f594b),
        b(0xbc753b0c2ce0703c),
        b(0xbfd4c28ceba4afa2),
        b(0xbf877f13846db057),
        b(0x3fc0cf4fa3350aa7),
        b(0xbfb57830580a9d19),
        b(0xbf7f6688bd6287d1),
        b(0x3faa4eae2b3ff364),
    ], // i=35 66.895
    [
        b(0x3fe095f30861a590),
        b(0xbc712092ac4be3c2),
        b(0x3fe8257211e5c14d),
        b(0xbc7e04ad62f66a7c),
        b(0xbfd4c84325709c22),
        b(0xbf6c6d748a0dc543),
        b(0x3fbfefd5770e2195),
        b(0xbfb596799b15125e),
        b(0xbf62aa4bf9d8faca),
        b(0x3fa82163e6e4ba59),
    ], // i=36 66.885
    [
        b(0x3fe0f5e28b67e295),
        b(0x3be551bae3a62c00),
        b(0x3fe7d24fa145af59),
        b(0xbc83cc5eac00191c),
        b(0xbfd4c7fc6b9bdb53),
        b(0x3f70e125c729c9cc),
        b(0x3fbe3fef677f1b61),
        b(0xbfb59517a3df2d2f),
        b(0x3f65a509ce09c43c),
        b(0x3fa5f093d570a5d7),
    ], // i=37 66.914
    [
        b(0x3fe154859637646a),
        b(0xbc84b9f306460338),
        b(0x3fe77f39be88c85e),
        b(0xbc6aaf11fb18ce30),
        b(0xbfd4c209afd6bf07),
        b(0x3f8724c7fc557881),
        b(0x3fbc9149be5b80f4),
        b(0xbfb576e9c8b006c6),
        b(0x3f7d10ab85893e9f),
        b(0x3fa3c397326ee689),
    ], // i=38 67.0
    [
        b(0x3fe1b1dc87904285),
        b(0xbc621c74a82081f8),
        b(0x3fe72c4678244c5a),
        b(0x3c888680c34729b8),
        b(0xbfd4b6bba8a3ca51),
        b(0x3f928136c8a3dec7),
        b(0x3fbae607d1bed1bf),
        b(0xbfb53eca7421fcc8),
        b(0x3f86b5bcf0c5a74d),
        b(0x3fa1a0c6c335db5f),
    ], // i=39 67.064
    [
        b(0x3fe20de813e823b2),
        b(0xbc879150b1e4ba34),
        b(0x3fe6d98a9ad6a3fd),
        b(0xbc8086a79e3d623c),
        b(0xbfd4a6626ab4a7be),
        b(0x3f9905d942e6e222),
        b(0x3fb940145f3bf389),
        b(0xbfb4ef86cd4bd336),
        b(0x3f8df72235053ff2),
        b(0x3f9f1b09ca16a18f),
    ], // i=40 67.101
    [
        b(0x3fe268a940696da6),
        b(0x3c5d1712f5892ea0),
        b(0x3fe68719b4ea3592),
        b(0xbc7eda97644d9e40),
        b(0xbfd4914d0ce1509c),
        b(0x3f9f21d69cbf84c5),
        b(0x3fb7a122ddea78bb),
        b(0xbfb48bd7a5e32406),
        b(0x3f922a2e0cff193b),
        b(0x3f9b1c922511e4b9),
    ], // i=41 67.218
    [
        b(0x3fe2c2215e024466),
        b(0xbc44b0c8f62b1900),
        b(0x3fe635061ad38da0),
        b(0xbc680680c9cf6f14),
        b(0xbfd477c9567a666f),
        b(0x3fa26b901535afac),
        b(0x3fb60ab15199ab1d),
        b(0xbfb4165ba0e867b0),
        b(0x3f94eb7a8220d45e),
        b(0x3f974d4381fbabb3),
    ], // i=42 67.326
    [
        b(0x3fe31a52048874be),
        b(0x3c840d189f2ee18f),
        b(0x3fe5e360ed021586),
        b(0x3c869f2a21c9feb7),
        b(0xbfd45a23779f86e0),
        b(0x3fa5140026af96e8),
        b(0x3fb47e0a87340407),
        b(0xbfb39192806876a6),
        b(0x3f9744f21ca1f0ed),
        b(0x3f93b2a773dcf1c3),
    ], // i=43 67.434
    [
        b(0x3fe3713d0df6c504),
        b(0xbc54f4269e273520),
        b(0x3fe5923a1ebc184f),
        b(0x3c829b1cfdb4f9a3),
        b(0xbfd438a5cb2e9ce4),
        b(0x3fa78b86fb7fa92a),
        b(0x3fb2fc48a4610bc3),
        b(0xbfb2ffd9844859a4),
        b(0x3f993c9299bf0eef),
        b(0x3f9050c38bb39dc4),
    ], // i=44 67.52
    [
        b(0x3fe3c6e491c78dc5),
        b(0xbc8e13ed2a5d45d7),
        b(0x3fe541a07de0a269),
        b(0x3c8b8bebc3ed16df),
        b(0xbfd41398a1d19515),
        b(0x3fa9d3906bbd6c7e),
        b(0x3fb18657f5b9a323),
        b(0xbfb26368c2f18148),
        b(0x3f9ad8bb799ea9ad),
        b(0x3f8a549e420d726e),
    ], // i=45 67.67
    [
        b(0x3fe41b4ae06fea41),
        b(0x3c63d76dfc23f7cc),
        b(0x3fe4f1a1bb6bcc2c),
        b(0x3c5c6b642e1e7fb8),
        b(0xbfd3eb4215a4137a),
        b(0x3fabeda3230c472b),
        b(0x3fb01cf9e938129b),
        b(0xbfb1be5162614e50),
        b(0x3f9c20034712fc2e),
        b(0x3f848195f05a1767),
    ], // i=46 67.845
    [
        b(0x3fe46e727efe4716),
        b(0xbc639a66128d8d94),
        b(0x3fe4a24a749c2a47),
        b(0xbc8fa101393d28bd),
        b(0xbfd3bfe5e5e27a17),
        b(0x3faddb5b75f1883f),
        b(0x3fad8190485a4ae4),
        b(0xbfb1127c985c22e9),
        b(0x3f9d191d19f76cd6),
        b(0x3f7e52c665933c20),
    ], // i=47 67.967
    [
        b(0x3fe4c05e22de94e5),
        b(0xbc8c0a7876d92182),
        b(0x3fe453a63c9a6560),
        b(0x3c77a2109be32f3e),
        b(0xbfd391c55a0e5b2e),
        b(0x3faf9e669adee0aa),
        b(0x3faae46f4c987cf1),
        b(0xbfb061ab5816a7d9),
        b(0x3f9dcabb523d989d),
        b(0x3f7496609b765f54),
    ], // i=48 68.158
    [
        b(0x3fe51110adc5ed81),
        b(0x3c723e544f123c74),
        b(0x3fe405bfa6864f90),
        b(0xbc742079a05f01c2),
        b(0xbfd3611f2bf1f7f5),
        b(0x3fb09c3f23e21ce6),
        b(0x3fa86337da4370f0),
        b(0xbfaf5aed2999d562),
        b(0x3f9e3b7d41231f7d),
        b(0x3f6792d968639b3e),
    ], // i=49 68.32
    [
        b(0x3fe5608d29c70c34),
        b(0x3c8993d4d48d4c64),
        b(0x3fe3b8a04fcf28c3),
        b(0xbc46cd902188a2b0),
        b(0xbfd32e2f77ec4f07),
        b(0x3fb155b259c3bdcb),
        b(0x3fa5fe541ab2f4be),
        b(0xbfadeea00310582d),
        b(0x3f9e71d7fcc13a9e),
        b(0x3f4f26ee3bf73aa4),
    ], // i=50 68.482
    [
        b(0x3fe5aed6c5909517),
        b(0x3c87316328459e0c),
        b(0x3fe36c50eabf19f5),
        b(0x3c70cc4c93703de0),
        b(0xbfd2f92fb2f12233),
        b(0x3fb1fc707cc3a4f1),
        b(0x3fa3b5f771b1f717),
        b(0xbfac81067056654d),
        b(0x3f9e74056742f532),
        b(0xbf4903173f4bde0f),
    ], // i=51 68.704
    [
        b(0x3fe5fbf0d0d5cc4a),
        b(0xbc5b4b798f4fbec0),
        b(0x3fe320d949243ad8),
        b(0xbc8ce85c7f0fa608),
        b(0xbfd2c256a5abec3b),
        b(0x3fb2915dee25a8dc),
        b(0x3fa18a2454c6953e),
        b(0xbfab146e66e27042),
        b(0x3f9e47fdb0d64c7f),
        b(0xbf62a1b98c2588d3),
    ], // i=52 68.86
    [
        b(0x3fe647deb8e20b90),
        b(0xbc5ec8dab63b69e0),
        b(0x3fe2d6406703b033),
        b(0x3c8708a19f93d965),
        b(0xbfd289d86c39acff),
        b(0x3fb3155e71da9610),
        b(0x3f9ef563c48c8564),
        b(0xbfa9aae01264d404),
        b(0x3f9df36b4f1dc171),
        b(0xbf6d706f26a461ae),
    ], // i=53 69.101
    [
        b(0x3fe692a40556fb6a),
        b(0x3c8d94deb733f4d1),
        b(0x3fe28c8c75459603),
        b(0x3c8b1a4041ee5c3d),
        b(0xbfd24fe679f37471),
        b(0x3fb38953e931c5d6),
        b(0x3f9b0ea25ecadccc),
        b(0xbfa84621a8d1bd9d),
        b(0x3f9d7b9f5da3a6a7),
        b(0xbf7363048a9835a4),
    ], // i=54 69.272
    [
        b(0x3fe6dc44551553af),
        b(0xbc5bf77d69309b90),
        b(0x3fe243c2e44a7335),
        b(0xbc667984277b50a8),
        b(0xbfd214afa0ca68db),
        b(0x3fb3ee1d36c0ca2c),
        b(0x3f975f248d7f0eb6),
        b(0xbfa6e7bb80f6dcf9),
        b(0x3f9ce59773e3cab1),
        b(0xbf775e26f9f73c56),
    ], // i=55 69.465
    [
        b(0x3fe724c35b4fae7b),
        b(0x3c594999582417c8),
        b(0x3fe1fbe86e5ce35d),
        b(0x3c81004ba833cb2d),
        b(0xbfd1d8601bbd70fb),
        b(0x3fb4449548f48af0),
        b(0x3f93e5d1a74014ba),
        b(0xbfa590fc513ec22e),
        b(0x3f9c35f24540e3d9),
        b(0xbf7ab6d2714ad386),
    ], // i=56 69.685
    [
        b(0x3fe76c24dcc6c6c0),
        b(0x3c819537fcda06bd),
        b(0x3fe1b50121f3f28c),
        b(0xbc45870c87915b80),
        b(0xbfd19b219bf87a48),
        b(0x3fb48d9248a59eb2),
        b(0x3f90a160eeaeecdb),
        b(0xbfa442fd816a4747),
        b(0x3f9b70f3c89b3e69),
        b(0xbf7d7a2d1bed21d1),
    ], // i=57 70.196
    [
        b(0x3fe7b26cad2e50fe),
        b(0xbc8ce7feba9dfb12),
        b(0x3fe16f106bbc577a),
        b(0xbc7d1017b25ea348),
        b(0xbfd15d1b58355b63),
        b(0x3fb4c9e4e8fdd57e),
        b(0x3f8b20c320c71d8b),
        b(0xbfa2fea77c1c2d16),
        b(0x3f9a9a815ca7ddc1),
        b(0xbf7fb541bbd413c8),
    ], // i=58 70.555
    [
        b(0x3fe7f79eacb97898),
        b(0x3c8fd5d89e91d0dd),
        b(0x3fe12a1920604825),
        b(0xbc5ccfd3cccb4938),
        b(0xbfd11e721dfe6ba7),
        b(0x3fb4fa57d5fcbb8d),
        b(0x3f856283e9b7e061),
        b(0xbfa1c4b5f1374fd3),
        b(0x3f99b6293a72088c),
        b(0xbf80ba5a5b74340e),
    ], // i=59 70.763
];
// END GENERATED PFAST_2
