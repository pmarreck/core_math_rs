//! What is particular to `hypot`, `exp2m1`, `exp10m1` and `sincos`: where the C changes branch, where the
//! results change character, and where the random inputs should go (the other functions' are in `cases.rs`).

use super::logp1::LOGP1_CASES;
use crate::extras::{exp2m1_extra, exp10m1_extra, hypot_extra, trig_extra};
use crate::{Case, Port};
use core_math_rs::{exp2m1, exp10m1, hypot, sincos};
use std::f64::consts::PI;

/// The cases of this file and of `logp1.rs`, after those of `cases.rs`.
pub fn later_cases() -> impl Iterator<Item = &'static Case> {
    LOGP1_CASES.iter().chain(ROUND2_CASES.iter())
}

const ROUND2_CASES: [Case; 4] = [
    Case {
        name: "hypot",
        port: Port::Two(hypot),
        // 2^-27 (the C's far branch: exponents that differ by 27 binades), the largest subnormal and the least
        // normal (where the integer path ends), and 2^1022 (where the squares overflow).
        thresholds: &[
            0x3e40_0000_0000_0000,
            0x000f_ffff_ffff_ffff,
            0x0010_0000_0000_0000,
            0x7fd0_0000_0000_0000,
        ],
        positive: false,
        // Pairs within about 2^-31 .. 2^31 of 1: mostly closer than 27 binades.
        exponents: (0x3e0, 0x420),
        interval: (-10.0, 10.0),
        extra: hypot_extra,
    },
    Case {
        name: "exp2m1",
        port: Port::One(exp2m1),
        // -54 and 1024 (where the result rounds to -1 and overflows), 0.125 (the fast path's polynomial
        // and the exp path), 0x1.0527dbd87e24dp-51 and 2^-104 (the C's tiny cutoffs) and the argument
        // below which every result is tiny, 0x1.71547652b82fdp-1022 (exp2m1.c).
        thresholds: &[
            0xc04b_0000_0000_0000,
            0x4090_0000_0000_0000,
            0x3fc0_0000_0000_0000,
            0x3cc0_527d_bd87_e24d,
            0x3970_0000_0000_0000,
            0x0017_1547_652b_82fd,
        ],
        positive: false,
        exponents: (0x300, 0x409),
        interval: (-60.0, 1030.0),
        extra: exp2m1_extra,
    },
    Case {
        name: "exp10m1",
        port: Port::One(exp10m1),
        // -0x1.041704c068efp+4 and 0x1.34413509f79fep+8 (where the result rounds to -1 and overflows), 0.0625
        // (the fast path's polynomial and the exp path), 2^-54 and 2^-104 (the C's tiny cutoffs), the argument
        // below which every result is tiny, 0x1.bcb7b1526e50cp-1024, and the two subnormal arguments the C
        // treats apart (exp10m1.c).
        thresholds: &[
            0xc030_4170_4c06_8ef0,
            0x4073_4413_509f_79fe,
            0x3fb0_0000_0000_0000,
            0x3c90_0000_0000_0000,
            0x3970_0000_0000_0000,
            0x0006_f2de_c549_b943,
            0x0000_86c7_3059_343c,
            0x0001_3a7b_70d0_248c,
        ],
        positive: false,
        exponents: (0x300, 0x409),
        interval: (-17.0, 309.0),
        extra: exp10m1_extra,
    },
    Case {
        name: "sincos",
        port: Port::Pair(sincos),
        // 2^-27 (cos rounds to 1, sin to x), 2^-16 (small accurate path of the sine), 2^31 (Payne-Hanek
        // reduction) and the four arguments of the table of exceptions of the cosine (sincos.c).
        thresholds: &[
            0x3e40000000000000,
            0x3ef0000000000000,
            0x41e0000000000000,
            0x3e88000000000009,
            0x3e98000000000024,
            0x3ea8000000000090,
            0x3eb20000000000f3,
        ],
        positive: false,
        exponents: (0x3e0, 0x420),
        interval: (-PI, PI),
        extra: trig_extra,
    },
];
