//! What is particular to atanpi, asinpi, acospi and atan2pi: where the C changes branch, where the results
//! change character, and where the random inputs should go (the other functions' are in `cases.rs`).

use crate::extras::{acospi_extra, asinpi_extra, atan2pi_extra, atanpi_extra};
use crate::{Case, Port};
use core_math_rs::{acospi, asinpi, atan2pi, atanpi};

pub const ATRIGPI_CASES: [Case; 4] = [
    Case {
        name: "atanpi",
        port: Port::One(atanpi),
        // 0.006624 (the small range), 2^-54 (the tiny range), 2^-27 (the end of the first accurate
        // expansion), 0x1.2ded8e34a9035p+7 (the last table row), 0x1.45f306dc9c883p+53 (where the
        // result is 1/2 - 2^-56), 0x1.bep20 (the asymptotic expansion) and 1 (atanpi.c).
        thresholds: &[
            0x3f7b_21c4_75e6_362a,
            0x3c90_0000_0000_0000,
            0x3e4c_7000_0000_0000,
            0x4062_ded8_e34a_9035,
            0x4344_5f30_6dc9_c883,
            0x413b_e000_0000_0000,
            0x3ff0_0000_0000_0000,
        ],
        positive: false,
        exponents: (0x3b0, 0x440),
        interval: (-200.0, 200.0),
        extra: atanpi_extra,
    },
    Case {
        name: "asinpi",
        port: Port::One(asinpi),
        // 2^-53 and 2^-26 (the tiny and small ranges), 2^-6 and 0.0131875 (the two reductions), 1
        // (where the result is 1/2 and beyond which there is none), asinpi.c.
        thresholds: &[
            0x3ca0_0000_0000_0000,
            0x3e50_0000_0000_0000,
            0x3f90_0000_0000_0000,
            0x3f8b_0000_0000_0000,
            0x3ff0_0000_0000_0000,
        ],
        positive: false,
        exponents: (0x3b0, 0x3ff),
        interval: (-1.0, 1.0),
        extra: asinpi_extra,
    },
    Case {
        name: "acospi",
        port: Port::One(acospi),
        // 0x1.921fb p-54 (the tiny cutoff), 0.75 and 1 (the two ranges of the fast path and the end of the
        // domain), 0.5 (the two branches of the accurate path), acospi.c.
        thresholds: &[
            0x3c99_21fb_0000_0000,
            0x3fe8_0000_0000_0000,
            0x3ff0_0000_0000_0000,
            0x3fe0_0000_0000_0000,
        ],
        positive: false,
        exponents: (0x3b0, 0x3ff),
        interval: (-1.0, 1.0),
        extra: acospi_extra,
    },
    Case {
        name: "atan2pi",
        port: Port::Two(atan2pi),
        // The exponent differences of atan2pi.c (|ey - ex| <= 341 for the fast path, 54 for the short cuts of
        // the accurate path) are covered by `atan2pi_extra`; here the one cutoff of the exactness checks.
        thresholds: &[0x3e40_0000_0000_0000, 0x3980_0000_0000_0000],
        positive: false,
        // Exponents within about 2^-31 .. 2^31 of 1: the pairs are mostly closer than 54 binades, so the
        // fast path and the table index are exercised.
        exponents: (0x3e0, 0x420),
        interval: (-10.0, 10.0),
        extra: atan2pi_extra,
    },
];
