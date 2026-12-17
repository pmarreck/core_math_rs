//! What is particular to `tgamma` and `lgamma`: where the C changes branch, where the results change
//! character, and where the random inputs should go (the other functions' are in `cases.rs`).

use crate::extras::{lgamma_extra, tgamma_extra};
use crate::{Case, Port};
use core_math_rs::{lgamma, tgamma};

pub const GAMMA_CASES: [Case; 2] = [
    Case {
        name: "tgamma",
        port: Port::One(tgamma),
        // The branches of cr_tgamma (tgamma.c, as the bits of x or of |x|): 2^-112 and 2^-1024 (the poles), 1/4
        // (the small range), 3, 4 (the reflection and the asymptotic ranges), 171 and the overflow threshold
        // 0x1.573fae561f648p+7, and 184 (below which the results underflow).
        thresholds: &[
            0x38f0_0000_0000_0000,
            0x0004_0000_0000_0000,
            0x3fd0_0000_0000_0000,
            0x4008_0000_0000_0000,
            0x4010_0000_0000_0000,
            0x4065_6000_0000_0000,
            0x4065_73fa_e561_f648,
            0x4067_0000_0000_0000,
        ],
        positive: false,
        exponents: (0x380, 0x409),
        interval: (-190.0, 175.0),
        extra: tgamma_extra,
    },
    Case {
        name: "lgamma",
        port: Port::One(lgamma),
        // The branches of cr_lgamma (lgamma.c, as the bits of |x|): 2^-75, 1/32 and 1/2 (the logarithm, the small
        // polynomial and the piecewise approximation), 8.29541 (the asymptotic expansion), 2^52 and 2^100 (its
        // large-argument forms), the two special arguments and the limit above which lgamma overflows, and 1 and 2.
        thresholds: &[
            0x3b40_0000_0000_0000,
            0x3fa0_0000_0000_0000,
            0x3fe0_0000_0000_0000,
            0x4020_9740_0000_0000,
            0x4330_0000_0000_0000,
            0x4630_0000_0000_0000,
            0x7f57_54d9_278b_51a6,
            0x3ff0_0000_0000_0000,
            0x4000_0000_0000_0000,
        ],
        positive: false,
        exponents: (0x380, 0x440),
        interval: (-20.0, 20.0),
        extra: lgamma_extra,
    },
];
