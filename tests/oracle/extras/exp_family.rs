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

/// The subnormal and tiny arguments of expm1, whose result is the argument
/// or its neighbor (the C's `fma(0x1p-54, |x|, x)`): the neighborhoods of the
/// powers of two from 2^-1074 to 2^-53 and of the largest subnormal, and
/// the ends of the range where the C saturates toward -1.
pub fn expm1_extra(inputs: &mut Vec<u64>) {
    for exponent in 0..=0x3ca {
        around(inputs, exponent << 52, 3);
        around(inputs, exponent << 52 | 0x000f_ffff_ffff_ffff, 3);
    }
    around(inputs, 0x0010_0000_0000_0000, 8);
    around(inputs, 0x000f_ffff_ffff_ffff, 8);
    around(inputs, 0x0000_0000_0000_0001, 8);
}

/// The arguments of exp2m1 where it changes character: the integers from -60
/// to 1030 (2^x - 1 is exact for -53 to 53, rounds to -1 below -54 and
/// overflows from 1024) and their neighbors; the tiny and subnormal
/// arguments, whose result is about x log(2) (the neighborhoods of the powers
/// of two from 2^-1074 to 2^-50, and of the argument below which every result
/// is tiny); and the multiples of 2^-12 (where the argument reduction of the
/// accurate path leaves nothing) and their neighbors.
pub fn exp2m1_extra(inputs: &mut Vec<u64>) {
    for n in -60..=1030 {
        around(inputs, f64::from(n).to_bits(), 2);
    }
    for exponent in 0..=0x3ccu64 {
        around(inputs, exponent << 52, 3);
        around(inputs, exponent << 52 | 0x000f_ffff_ffff_ffff, 3);
    }
    around(inputs, 0x0017_1547_652b_82fd, 40);
    let step = f64::from_bits(0x3f30_0000_0000_0000); // 2^-12
    for k in -5000..=5000 {
        around(inputs, (f64::from(k) * step).to_bits(), 2);
    }
}

/// The arguments of exp10m1 where it changes character: the integers from
/// -20 to 320 (10^x - 1 is exact for 1 to 15, saturates to -1 below -16.25
/// and overflows from 308.26) and their neighbors; the tiny and subnormal
/// arguments, whose result is about x log(10) (the neighborhoods of the
/// powers of two from 2^-1074 to 2^-50, of the argument below which every
/// result is tiny, and of the two subnormal arguments the C treats apart);
/// and the multiples of 2^-12 and their neighbors.
pub fn exp10m1_extra(inputs: &mut Vec<u64>) {
    for n in -20..=320 {
        around(inputs, f64::from(n).to_bits(), 2);
    }
    for exponent in 0..=0x3ccu64 {
        around(inputs, exponent << 52, 3);
        around(inputs, exponent << 52 | 0x000f_ffff_ffff_ffff, 3);
    }
    around(inputs, 0x0006_f2de_c549_b943, 40);
    around(inputs, 0x0000_86c7_3059_343c, 3);
    around(inputs, 0x0001_3a7b_70d0_248c, 3);
    let step = f64::from_bits(0x3f30_0000_0000_0000); // 2^-12
    for k in -1000..=1000 {
        around(inputs, (f64::from(k) * step).to_bits(), 2);
    }
}
