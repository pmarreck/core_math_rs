//! What is particular to each binary32 function: where the C changes branch,
//! where the results change character, and where the random inputs should go.

use super::Port32;
use super::atan2_cases::{atan2f_extra, atan2pif_extra};
use super::compound_cases::compoundf_extra;
use super::hypotf_cases::hypotf_extra;
use super::inputs::{SIGN, around};
use super::pow_cases::powf_extra;
use super::{Case, Range};
use core_math_rs::{atan2f, atan2pif, compoundf, expf, hypotf, logf, powf, sinf};

/// The special inputs of `expf`: the arguments whose result is near a power of
/// two (where the result changes exponent), the ends of the ranges of the
/// overflow and the underflow, and a sweep of the integers.
fn expf_extra(inputs: &mut Vec<u32>) {
    // The arguments k ln 2 for the k that matter, and their neighbors.
    for k in -150..=128 {
        let x = (f64::from(k) * std::f64::consts::LN_2) as f32;
        around(inputs, x.to_bits(), 4);
    }
    // Zero, one, minus one and the least float whose exp is 1 to nearest.
    for x in [0.0f32, 1.0, -1.0, 5.960_464_5e-8, 2.980_232_2e-8] {
        around(inputs, x.to_bits(), 2);
    }
}

/// The special inputs of `logf`: the floats around 1 (where the result is tiny
/// and the C takes its own path), the powers of two and the least and
/// greatest floats of the subnormal range.
fn logf_extra(inputs: &mut Vec<u32>) {
    around(inputs, 0x3f80_0000, 4096);
    for exponent in 0..=0xffu32 {
        around(inputs, exponent << 23 | 0x7f_ffff, 4);
    }
    // Floats whose logarithm is near a rounding boundary of the C's test: the
    // powers of e that are floats are not exact, so the integers' powers.
    for k in -103..=88 {
        let x = (f64::from(k)).exp() as f32;
        around(inputs, x.to_bits(), 4);
    }
}

/// The special inputs of `sinf`: the multiples of pi/16 and their neighbors
/// (where the quotient changes), the hard cases of the C's table, and the
/// arguments of the large reduction at each exponent.
fn sinf_extra(inputs: &mut Vec<u32>) {
    for k in 0..4096 {
        let x = (f64::from(k) * std::f64::consts::PI / 16.0) as f32;
        around(inputs, x.to_bits(), 2);
    }
    for bits in [0x4619_9998u32, 0x3f3a_dc51, 0x3fa7_832a, 0x4116_cbe4] {
        around(inputs, bits, 8);
    }
    // The arguments (found by the exhaustive campaign, tools/exhaustive32) whose sine is within
    // half a unit of a double of a float, or of +-1: in a directed mode only the C's own directed
    // arithmetic says on which side of the float the result is.
    for bits in [
        0x4afd_ece4u32,
        0x53b1_46a6,
        0x7758_4625,
        0xc37c_e5f1,
        0xd0a3_e87f,
        0xe589_8498,
        0xea19_76f1,
        0xef79_be45,
    ] {
        around(inputs, bits, 2);
    }
    // The large reduction: every exponent from 2^26, with edge mantissas.
    for exponent in 150..=0xffu32 {
        for mantissa in [0, 1, 0x40_0000, 0x7f_ffff] {
            let bits = exponent << 23 | mantissa;
            inputs.push(bits);
            inputs.push(bits | SIGN);
        }
    }
}

