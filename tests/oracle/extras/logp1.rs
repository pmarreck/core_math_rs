//! The special inputs of log2p1 and log10p1: the arguments where 1+x is a power of two (or of ten)
//! and the result is exact, the places where the C changes branch, and the tiny range with its
//! subnormal results.

use crate::around;

/// The neighborhoods both functions share: 2^-5 (the polynomial of the accurate path), the
/// exponents -6, -105, -900, -918 and -920 where the fast path changes (and the accurate path's
/// ranges), 2^-1022 and the subnormals around it, the largest doubles, and the powers of two,
/// where the C of log2p1 has a path of its own.
fn branches(inputs: &mut Vec<u64>) {
    for bits in [
        0x3fa0_0000_0000_0000, // 2^-5
        0x3f90_0000_0000_0000, // 2^-6
        0x3960_0000_0000_0000, // 2^-105
        0x07b0_0000_0000_0000, // 2^-900
        0x0670_0000_0000_0000, // 2^-920
        0x0660_0000_0000_0000, // 2^-918 (log10p1)
        0x0010_0000_0000_0000, // 2^-1022
        0x7fef_ffff_ffff_ffff, // the largest double
        0x7fd0_0000_0000_0000, // 2^1022
        0x4340_0000_0000_0000, // 2^53
        0x4300_0000_0000_0000, // 2^49
    ] {
        around(inputs, bits, 20_000);
    }
    // The powers of two, and their neighbors.
    for exponent in 0..0x7ffu64 {
        around(inputs, exponent << 52, 3);
    }
    // The subnormal range, where the results are subnormal too.
    around(inputs, 1, 100_000);
    around(inputs, 0x000f_ffff_ffff_ffff, 100_000);
}

/// log2p1: the arguments 2^n - 1 for n from 1 to 53 and 2^-k - 1 for k from 1 to 53 (the exact
/// results, and their neighbors), the argument whose result the C special-cases in the tiny range
/// (0x0.2c316a14459d8p-1022), and the arguments whose result is about the least normal 2^-1022
/// (x about 2^-1022 log(2)).
pub fn log2p1_extra(inputs: &mut Vec<u64>) {
    branches(inputs);
    for n in 1..=53 {
        let up = (1u64 << n) - 1;
        around(inputs, (up as f64).to_bits(), 200);
        let down = -1.0 + 0.5f64.powi(n);
        around(inputs, down.to_bits(), 200);
    }
    around(inputs, 0x0002_c316_a144_59d8, 100_000);
    around(inputs, 0x000b_1721_7f7d_1cf8, 100_000);
}

/// log10p1: the arguments 10^n - 1 for n from 1 to 17 (the exact results for n up to 15, and
/// their neighbors), the neighborhood of 0x1.26bb1bbb55515p-1021 (where the result is about the
/// least normal), and -0.9, -0.99... where 1+x is a power of ten from below.
pub fn log10p1_extra(inputs: &mut Vec<u64>) {
    branches(inputs);
    let mut power = 10f64;
    for _ in 1..=17 {
        around(inputs, (power - 1.0).to_bits(), 200);
        around(inputs, (power - 2.0).to_bits(), 5);
        power *= 10.0;
    }
    for k in 1..=15 {
        let x = 10f64.powi(-k) - 1.0;
        around(inputs, x.to_bits(), 200);
    }
    around(inputs, 0x0022_6bb1_bbb5_5515, 100_000);
    // The arguments around 2^-1021 and 2^-1020, where the result is subnormal.
    around(inputs, 0x0020_0000_0000_0000, 100_000);
    around(inputs, 0x0030_0000_0000_0000, 100_000);
}
