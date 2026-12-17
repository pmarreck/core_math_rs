//! What is particular to `log2p1` and `log10p1`: where the C changes branch, where the results
//! change character, and where the random inputs should go (the other functions' are in `cases.rs`).

use crate::extras::{log2p1_extra, log10p1_extra};
use crate::{Case, Port};
use core_math_rs::{log2p1, log10p1};

pub const LOGP1_CASES: [Case; 2] = [
    Case {
        name: "log2p1",
        port: Port::One(log2p1),
        // The branches of cr_log2p1 (log2p1.c, as the bits of x): 2^-5 (the polynomial of the accurate
        // path), 2^-6 (the fast path's small range), 2^-105 (its tiny range), 2^-920 (where the fast
        // path gives up), -0.5 and -1 (exact results, and the pole), 1, 2^49 and 2^53 (exact results and
        // the powers of two the accurate path treats), 2^1022 (where 1+x stops being split) and the
        // exceptional subnormal 0x0.2c316a14459d8p-1022.
        thresholds: &[
            0x3fa0_0000_0000_0000,
            0x3f90_0000_0000_0000,
            0x3960_0000_0000_0000,
            0x0670_0000_0000_0000,
            0xbfe0_0000_0000_0000,
            0xbff0_0000_0000_0000,
            0x3ff0_0000_0000_0000,
            0x4300_0000_0000_0000,
            0x4340_0000_0000_0000,
            0x7fd0_0000_0000_0000,
            0x0002_c316_a144_59d8,
        ],
        positive: false,
        exponents: (0x380, 0x440),
        interval: (-1.0, 8.0),
        extra: log2p1_extra,
    },
    Case {
        name: "log10p1",
        port: Port::One(log10p1),
        // The branches of cr_log10p1 (log10p1.c, as the bits of x): 2^-5 (the polynomial of the accurate
        // path), 2^-6 (the fast path's small range), 2^-900 (the accurate path's tiny range), 2^-918 (where
        // the fast path gives up), -1, 9 (the first exact result, 10-1), 2^53 (where 1+x stops being
        // split), 2^1022, and 0x1.26bb1bbb55515p-1021 (the result is about the least normal).
        thresholds: &[
            0x3fa0_0000_0000_0000,
            0x3f90_0000_0000_0000,
            0x07b0_0000_0000_0000,
            0x0660_0000_0000_0000,
            0xbff0_0000_0000_0000,
            0x4022_0000_0000_0000,
            0x4340_0000_0000_0000,
            0x7fd0_0000_0000_0000,
            0x0022_6bb1_bbb5_5515,
        ],
        positive: false,
        exponents: (0x380, 0x440),
        interval: (-1.0, 8.0),
        extra: log10p1_extra,
    },
];
