//! The special inputs of the functions whose C has a table of exceptional cases (sinh to erfc): the
//! arguments of the table, and their neighborhoods.

use super::near_one;
use crate::around;

/// The arguments of the table of exceptional cases of sinh.
const SINH_DATABASE: [u64; 51] = [
    0x3fd36430_3e1ad8f6,
    0x3fd4169f_234f23b9,
    0x3fd616cc_75d49226,
    0x3fdae377_3250e7d2,
    0x3fdb7efa_91915c95,
    0x3fdd6803_9861ab53,
    0x3fde90f1_6eb88c09,
    0x3fea3fc7_e4dd47d1,
    0x3feaa3b6_49a96091,
    0x3fec1387_6341b62e,
    0x3ff2f5d3_b178914a,
    0x3ff3ffc1_2b81cbc2,
    0x3ff44f65_dff00782,
    0x3ff7346e_3c591a14,
    0x3ffb6e2c_73f41415,
    0x3ffdc505_9d4e507d,
    0x3fff737f_1e8378c7,
    0x40033596_40329982,
    0x40058a4f_f5adac35,
    0x4008c0a2_6d055288,
    0x400bc3c2_d0c95f52,
    0x4020a19a_ebb51e90,
    0x4023eb8f_61734227,
    0x40243a81_752eabe7,
    0x40316369_cd53bb69,
    0x40320e29_ea8b51e2,
    0x40392a5c_27afbe82,
    0x403a1e4f_11b513d7,
    0x403c089f_cf166171,
    0x403e42a9_8b3a0be5,
    0x40404db5_2248cbb8,
    0x40421bc0_21eeb97e,
    0x40439fc4_d3bb7110,
    0x4043c895_d86e96c9,
    0x404e07e7_1bfcf06f,
    0x404f7216_c4b435c9,
    0x4056474c_604cc0d7,
    0x4057a60e_e15e3e9d,
    0x4061f0da_93354198,
    0x40654cd1_fea7663a,
    0x406556c6_78d5e976,
    0x4067945e_34b18a9a,
    0x4072da9e_5e6af0b0,
    0x40754ceb_a01331d5,
    0x4079e7b6_43238a14,
    0x407c7206_c1b753e4,
    0x407d6479_eba7c971,
    0x407eb991_4d4ac1c8,
    0x4080bc04_af1b09f5,
    0x40826ee1_a46d8c8b,
    0x4084a869_881f72ac,
];

/// The exceptional cases of sinh, which its accurate path looks up.
pub fn sinh_extra(inputs: &mut Vec<u64>) {
    for bits in SINH_DATABASE {
        around(inputs, bits, 4);
    }
}

/// The arguments of the table of exceptional cases of cosh.
const COSH_DATABASE: [u64; 21] = [
    0x3fb9a5e3_cbe1985e,
    0x3fc52a11_832e847d,
    0x3fcbf030_5e2c6c37,
    0x3fd17326_ffc09f68,
    0x3fd3d27b_f16d8bdb,
    0x3fe03923_f2b47c07,
    0x3fea6031_cd5f93ba,
    0x3ff104b6_48f113a1,
    0x3ff15857_20f35cd9,
    0x3ffe9cc7_ed2e1a7e,
    0x40043180_ea854696,
    0x40172581_1dcf6782,
    0x4025afd5_6f7d565b,
    0x402759a2_ad4c4d56,
    0x4027fce9_5ea5c653,
    0x403743d5_609348ac,
    0x404e07e7_1bfcf06f,
    0x4056474c_604cc0d7,
    0x40654cd1_fea7663a,
    0x4072da9e_5e6af0b0,
    0x407d6479_eba7c971,
];

/// The exceptional cases of cosh, which its accurate path looks up.
pub fn cosh_extra(inputs: &mut Vec<u64>) {
    for bits in COSH_DATABASE {
        around(inputs, bits, 4);
    }
}

