//! The special inputs of the algebraic functions (cbrt, rsqrt): the arguments with exact results
//! and their neighborhoods.

use crate::SIGN;

/// `bits`, its neighbors one place either side, and the three negated.
fn neighbors(inputs: &mut Vec<u64>, bits: u64) {
    for delta in [bits.wrapping_sub(1), bits, bits + 1] {
        inputs.push(delta);
        inputs.push(delta ^ SIGN);
    }
}

/// The perfect cubes of cbrt, which the C rounds to a short significand (the check at its end),
/// and their neighbors: m^3 for every m up to 208064 (the cube of an integer of up to 17.67
/// bits is a double), the same scaled by 2^(3k) for a spread of k (the cube root scales
/// exactly), the cubes of the subnormal range (the bit patterns m^3 are the subnormals
/// m^3 * 2^-1074, whose cube roots m * 2^-358 are normal), and the cubes of larger integers,
/// which are not exact but near a short root.
pub fn cbrt_extra(inputs: &mut Vec<u64>) {
    for m in 1..=208_064u64 {
        let cube = (m * m * m) as f64;
        neighbors(inputs, cube.to_bits());
        if m % 7 == 0 {
            let k = (m % 681) as i32 - 340;
            neighbors(inputs, (cube * 2f64.powi(3 * k)).to_bits());
        }
    }
    // The subnormal cubes (m^3 < 2^52).
    for m in 1..=165_140u64 {
        neighbors(inputs, m * m * m);
    }
    // Integers of 18 to 24 bits cubed, rounded to a double.
    for m in (208_065u64..16_777_216).step_by(97) {
        let cube = (m as f64) * (m as f64) * (m as f64);
        neighbors(inputs, cube.to_bits());
    }
}

/// log1p: the neighborhoods of the places where the C changes branch or the argument ends the
/// range it can take (-1, where the result is -inf, and the arguments just above it, where 1+x is
/// exact and the result is about -37), of 0.0625 and of the least arguments of its polynomial
/// ranges, and of 2^-53 (the tiny range).
pub fn log1p_extra(inputs: &mut Vec<u64>) {
    for bits in [
        0x3ff0_0000_0000_0000,
        0x3fb0_0000_0000_0000,
        0x3f30_0000_0000_0000,
        0x3f50_0000_0000_0000,
        0x3ea1_9b00_0000_0000,
        0x3ca0_0000_0000_0000,
    ] {
        crate::around(inputs, bits, 100_000);
    }
}

/// The neighborhoods of the powers of 4, 16 places either side, normal and subnormal: their
/// reciprocal square roots are near a power of two, where the binade of the C's `r` ends, and
/// there the port rounds the C's last sum `r - dr` with `round_sum_ordered` in place of
/// `round_sum_biased` (rsqrt/mod.rs), so the arguments of that branch are inputs of every mode.
pub fn rsqrt_extra(inputs: &mut Vec<u64>) {
    // A normal power of 4 has an even exponent, so an odd exponent field (1023 + 2k).
    let normal = (1u64..0x7ff)
        .filter(|field| field % 2 == 1)
        .map(|field| field << 52);
    // A subnormal power of 4 is 2^(2k) * 2^-1074 for 2k + 1 < 52 (the field bits 1 << 2k).
    let subnormal = (0..26u64).map(|k| 1u64 << (2 * k));
    for bits in normal.chain(subnormal) {
        for delta in 0..=16 {
            inputs.push(bits + delta);
            if bits > delta {
                inputs.push(bits - delta);
            }
        }
    }
}
