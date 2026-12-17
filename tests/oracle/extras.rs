//! The special inputs particular to each function: the neighborhoods the C's own
//! check of special values looks at, and the places where its branches change.

use super::{MANTISSA, Rng, SIGN, around};

pub fn none(_: &mut Vec<u64>) {}

/// The neighborhood of 1, where log2 cancels, a million values.
pub fn near_one(inputs: &mut Vec<u64>) {
    around(inputs, 0x3ff0_0000_0000_0000, 500_000);
}

/// What check_special.c of exp checks: values k * 2^-43 around the limits of
/// the subnormal range and of overflow, and across the range.
pub fn exp_range(inputs: &mut Vec<u64>) {
    let step = f64::from_bits(0x3d40_0000_0000_0000); // 2^-43
    // Mantissas (as integers) of the arguments where exp is 2^-1075, 2^-1074
    // and 2^-1022, of -0x1.74910d52d3051p+9, -0x1.74385446d71c3p+9 and
    // -0x1.6232bdd7abcd2p+9, and of the overflow limit 0x1.62e42fefa39fp+9.
    for center in [
        -0x0017_4910_d52d_3051_i64,
        -0x0017_4385_446d_71c3_i64,
        -0x0016_232b_dd7a_bcd2_i64,
        0x0016_2e42_fefa_39f0_i64,
        -0x0016_2e42_fefa_39f0_i64,
    ] {
        for n in center - 20_000..=center + 20_000 {
            inputs.push((n as f64 * step).to_bits());
        }
    }
    // Across the subnormal range, in steps of about 1.6e9 units.
    let (low, high) = (-0x0017_4910_d52d_3051_i64, -0x0016_232b_dd7a_bcd2_i64);
    let stride = (high - low) / 200_000;
    let mut n = low;
    while n < high {
        inputs.push((n as f64 * step).to_bits());
        n += stride;
    }
}

/// The arguments the C's accurate path of acos special-cases, and the
/// neighborhood of 1 and 0.5 on the inside.
pub fn acos_extra(inputs: &mut Vec<u64>) {
    for bits in [
        0x3fef_ffff_ffff_fdc0,
        0x3fb5_3ea6_c725_5e88,
        0x3f4f_d737_be91_4578,
        0x3fef_ffff_ffff_ff70,
        0x3fa3_90e6_939c_d1a6,
    ] {
        around(inputs, bits, 4);
    }
    around(inputs, 0x3fef_ffff_ffff_ffff, 100_000);
}

/// Near 1 and in the |x| > 0.5 half, where asin loses digits (CORE-MATH's
/// database cases are all in its worst-case file).
pub fn asin_extra(inputs: &mut Vec<u64>) {
    around(inputs, 0x3fef_ffff_ffff_ffff, 100_000);
    around(inputs, 0x3fd0_0000_0000_0000, 1000);
}

/// 2^e for -1022 <= e <= 1023.
fn pow2(e: i32) -> f64 {
    f64::from_bits(((e + 1023) as u64) << 52)
}