/// The arguments of the table of exceptional cases of tanh.
const TANH_DATABASE: [u64; 12] = [
    0x3fcac343_b179fec4,
    0x3fd00764_a988bf73,
    0x3fd17d1e_8a63711f,
    0x3fd291c6_01a05276,
    0x3fd36f33_d51c264d,
    0x3fd43eae_a23649c3,
    0x3fdd88d7_550b2826,
    0x3fde611a_a58ab608,
    0x3fe01efe_7ac8c15d,
    0x3fe1005e_c0bccabb,
    0x3fe33dfe_b0fa4bfe,
    0x3fe49f24_ac5cac35,
];

/// The exceptional cases of tanh, which its accurate path looks up.
pub fn tanh_extra(inputs: &mut Vec<u64>) {
    for bits in TANH_DATABASE {
        around(inputs, bits, 4);
    }
}

/// The arguments of the table of exceptional cases of atanh.
const ATANH_DATABASE: [u64; 2] = [0x3fd2dbb7_b1c91363, 0x3fdc493d_c899e4a5];

/// The exceptional cases of atanh, which its accurate path looks up.
pub fn atanh_extra(inputs: &mut Vec<u64>) {
    // The neighborhood of 1, where the quotient (1+x)/(1-x) is large.
    around(inputs, 0x3fef_ffff_ffff_ffff, 100_000);
    for bits in ATANH_DATABASE {
        around(inputs, bits, 4);
    }
}

/// The arguments of the table of exceptional cases of asinh.
const ASINH_DATABASE: [u64; 35] = [
    0x3fd00f94_76450863,
    0x3fd1f0a7_9315b287,
    0x3fd2b961_8ff7acb7,
    0x3fd389ef_683f3aa7,
    0x3fd3b07e_0c779dda,
    0x3fd48441_df33b6d3,
    0x3fd687bd_068c1c1e,
    0x3fd8740c_4453a056,
    0x3fd891ac_da11167e,
    0x3fdbafc3_479fc9cc,
    0x3fdc5986_9f17b483,
    0x3fdc8be8_79787986,
    0x3fde73b4_6abb01e1,
    0x3fded623_6da268b0,
    0x3fdf399e_bafc1951,
    0x3fdf7097_5ab0d471,
    0x3fdfbdd4_a37760b7,
    0x3fdfee72_efb4bfdd,
    0x3fe02339_d6bdb741,
    0x3fe09e7c_831b1a23,
    0x3fe16d32_c862fc3b,
    0x3fe85795_4132083d,
    0x3fe8a5c3_b60f7e11,
    0x3fe9740e_b419dd04,
    0x3fea16d9_cc06011a,
    0x3febb635_be2213d1,
    0x3fed4b21_ebf542f0,
    0x3ff7b851_6ffd2406,
    0x3ff9295b_9116e2e2,
    0x3fffedc6_5e327140,
    0x40057e37_7b3f0b4b,
    0x4026056b_06a21918,
    0x403843e1_b5e5979c,
    0x409fee8f_69c4cd25,
    0x4170fbc6_c02b1c90,
];

/// The exceptional cases of asinh, which its accurate path looks up.
pub fn asinh_extra(inputs: &mut Vec<u64>) {
    for bits in ASINH_DATABASE {
        around(inputs, bits, 4);
    }
}

/// The arguments of the table of exceptional cases of acosh.
const ACOSH_DATABASE: [u64; 7] = [
    0x3ff5bff0_41b260fe,
    0x3ff9efdc_a62b700a,
    0x3ffa5bf3_acfde4b2,
    0x40645ea1_60ddc71f,
    0x4092a686_e4b567ce,
    0x40ecb62e_ec26bd78,
    0x40f3bf80_09648dc0,
];

/// The exceptional cases of acosh, which its accurate path looks up.
pub fn acosh_extra(inputs: &mut Vec<u64>) {
    // Just above 1, where the argument of the square root is a difference.
    around(inputs, 0x3ff0_0000_0000_0000, 500_000);
    for bits in ACOSH_DATABASE {
        around(inputs, bits, 4);
    }
}

/// The powers of ten and their neighbors, where log10 is exact (10^n for
/// n up to 22 are the C's special cases) or close to exact, and the
/// neighborhood of 1.
pub fn log10_extra(inputs: &mut Vec<u64>) {
    for n in -323..=308 {
        let power: f64 = format!("1e{n}").parse().unwrap();
        around(inputs, power.to_bits(), 4);
    }
    near_one(inputs);
}

