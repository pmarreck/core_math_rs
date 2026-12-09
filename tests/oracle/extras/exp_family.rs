//! The special inputs of exp2, exp10 and expm1.

use crate::around;

/// The integers from -1080 to 1030, where 2^x is exact (-1074 to 1023) or
/// beyond the doubles, and the arguments within 4 times 2^-13 of each (the
/// range of the C's branch for a result within 2^-13 of a power of two), and
/// their neighbors.
pub fn exp2_extra(inputs: &mut Vec<u64>) {
    let step = f64::from_bits(0x3f20_0000_0000_0000); // 2^-13
    for n in -1080..=1030 {
        for j in -4..=4 {
            around(inputs, (f64::from(n) + f64::from(j) * step).to_bits(), 2);
        }
    }
}

/// The integers from -330 to 310 and the arguments within 4 times 2^-14 of
/// each (where 10^x is within a few thousandths of a power of ten, and x = 0
/// is the C's branch for a result near a power of two), and their neighbors.
pub fn exp10_extra(inputs: &mut Vec<u64>) {
    let step = f64::from_bits(0x3f10_0000_0000_0000); // 2^-14
    for n in -330..=310 {
        for j in -4..=4 {
            around(inputs, (f64::from(n) + f64::from(j) * step).to_bits(), 2);
        }
    }
    // Around zero, where 4096 log2(10) x rounds to a multiple of 4096.
    for j in -64..=64 {
        around(inputs, (f64::from(j) * step * 0.25).to_bits(), 2);
    }
}
