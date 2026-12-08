//! The special inputs of sin, cos and tan: where they reduce their argument.

use crate::{MANTISSA, Rng, SIGN, around};
use std::f64::consts::{FRAC_PI_2, PI};

/// Where sin, cos and tan reduce their argument: the doubles nearest to the
/// multiples k pi/2 (k up to 3000, and around every power of two up to 2^52),
/// where the reduced argument cancels; arguments across the range of the
/// reduction of the fast path (|x| < 2^31) and of the Payne-Hanek reduction
/// (every exponent from 2^31 to the largest), with random mantissas.
pub fn trig_extra(inputs: &mut Vec<u64>) {
    for k in 1..=3000u32 {
        around(inputs, (f64::from(k) * FRAC_PI_2).to_bits(), 8);
    }
    for power in 12..=52 {
        for k in [(1u64 << power) - 1, 1 << power, (1 << power) + 1] {
            around(inputs, (k as f64 * FRAC_PI_2).to_bits(), 8);
        }
    }
    let mut rng = Rng(0x5452_4947_0000_0001);
    for _ in 0..500_000 {
        let unit = rng.unit() * 2.0 - 1.0;
        inputs.push((unit * 2147483648.0).to_bits());
    }
    for _ in 0..1_000_000 {
        let exponent = 0x41e + rng.next_u64() % (0x7fe - 0x41e + 1);
        inputs.push(rng.next_u64() & SIGN | exponent << 52 | (rng.next_u64() & MANTISSA));
    }
}

/// The arguments of tan where the index of its table changes (the multiples of
/// pi/1024, each reduced argument i*2^-11 of the fast path) as well as those of
/// `trig_extra`.
pub fn tan_extra(inputs: &mut Vec<u64>) {
    trig_extra(inputs);
    for k in 1..=8192u32 {
        around(inputs, (f64::from(k) * (PI / 1024.0)).to_bits(), 3);
    }
}