/// The arguments of the table of exceptional cases of erf.
const ERF_DATABASE: [u64; 171] = [
    0x3c28430f_efa15cea,
    0x3c288693_8a44becb,
    0x3c28ca17_24e820ac,
    0x3c38430f_efa15cea,
    0x3c388693_8a44becb,
    0x3c38ca17_24e820ac,
    0x3c48430f_efa15cea,
    0x3c488693_8a44becb,
    0x3c48ca17_24e820ac,
    0x3c58430f_efa15cea,
    0x3c588693_8a44becb,
    0x3c58ca17_24e820ac,
    0x3c68430f_efa15cea,
    0x3c688693_8a44becb,
    0x3c68ca17_24e820ac,
    0x3c78430f_efa15cea,
    0x3c788693_8a44becb,
    0x3c78ca17_24e820ac,
    0x3c88430f_efa15cea,
    0x3c888693_8a44becb,
    0x3c88ca17_24e820ac,
    0x3c98430f_efa15cea,
    0x3c988693_8a44becb,
    0x3c98ca17_24e820ac,
    0x3ca88693_8a44becb,
    0x3ca8ca17_24e820ac,
    0x3cb88693_8a44becb,
    0x3cb8ca17_24e820ac,
    0x3cc994a1_f4d2464f,
    0x3cc9d825_8f75a830,
    0x3cca1ba9_2a190a11,
    0x3ce9730c_e1d0f154,
    0x3ced028c_72340eae,
    0x3cf2b99d_b4db0d60,
    0x3cffea5e_46a65313,
    0x3d0ae9b2_884a5ee2,
    0x3d0e9c86_72d268ce,
    0x3d1236aa_259200a9,
    0x3d184d6d_c8ec027b,
    0x3d20eec3_106a4cff,
    0x3d32347e_bc54f771,
    0x3d381a4f_0e63d94c,
    0x3d419918_e3c54348,
    0x3d428f33_d49e4eb1,
    0x3d4ddbda_048231bf,
    0x3d50fe1e_d93fbaed,
    0x3d52b221_209bf807,
    0x3d542334_e50b5b1d,
    0x3d61482a_40a520f7,
    0x3d64c822_c62ad162,
    0x3d64ecb7_97e12a34,
    0x3d79af73_0903c5ca,
    0x3d86ed4f_37c88ad4,
    0x3d8b5163_44fb5b9f,
    0x3d8b92a8_72dd577e,
    0x3d8fe591_a94150b2,
    0x3d91f8b1_86638ad9,
    0x3d9fa418_46867e29,
    0x3da1bb8b_499a198a,
    0x3da524d5_9cbe1aee,
    0x3da97160_1d0e7ad1,
    0x3dab3d18_ae8cf43b,
    0x3dabe707_417159e3,
    0x3db43d1d_53d89835,
    0x3db51f31_82edb17a,
    0x3db58b07_d670bcbc,
    0x3dbf5cee_b7f31dcb,
    0x3dbf8b3e_2ea6fe3e,
    0x3dbfb651_f7723a19,
    0x3dc4ccfc_024723e7,
    0x3dd0c1d7_0dfa9d06,
    0x3dd319f8_b8e89476,
    0x3dd7ac0a_56830e22,
    0x3dda45cd_b6e4cff8,
    0x3ddd4397_aa6a2e1e,
    0x3de82ddf_65a95d62,
    0x3defa460_656bb453,
    0x3df123fa_6a5464e0,
    0x3df3f25f_7e8fe06d,
    0x3dfbc8ee_7e3ebfb1,
    0x3e009eab_ecf81593,
    0x3e0e09bd_50919f76,
    0x3e168834_4194b509,
    0x3e1bbe09_61dba753,
    0x3e1d4877_a878169b,
    0x3e246f3c_475b0bb6,
    0x3e269455_97112bac,
    0x3e30a432_85c7ab99,
    0x3e38a109_683e3124,
    0x3e3ce927_6ef30e33,
    0x3e3e514e_5c23e449,
    0x3e3f2dbc_d5e8811f,
    0x3e46f181_f9557436,
    0x3e503328_32420ec5,
    0x3e513011_2ea25be2,
    0x3e639354_d7b960af,
    0x3e645e51_54f25d27,
    0x3e6667a3_2cc06687,
    0x3e778076_72ad2a97,
    0x3e820cb8_6e0e0987,
    0x3e850d3c_0636bc86,
    0x3e889c59_31982c4c,
    0x3e8bd64d_79e554ea,
    0x3e9825c7_2e8f01cf,
    0x3ea89e48_dfc624e6,
    0x3eaa227b_dc79c70f,
    0x3eabb8e4_c220e593,
    0x3eaea876_e64e184c,
    0x3eb712de_d5326281,
    0x3eba04b5_1bb21c67,
    0x3ebcbc7f_29b0bd17,
    0x3ec2acf6_a0c750fd,
    0x3ec3ce3d_d1952256,
    0x3ec6e5a0_96b1c23c,
    0x3ecf74e2_c8e5396f,
    0x3ed03b61_f49c4e2d,
    0x3ed24383_4158acb7,
    0x3ed4c5e2_00ac727b,
    0x3ed81fb7_c9b6849c,
    0x3ed974e8_06fcf22b,
    0x3edb37e8_ea74a18e,
    0x3ef02bcd_0c5e2648,
    0x3ef78a34_e7b5213a,
    0x3f0455d2_ec1db053,
    0x3f05d75d_9c6ab138,
    0x3f0c0fd5_153eb329,
    0x3f0dc5fd_1c298db1,
    0x3f1360ab_1e117c79,
    0x3f218ac6_5d278480,
    0x3f232a9e_f8c6a5e4,
    0x3f232eb0_8cdb9d79,
    0x3f24c9dd_9526bfa8,
    0x3f257dff_8a30938b,
    0x3f2a11cb_ff57b451,
    0x3f2d9784_80bd0280,
    0x3f322937_fba82b78,
    0x3f347692_c44eba06,
    0x3f350540_3e08632b,
    0x3f399e8c_01fb83b2,
    0x3f39c2aa_279fb3d5,
    0x3f3ffb74_bf0f292b,
    0x3f56fbe5_97bee032,
    0x3f5fd93a_5b5d7ec9,
    0x3f68bc46_e0d85524,
    0x3f6a5834_46021af2,
    0x3f6b03b7_eee93138,
    0x3f6b40c6_3ec05b68,
    0x3f6ddbb9_40acaf0d,
    0x3f6e502a_7e284ebf,
    0x3f711a87_d90e0396,
    0x3f7d8dca_99ff420e,
    0x3f7faca4_f384ebf2,
    0x3f8905dd_2cf72efc,
    0x3f8c2f21_e8c13743,
    0x3f952b76_545cc8ef,
    0x3f97a327_05a82364,
    0x3f9c9cbd_a829a434,
    0x3fa090f3_ea999f31,
    0x3fa76d22_ae6d3610,
    0x3fab1972_7e0cd3cb,
    0x3fb5be27_86118ef8,
    0x3fb5fde1_f6141155,
    0x3fb62ac2_a232634f,
    0x3fb782c1_9103c3a1,
    0x3fba7fbd_e5c5eb6b,
    0x3fbaf1fd_a77e4fda,
    0x3fbb6c9b_08933c3e,
    0x3fbd4af8_adb90116,
    0x3fbd9373_4069a071,
    0x3fbe7118_4977c017,
    0x3fbef306_7c6cf276,
];

