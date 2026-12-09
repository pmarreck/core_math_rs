//! The special inputs of sinpi, cospi and tanpi: where their arguments are
//! exact multiples of small fractions, which the C tests bit by bit.

use crate::{MANTISSA, Rng, SIGN, around};

/// Arguments that are multiples of 1/4096 up to 4 (the steps of the index of
/// the tables of sinpi and cospi, and of tanpi's quadrants), each with its
/// neighbors; and, for every exponent from 2^-15 to 2^53, random arguments
/// that are exact multiples of 1, 1/2, 1/4, 1/64, 1/128, 1/256, 1/2048 and
/// 1/4096 (the arguments where these functions are exact or where the
/// reduction leaves no remainder), with both signs.
pub fn trigpi_extra(inputs: &mut Vec<u64>) {
    for k in 0..=16384u32 {
        around(inputs, (f64::from(k) / 4096.0).to_bits(), 3);
    }
    let mut rng = Rng(0x5452_4947_5049_0001);
    for exponent in 0x3f0..=0x436u64 {
        for fraction_bits in [0u32, 1, 2, 6, 7, 8, 11, 12] {
            // The weight of the mantissa's least bit is 2^(exponent - 1075);
            // clear the bits whose weight is below 2^-fraction_bits.
            let clear = (1075 - exponent as i64 - i64::from(fraction_bits)).clamp(0, 52) as u32;
            for _ in 0..300 {
                let mantissa = (rng.next_u64() & MANTISSA) >> clear << clear;
                let bits = exponent << 52 | mantissa;
                inputs.push(bits);
                inputs.push(bits | SIGN);
            }
        }
    }
}
