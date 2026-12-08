//! The special inputs of pow.

use crate::{MANTISSA, Rng};

/// The pairs (x, y) where pow changes character, pushed as x then y: integer
/// and half-integer exponents of a few bases (negative bases too for the
/// integers), small integers raised to every exponent that might be exact,
/// the squares with a root exponent, the powers of two, x next to 1, the
/// arguments whose result is next to the overflow and underflow limits
/// (y log2(x) near 1024, -1022, -1074 and -1075), and random pairs from the
/// domain of the benchmark and the neighborhood of 1.
pub fn pow_extra(inputs: &mut Vec<u64>) {
    let mut rng = Rng(0x504f_5700_0000_0001);
    let mut pair = |x: f64, y: f64| {
        inputs.push(x.to_bits());
        inputs.push(y.to_bits());
    };
    // Integer and half-integer exponents.
    for x in [
        2.0f64,
        3.0,
        5.0,
        7.0,
        10.0,
        0.5,
        1.5,
        0.1,
        1.000_000_000_000_000_2,
        0.999_999_999_999_999_9,
        1e10,
        1e-10,
        123_456.789,
        std::f64::consts::E,
        std::f64::consts::SQRT_2,
        f64::MAX,
        f64::MIN_POSITIVE,
        5e-324,
    ] {
        for k in -2200..=2200 {
            let y = f64::from(k) / 2.0;
            pair(x, y);
            if k % 2 == 0 {
                pair(-x, y);
            }
        }
    }
    // Small integers to the exponents n * 2^-f (exact when the power is an
    // integer), and their squares to the root exponents.
    for m in 1..=300u32 {
        let x = f64::from(m);
        for n in 0..=40u32 {
            pair(x, f64::from(n));
            pair(-x, f64::from(n));
            pair(x * x, f64::from(n) / 2.0);
            pair(x * x * x * x, f64::from(n) / 4.0);
            pair(x * x * x * x * x * x * x * x, f64::from(n) / 8.0);
            pair(x, -f64::from(n));
            pair(1.0 / x, f64::from(n));
        }
    }
    // The powers of two to the exponents with a few bits (exact or not).
    for e in -1074..=1023i32 {
        let x = if e < -1022 {
            f64::from_bits(1u64 << (e + 1074))
        } else {
            f64::from_bits(((e + 1023) as u64) << 52)
        };
        for y in [
            0.5,
            1.5,
            2.0,
            3.0,
            -1.0,
            -2.0,
            0.25,
            0.75,
            1.25,
            -0.5,
            7.0,
            33.0,
            34.0,
            35.0,
            0.125,
            1.0 / 32.0,
            -1.0 / 3.0,
            1e-5,
            1e5,
        ] {
            pair(x, y);
            pair(-x, y);
        }
    }
    // x next to 1, with y small, moderate and huge.
    for delta in 0..2000u64 {
        for center in [0x3ff0_0000_0000_0000u64, 0x3fef_ffff_ffff_ffff] {
            for x in [center + delta, center - delta] {
                for y in [
                    1e-5,
                    0.5,
                    1.0,
                    2.0,
                    3.0,
                    10.0,
                    100.0,
                    1e3,
                    1e6,
                    1e9,
                    1e12,
                    1e15,
                    1e17,
                    4.5e15,
                    -1e6,
                    -1e12,
                    -3.0,
                    9.007_199_254_740_992e15,
                ] {
                    pair(f64::from_bits(x), y);
                    pair(f64::from_bits(x), -y);
                }
            }
        }
    }
    // Results next to the overflow and underflow limits: y = target / log2(x),
    // a few ulps around it.
    for x in [
        2.0f64,
        3.0,
        5.0,
        10.0,
        0.5,
        0.9,
        1.1,
        1.000_000_1,
        1e-300,
        1e300,
        1e-5,
        12345.678,
        5e-324,
        f64::MAX,
        1.7e308,
        2.0e-308,
        1.000_000_000_000_01,
    ] {
        let l2 = libm::log2(x);
        for target in [
            1023.0, 1023.99, 1024.0, 1024.01, 1025.0, 1030.0, -1021.99, -1022.0, -1022.01, -1050.0,
            -1073.99, -1074.0, -1074.4, -1074.5, -1074.6, -1075.0, -1075.5, -1076.0, 709.78, 744.4,
            -745.2, -708.4,
        ] {
            let y = (target / l2).to_bits();
            for delta in 0..4u64 {
                pair(x, f64::from_bits(y + delta));
                pair(x, f64::from_bits(y - delta));
                pair(-x, f64::from_bits(y + delta));
            }
        }
    }
    // Random pairs from the benchmark's domain, x in [0, 6] and y in [-12, -6],
    // and from the neighborhood of the integers.
    for _ in 0..300_000 {
        let x = 6.0 * rng.unit();
        pair(x, rng.unit() * 6.0 - 12.0);
        pair(x, (rng.unit() * 100.0).floor() - 50.0);
        pair(-x, (rng.unit() * 100.0).floor() - 50.0);
        pair(x, rng.unit() * 100.0 - 50.0);
    }
    // Random pairs of random mantissas and exponents spread around 1.
    for _ in 0..300_000 {
        let x = f64::from_bits((0x3f0 + rng.next_u64() % 0x20) << 52 | (rng.next_u64() & MANTISSA));
        let y = f64::from_bits((0x3e0 + rng.next_u64() % 0x50) << 52 | (rng.next_u64() & MANTISSA));
        pair(x, y);
        pair(x, -y);
    }
}