/// The exceptional cases of erf, which its accurate path looks up, and the
/// subnormal arguments around X0 = 0x1.c5bf891b4ef6ap-1023, where erf(x)
/// crosses 2^-1022 (the largest argument with underflow in some mode).
pub fn erf_extra(inputs: &mut Vec<u64>) {
    for bits in ERF_DATABASE {
        around(inputs, bits, 4);
    }
    around(inputs, 0x000e_2dfc_48da_77b5, 64);
}

/// The arguments of the three tables of exceptional cases of erfc (negative,
/// 0 < x <= 0x1.b59ffb450828cp+0, and the asymptotic range).
const ERFC_DATABASE: [u64; 68] = [
    0xbc9c5bf8_91b4ef6b,
    0xbccfe777_a3eb8d58,
    0xbced3ed8_564296e6,
    0xbce29c5b_1f9ebd1e,
    0xbcfe9327_fd17121f,
    0xbcf941e9_61c5253b,
    0xbcf3f0aa_c6733857,
    0xbdadc87c_b831c792,
    0xbdab71f3_a10691d9,
    0xbdfcea93_5ba73f4c,
    0xbe6abaf3_b436049e,
    0xbecd4c18_d3599cbe,
    0xbf0607b6_7e03b83b,
    0xbf34a943_c917ed26,
    0xbf6106c2_cd5ea6c3,
    0xbfbd4af8_adb90116,
    0xbfff9a4a_209ca0e4,
    0x3c8c5bf8_91b4ef6b,
    0x3cbfe777_a3eb8d58,
    0x3cd29c5b_1f9ebd1e,
    0x3cdd3ed8_564296e6,
    0x3ce3f0aa_c6733857,
    0x3ce941e9_61c5253b,
    0x3cee9327_fd17121f,
    0x3d9b71f3_a10691d9,
    0x3d9dc87c_b831c792,
    0x3db52b18_fe8fbad1,
    0x3e3cf0ed_5959b276,
    0x3e46af79_a30bbf3c,
    0x3e5dd483_60dd7824,
    0x3e740757_fba82477,
    0x3f68bc46_e0d85524,
    0x3fbd4af8_adb90116,
    0x3fd32291_10bf9d66,
    0x3fea9305_9aabe4bc,
    0x3febc466_342a2296,
    0x3feeef77_c6caae18,
    0x3fefd5d9_d8c9ef66,
    0x3ff23c67_ff8b8a0a,
    0x3ff3a013_a3c71e92,
    0x3ff589bb_d3ae5489,
    0x3ff757fe_152a87c9,
    0x3ff77494_79e598d3,
    0x3ff9a3a5_f5f28f30,
    0x3ffa4486_9b34ea46,
    0x3ffaf08a_e30c9364,
    0x3ffb8940_788b825d,
    0x3ffbb1ef_58eda440,
    0x3ffd1e19_af184c6e,
    0x4000ca37_ce17afa6,
    0x4001cb6b_0f91a4cc,
    0x40037994_c710a4d2,
    0x40076957_728f1f31,
    0x4007fa54_39251a75,
    0x4008966f_65d9a1a1,
    0x40116ffd_71e2d8c6,
    0x401651c7_8cec84f6,
    0x4019f4a4_66c51bb5,
    0x401a8fb2_b7ef1f80,
    0x401ef726_33933d36,
    0x402164f8_57d1749c,
    0x4024a42b_163f7a7d,
    0x40277d0f_07e113dc,
    0x402a631d_4bc7f56b,
    0x4031b258_8f5d972e,
    0x4031d41c_b671cad3,
    0x403391f4_34b53d18,
    0x40348de4_52fb1a15,
];

/// The exceptional cases of erfc and their neighbors, and values across the
/// asymptotic range (1.7 to 27.3, where exp(-x^2) goes subnormal), which the
/// interval of the random inputs does not reach.
pub fn erfc_extra(inputs: &mut Vec<u64>) {
    for bits in ERFC_DATABASE {
        around(inputs, bits, 4);
    }
    let (low, high) = (1.7f64, 27.4f64);
    for n in 0..=400_000u32 {
        let x = low + (high - low) * f64::from(n) / 400_000.0;
        inputs.push(x.to_bits());
    }
    // around 0x1.a8f7bfbd15495p+4, where erfc is subnormal and a special case
    around(inputs, 0x403a_8f7b_fbd1_5495, 2000);
    // the least argument with an underflow in every mode, and the cutoff beyond which the result is 0 or the
    // least subnormal
    around(inputs, 0x403a_8b12_fc6e_4892, 64);
    around(inputs, 0x403b_39dc_41e4_8bfd, 64);
}