pub const CASES: [Case; 8] = [
    Case {
        name: "expf",
        port: Port32::One(expf),
        // |x| = 0x1.93813ep-16, 0x1.62e42ep+6 (the largest argument that does
        // not overflow) and -0x1.9d1d8p+6 (where the result is below half the
        // least subnormal), -0x1.5d58ap+6 (where the result is subnormal).
        thresholds: &[0x37c9_c09f, 0x42b1_7217, 0xc2ce_8ec0, 0xc2ae_ac50],
        ranges: [Range {
            positive: false,
            exponents: (100, 133),
            interval: (-104.5, 89.0),
        }; 2],
        extra: expf_extra,
        worst_cases: None,
        spread: None,
    },
    Case {
        name: "logf",
        port: Port32::One(logf),
        // 1, 1 +- 2^-10 (the C's own path near 1) and the least normal.
        thresholds: &[0x3f80_0000, 0x3f7f_c000, 0x3f80_2000, 0x0080_0000],
        ranges: [Range {
            positive: false,
            exponents: (0, 0xfe),
            interval: (0.0, 4.0),
        }; 2],
        extra: logf_extra,
        worst_cases: None,
        spread: None,
    },
    Case {
        name: "sinf",
        port: Port32::One(sinf),
        // 2^-25, 2^-12 (the tiny branches), 3 pi (where the reduction
        // changes), 2^26 (the large reduction), and the C's hard cases.
        thresholds: &[
            0x3300_0000,
            0x3980_0000,
            0x4116_cbe4,
            0x4c80_0000,
            0x4619_9998,
            0x3f3a_dc51,
            0x3fa7_832a,
        ],
        ranges: [Range {
            positive: false,
            exponents: (100, 160),
            interval: (-100.0, 100.0),
        }; 2],
        extra: sinf_extra,
        worst_cases: None,
        spread: None,
    },
    Case {
        name: "hypotf",
        port: Port32::Two(hypotf),
        // The largest float and the ratio of the C's shortcut.
        thresholds: &[0x7f7f_ffff, 0x0080_0000, 0x007f_ffff, 0x3f80_0000],
        ranges: [Range {
            positive: false,
            exponents: (1, 254),
            interval: (-4.0, 4.0),
        }; 2],
        extra: hypotf_extra,
        worst_cases: Some("hypot/hypotf.wc"),
        spread: Some(16),
    },
    Case {
        name: "atan2f",
        port: Port32::Two(atan2f),
        // The ratios where the C changes branch: an exponent difference of 25 and of 27, the
        // ratios 1 and 1/2, and the least normal float.
        thresholds: &[0x0080_0000, 0x3f80_0000, 0x3f00_0000, 0x7f7f_ffff],
        ranges: [Range {
            positive: false,
            exponents: (1, 254),
            interval: (-4.0, 4.0),
        }; 2],
        extra: atan2f_extra,
        worst_cases: Some("atan2/atan2f.wc"),
        spread: Some(30),
    },
    Case {
        name: "atan2pif",
        port: Port32::Two(atan2pif),
        thresholds: &[0x0080_0000, 0x3f80_0000, 0x3f00_0000, 0x7f7f_ffff],
        ranges: [Range {
            positive: false,
            exponents: (1, 254),
            interval: (-4.0, 4.0),
        }; 2],
        extra: atan2pif_extra,
        worst_cases: Some("atan2pi/atan2pif.wc"),
        spread: Some(30),
    },
    Case {
        name: "powf",
        port: Port32::Two(powf),
        // 1 and -1 (where the C returns early), the limits of its range, and the least normal.
        thresholds: &[
            0x3f80_0000,
            0x0080_0000,
            0x7f7f_ffff,
            0x3f00_0000,
            0x4000_0000,
        ],
        // The random x are positive (a negative x with a y that is not an integer is a NaN: the
        // special pairs hold the negative x with integers and with other y).
        ranges: [
            Range {
                positive: true,
                exponents: (100, 154),
                interval: (0.0, 6.0),
            },
            Range {
                positive: false,
                exponents: (100, 140),
                interval: (-100.0, 100.0),
            },
        ],
        extra: powf_extra,
        worst_cases: Some("pow/powf.wc"),
        spread: None,
    },
    Case {
        name: "compoundf",
        port: Port32::Two(compoundf),
        // -1 (where the C returns early), 0, 1, and the thresholds of the tiny branch.
        thresholds: &[
            0xbf80_0000,
            0x0000_0000,
            0x3f80_0000,
            0x3300_0000,
            0x3000_0000,
        ],
        ranges: [
            Range {
                positive: false,
                exponents: (90, 140),
                interval: (-1.0, 4.0),
            },
            Range {
                positive: false,
                exponents: (100, 140),
                interval: (-100.0, 100.0),
            },
        ],
        extra: compoundf_extra,
        worst_cases: Some("compound/compoundf.wc"),
        spread: None,
    },
];

/// The case of the function `name`.
pub fn case_named(name: &str) -> &'static Case {
    CASES
        .iter()
        .find(|case| case.name == name)
        .unwrap_or_else(|| panic!("no case for {name}"))
}
