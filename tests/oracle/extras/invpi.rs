//! The special inputs of atanpi, asinpi, acospi and atan2pi: the places where
//! their C's fast paths, tiny ranges and tables of exceptions are particular.

use crate::{MANTISSA, SIGN, around};

/// The arguments of the generic worst case of the tiny range
/// (+-0x1.59af9a1194efe * 2^e for every exponent, where the C answers with a
/// result a tail above or below a double), the four subnormal-edge
/// exceptions of asinpi and atanpi (`0x1.5cba89af1f855p-1022` and its
/// neighbors at 2^-1021, 2^-1020 and 2^-1019, `0x1.68e6482549db1p-1022`), the
/// edge where the result is tiny (`0x1.921fb54442d18p-1021`, pi 2^-1022),
/// and the neighbors of the thresholds of the tiny and small ranges.
pub fn tiny_edges(inputs: &mut Vec<u64>) {
    for exponent in 0..0x7ffu64 {
        for mantissa in [0x59af9a1194efe_u64, 0x59af9a1194eff, 0x59af9a1194efd] {
            let bits = exponent << 52 | mantissa;
            inputs.push(bits);
            inputs.push(bits | SIGN);
        }
    }
    for bits in [
        0x0015_cba8_9af1_f855_u64,
        0x0025_cba8_9af1_f855,
        0x0035_cba8_9af1_f855,
        0x0016_8e64_8254_9db1,
        0x0029_21fb_5444_2d18,
        0x0000_0000_0000_0001,
        0x0000_0000_0000_0002,
        0x0000_0000_0000_0003,
        0x000f_ffff_ffff_ffff,
        0x0010_0000_0000_0000,
    ] {
        around(inputs, bits, 4);
        around(inputs, bits | SIGN, 4);
    }
}

/// `tiny_edges`, the neighbors of the table points of the reduction
/// (tan(k pi / 256), as doubles, with their neighbors, up to the largest
/// argument the table reduces), the neighbors of +-1 and +-1/2, and a
/// sweep of every exponent with random mantissas.
pub fn atanpi_extra(inputs: &mut Vec<u64>) {
    tiny_edges(inputs);
    for k in 1..128u32 {
        let t = (f64::from(k) * std::f64::consts::PI / 256.0).tan();
        around(inputs, t.to_bits(), 3);
        around(inputs, (-t).to_bits(), 3);
    }
    for bits in [
        0x3ff0_0000_0000_0000_u64,
        0x3fe0_0000_0000_0000,
        0x7ff0_0000_0000_0000,
    ] {
        around(inputs, bits, 1000);
        around(inputs, bits | SIGN, 1000);
    }
    let mut rng = crate::Rng(0x4154_414e_5049_0001);
    for exponent in 0..0x7ffu64 {
        for _ in 0..200 {
            let mantissa = rng.next_u64() & MANTISSA;
            inputs.push(exponent << 52 | mantissa | (rng.next_u64() & SIGN));
        }
    }
}

/// `tiny_edges`, the neighbors of the boundaries of the ranges of asinpi
/// (2^-53, 2^-26, 2^-6, 0.0131875 and 1), the arguments where its fixed-point
/// reduction changes index (the sines of the multiples of pi/128 and their
/// neighbors), and a sweep of every exponent of the domain with random mantissas.
pub fn asinpi_extra(inputs: &mut Vec<u64>) {
    tiny_edges(inputs);
    for k in 1..=64u32 {
        let s = (f64::from(k) * std::f64::consts::PI / 128.0).sin();
        around(inputs, s.to_bits(), 3);
        around(inputs, (-s).to_bits(), 3);
    }
    for bits in [
        0x3ca0_0000_0000_0000_u64,
        0x3e50_0000_0000_0000,
        0x3f90_0000_0000_0000,
        0x3f8b_0000_0000_0000,
        0x3ff0_0000_0000_0000,
        0x3fe0_0000_0000_0000,
    ] {
        around(inputs, bits, 1000);
        around(inputs, bits | SIGN, 1000);
    }
    let mut rng = crate::Rng(0x4153_494e_5049_0001);
    for exponent in 0..0x3ffu64 {
        for _ in 0..300 {
            let mantissa = rng.next_u64() & MANTISSA;
            inputs.push(exponent << 52 | mantissa | (rng.next_u64() & SIGN));
        }
    }
}

