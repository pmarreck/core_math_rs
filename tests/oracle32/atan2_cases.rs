//! The special pairs of `atan2f` and `atan2pif` (the arguments in the C's order: y, then x).

use super::hypotf_cases::signed_pairs;

/// The float nearest to `value`, as bits.
fn bits(value: f64) -> u32 {
    (value as f32).to_bits()
}

/// The pairs both functions share: ratios `|y/x|` around the places where the C changes branch
/// (the exponent difference of 25 where it takes its tiny branch, of 27 where it drops the
/// polynomial), the ratios 1, 1/2 and 2 with their neighbors, results near the least normal
/// float (the thresholds of underflow in each mode, as ratios, times pi for `atan2pif`), and
/// the subnormal arguments with small integers.
pub fn atan2_extra(inputs: &mut Vec<u32>, per_pi: bool) {
    // Powers of two and their neighbors for x, with y a ratio of 2^-k times a few mantissas.
    for exponent in (1..=254u32).step_by(2) {
        for mantissa in [0u32, 0x40_0000, 0x7f_ffff] {
            let x = exponent << 23 | mantissa;
            for k in 20..=32i32 {
                for j in 0..8u32 {
                    let y =
                        f64::from(f32::from_bits(x)) * 2f64.powi(-k) * (1.0 + f64::from(j) / 8.0);
                    signed_pairs(inputs, bits(y), x);
                }
            }
        }
    }
    // The ratios 1 and 2, 1/2 with their neighbors.
    for exponent in 1..=254u32 {
        for delta in 0..=3u32 {
            let x = exponent << 23 | 0x12_3456;
            for ratio in [1.0f64, 2.0, 0.5] {
                let y = bits(f64::from(f32::from_bits(x)) * ratio);
                signed_pairs(inputs, y.wrapping_add(delta), x);
                signed_pairs(inputs, y.wrapping_sub(delta), x);
            }
        }
    }
    // The tiny results: |y| around T |x| (times pi for atan2pi) for the thresholds of each mode.
    let scale = if per_pi { std::f64::consts::PI } else { 1.0 };
    for x in [
        1.0f64,
        1.5,
        3.0,
        0.5,
        1e10,
        1e-10,
        2f64.powi(100),
        2f64.powi(-100),
        7.0,
        2f64.powi(30),
        1.25,
        1e5,
        123456.789,
        0.7,
    ] {
        for threshold in [
            f64::from_bits(0x380f_ffff_f000_0000),
            f64::from_bits(0x380f_ffff_e000_0000),
            f64::from_bits(0x3810_0000_0000_0000),
            f64::from_bits(0x3811_0000_0000_0000),
        ] {
            let y = bits(x * threshold * scale);
            for delta in 0..=8u32 {
                signed_pairs(inputs, y.wrapping_add(delta), (x as f32).to_bits());
                signed_pairs(inputs, y.wrapping_sub(delta), (x as f32).to_bits());
            }
        }
    }
    // Subnormal y with small x, and subnormal x with small y.
    for yb in 1..=200u32 {
        for x in [1.0f32, 2.0, 3.0, 5.0, 7.0, 0.5, 1.5, 100.0] {
            signed_pairs(inputs, yb, x.to_bits());
            signed_pairs(inputs, x.to_bits(), yb);
        }
    }
}

pub fn atan2f_extra(inputs: &mut Vec<u32>) {
    atan2_extra(inputs, false);
}

pub fn atan2pif_extra(inputs: &mut Vec<u32>) {
    atan2_extra(inputs, true);
    // The threshold product carries into bit 128. Include both signs
    // and the adjacent y values on either side of the flag transition.
    for (y, x) in [
        (0x0149_2ccb, 0x3f80_126c),
        (0x014b_a222, 0x3f81_a313),
        (0x014c_bef2, 0x3f82_5864),
    ] {
        for bits in y - 1..=y + 1 {
            signed_pairs(inputs, bits, x);
        }
    }
}