/// The pairs (y, x) where atan2's fast path or its exactness checks change
/// character. The generator pushes each pair as y then x, like the oracle's
/// argument lists.
pub fn atan2_extra(inputs: &mut Vec<u64>) {
    let mut rng = Rng(0x4154_414e_3200_0001);
    let mut pair = |y: u64, x: u64| {
        for (sy, sx) in [(0, 0), (SIGN, 0), (0, SIGN), (SIGN, SIGN)] {
            inputs.push(y & !SIGN | sy);
            inputs.push(x & !SIGN | sx);
        }
    };
    // y/x at each abscissa of the table of the fast path, and next to it.
    // (The abscissas are k/64, as the table T2 of the C.)
    for k in 0..=64 {
        let t = f64::from(k) / 64.0;
        for x in [
            1.0f64,
            1.5,
            3.0,
            f64::from_bits(0x3fff_ffff_ffff_ffff),
            1e-30,
            1e30,
            f64::from_bits(0x0170_0000_0000_0000),
            f64::from_bits(0x7e70_0000_0000_0000),
        ] {
            let center = (x * t).to_bits();
            for delta in 0..4u64 {
                pair(center.wrapping_add(delta), x.to_bits());
                pair(center.wrapping_sub(delta), x.to_bits());
            }
        }
    }
    // Exponent differences around 53, where the accurate path takes over.
    for ey in 0x3c0..0x3d0u64 {
        for mantissa in [0, 1, MANTISSA, MANTISSA - 1, 0x8_0000_0000_0000] {
            let y = ey << 52 | mantissa;
            for x_mantissa in [0, 1, MANTISSA, 0x8_0000_0000_0000] {
                let x = (ey + 53) << 52 | x_mantissa;
                for delta in 0..3u64 {
                    pair(y, x.wrapping_add(delta));
                    pair(y, x.wrapping_sub(delta));
                    pair(x.wrapping_add(delta), y);
                    pair(x.wrapping_sub(delta), y);
                }
            }
        }
    }
    // Exact tiny quotients (y = x * t exactly), for the exactness checks of
    // the accurate path: x and t on 26 bits, |t| around 2^-27 and smaller, with
    // x from the subnormal range to the largest.
    for _ in 0..200_000 {
        let x_mantissa = rng.next_u64() >> 38 | 1 << 26;
        let t_mantissa = rng.next_u64() >> 38 | 1 << 26;
        let x_exponent = (rng.next_u64() % 1980) as i32 - 990;
        let t_exponent = -((rng.next_u64() % 200) as i32) - 27;
        let x = f64::from(x_mantissa as u32) * pow2(x_exponent - 26);
        let t = f64::from(t_mantissa as u32) * pow2(t_exponent - 26);
        let y = x * t;
        pair(y.to_bits(), x.to_bits());
        pair(y.to_bits() + 1, x.to_bits());
    }
    // The extremes, and values next to the subnormal threshold.
    let tiny = 1u64;
    let huge = 0x7fef_ffff_ffff_ffffu64;
    for y in [
        tiny,
        2,
        3,
        0x000f_ffff_ffff_ffff,
        0x0010_0000_0000_0000,
        huge,
    ] {
        for x in [
            tiny,
            2,
            3,
            0x000f_ffff_ffff_ffff,
            0x0010_0000_0000_0000,
            huge,
        ] {
            pair(y, x);
        }
    }
    // Quotients next to the least normal number 2^-1022, where whether the
    // result underflows (tininess after rounding) depends on the exact quotient
    // and the mode: y = 2^-1022 x moved down by k units of 2^-56 relative (the
    // rounding thresholds of the modes are 2^-53 and 2^-54 below 2^-1022), with
    // the neighbors of y. x is a power of two or random, from 1 to 2^1023.
    let mut windows = |x: f64| {
        let scaled = x * f64::from_bits(0x0010_0000_0000_0000);
        for k in 0..=20u32 {
            let y = scaled.mul_add(-f64::from(k) * pow2(-56), scaled).to_bits();
            for delta in 0..5u64 {
                pair(y.wrapping_add(delta).wrapping_sub(2), x.to_bits());
            }
        }
    };
    for e in 0..=1023 {
        windows(pow2(e));
    }
    for _ in 0..3000 {
        windows(f64::from_bits(
            (0x3ff + rng.next_u64() % 1024) << 52 | rng.next_u64() & MANTISSA,
        ));
    }
    // The same for x below 1, where y = 2^-1022 x is a subnormal of j units of
    // 2^-1074 and the quotient takes values that normal operands cannot reach
    // (between the double below 2^-1022 and 2^-1022).
    for _ in 0..4000 {
        let x = f64::from_bits((971 + rng.next_u64() % 52) << 52 | rng.next_u64() & MANTISSA);
        for k in 0..=20u32 {
            let big = x * pow2(52);
            let j = (big - big * (f64::from(k) * pow2(-56))).round() as u64;
            for delta in 0..5u64 {
                pair(j.wrapping_add(delta).wrapping_sub(2).max(1), x.to_bits());
            }
        }
    }
}

mod acospi_exceptions;
mod algebraic;
mod databases;
mod exp_family;
mod gamma;
mod hypot_cases;
mod invpi;
mod logp1;
mod pow_cases;
mod trig;
mod trigpi;

pub use algebraic::{cbrt_extra, log1p_extra, rsqrt_extra};
pub use databases::{
    acosh_extra, asinh_extra, atanh_extra, cosh_extra, erf_extra, erfc_extra, log10_extra,
    sinh_extra, tanh_extra,
};
pub use exp_family::{exp2_extra, exp2m1_extra, exp10_extra, exp10m1_extra, expm1_extra};
pub use gamma::{lgamma_extra, tgamma_extra};
pub use hypot_cases::hypot_extra;
pub use invpi::{acospi_extra, asinpi_extra, atan2pi_extra, atanpi_extra};
pub use logp1::{log2p1_extra, log10p1_extra};
pub use pow_cases::pow_extra;
pub use trig::{tan_extra, trig_extra};
pub use trigpi::trigpi_extra;