/// The neighbors of the boundaries of the rows of acospi's tables (multiples
/// of 1/256 for the fast path and of 1/128 for the accurate one, in both
/// signs, up to 1), of 0.5, 0.75 and 1, of the tiny cutoff, and a sweep of
/// every exponent below 1 with random mantissas.
pub fn acospi_extra(inputs: &mut Vec<u64>) {
    for j in 0..=256u32 {
        let t = f64::from(j) / 256.0;
        around(inputs, t.to_bits(), 3);
        around(inputs, (-t).to_bits(), 3);
    }
    for j in 0..=128u32 {
        let t = f64::from(j) / 128.0 - f64::from(1u32) / 1048576.0;
        around(inputs, t.to_bits(), 3);
        around(inputs, (-t).to_bits(), 3);
    }
    for bits in [
        0x3ff0_0000_0000_0000_u64,
        0x3fe0_0000_0000_0000,
        0x3fe8_0000_0000_0000,
        0x3c99_21fb_5444_2d18,
        0x3c99_21fb_0000_0000,
    ] {
        around(inputs, bits, 1000);
        around(inputs, bits | SIGN, 1000);
    }
    // The arguments the accurate path answers from its table, and the two of the upper half.
    for &bits in super::acospi_exceptions::ACOSPI_EXCEPTIONS
        .iter()
        .chain(&[0x3feb_32b7_ac93_ddef, 0x3fee_55a7_fa9a_24c4])
    {
        around(inputs, bits, 2);
    }
    let mut rng = crate::Rng(0x4143_4f53_5049_0001);
    for exponent in 0..0x3ffu64 {
        for _ in 0..300 {
            let mantissa = rng.next_u64() & MANTISSA;
            inputs.push(exponent << 52 | mantissa | (rng.next_u64() & SIGN));
        }
    }
}

/// The pairs of atan2pi: those of atan2 (`atan2_extra`, whose fast path and
/// table index it shares in kind), the exact quadrant points |y| = |x| and
/// their neighbors, the quotients at each boundary of the 64 rows of its table
/// (y/x = k/64) with neighbors, and the exponent differences where its fast
/// path hands over (54 <= ex <= 2044, |ey - ex| <= 341) or the accurate path
/// short-cuts (|ey - ex| > 54), with both signs of both arguments.
pub fn atan2pi_extra(inputs: &mut Vec<u64>) {
    crate::extras::atan2_extra(inputs);
    let mut pair = |y: u64, x: u64| {
        for (sy, sx) in [(0, 0), (SIGN, 0), (0, SIGN), (SIGN, SIGN)] {
            inputs.push(y & !SIGN | sy);
            inputs.push(x & !SIGN | sx);
        }
    };
    let mut rng = crate::Rng(0x4154_4e32_5049_0001);
    for exponent in [1u64, 2, 3, 53, 54, 55, 56, 0x3ff, 0x400, 0x7fd, 0x7fe] {
        for mantissa in [0, 1, MANTISSA, 0x8_0000_0000_0000] {
            let x = exponent << 52 | mantissa;
            for delta in 0..3u64 {
                pair(x, x);
                pair(x.wrapping_add(delta), x);
                pair(x.wrapping_sub(delta), x);
            }
            for k in 0..=64u32 {
                let y = (f64::from_bits(x) * (f64::from(k) / 64.0)).to_bits();
                for delta in 0..3u64 {
                    pair(y.wrapping_add(delta), x);
                    pair(y.wrapping_sub(delta), x);
                }
            }
        }
    }
    for difference in [
        -345i64, -342, -341, -340, -56, -55, -54, -53, 53, 54, 55, 56, 340, 341, 342, 345,
    ] {
        for _ in 0..2000 {
            let ex = 1 + (rng.next_u64() % 0x7fd) as i64;
            let ey = ex + difference;
            if !(1..0x7ff).contains(&ey) {
                continue;
            }
            let (mx, my) = (rng.next_u64() & MANTISSA, rng.next_u64() & MANTISSA);
            pair((ey as u64) << 52 | my, (ex as u64) << 52 | mx);
        }
    }
}
