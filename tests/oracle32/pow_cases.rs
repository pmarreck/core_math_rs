//! The special pairs of `powf` (the arguments in the C's order: x, then y).

/// `bits` and its `radius` neighbors on each side, as a list.
fn near(bits: u32, radius: u32) -> Vec<u32> {
    (0..=2 * radius)
        .map(|k| bits.wrapping_add(k).wrapping_sub(radius))
        .collect()
}

/// The float nearest to `value`, as bits.
fn bits(value: f64) -> u32 {
    (value as f32).to_bits()
}

/// The pairs of `powf` whose result is exact or near it: powers of two with every exponent and
/// the exponents the C's `is_exact` accepts (`y = n 2^-k`), the integer powers of the small
/// odd numbers, the squares and fourth powers with their roots, and negative `x` with integer
/// and non-integer `y`.
fn exact_pairs(inputs: &mut Vec<u32>) {
    let exponents = [
        0.5f64,
        0.25,
        0.75,
        1.5,
        2.5,
        0.125,
        3.0,
        4.0,
        5.0,
        7.0,
        15.0,
        16.0,
        2.0,
        1.0,
        0.0,
        -0.5,
        -0.25,
        -1.0,
        -2.0,
        -3.0,
        -1.5,
        -4.0,
        -8.0,
        1.0 / 3.0,
        100.0,
        127.0,
        128.0,
        -127.0,
        -149.0,
        -150.0,
        149.0,
        30.0,
        31.0,
        32.0,
        33.0,
        24.0,
        25.0,
        12.0,
        6.0,
        9.0,
        10.0,
        11.0,
        13.0,
        14.0,
    ];
    for e in -149..=127i32 {
        let x = (2f64.powi(e)) as f32;
        for &y in &exponents {
            inputs.extend([x.to_bits(), bits(y)]);
            inputs.extend([(-x).to_bits(), bits(y)]);
            inputs.extend([x.to_bits(), bits(-y)]);
        }
    }
    for m in (1..=200u32).step_by(2) {
        for e in [-60, -20, -2, -1, 0, 1, 2, 7, 40] {
            let x = f64::from(m) * 2f64.powi(e);
            for &y in &exponents {
                inputs.extend([bits(x), bits(y)]);
                inputs.extend([bits(-x), bits(y)]);
            }
            // The square and the fourth power of x with the roots as exponents.
            let (square, fourth) = (x * x, x * x * x * x);
            for (value, root) in [(square, 0.5), (fourth, 0.25), (fourth, 0.75), (square, 1.5)] {
                if (value as f32) as f64 == value {
                    inputs.extend([bits(value), bits(root)]);
                    inputs.extend([bits(value), bits(-root)]);
                }
            }
        }
    }
    // A few integers: a power of an odd number just above and below the 24 bits.
    for (m, y) in [
        (3u32, 14u32),
        (3, 15),
        (3, 16),
        (5, 10),
        (5, 11),
        (7, 8),
        (7, 9),
        (9, 7),
        (9, 8),
        (255, 3),
        (256, 3),
        (257, 2),
        (4095, 2),
        (4097, 2),
        (15, 6),
        (17, 6),
        (63, 4),
        (65, 4),
    ] {
        inputs.extend([bits(f64::from(m)), bits(f64::from(y))]);
        inputs.extend([bits(-f64::from(m)), bits(f64::from(y))]);
    }
}

/// `powf`: the arguments where `y log2 x` is near the limits of the C's range (the overflow at
/// 2^128 and the underflow below 2^-150), for several `x`, with the neighbors of `y`.
pub fn powf_extra(inputs: &mut Vec<u32>) {
    exact_pairs(inputs);
    let bases = [
        2.0f64,
        3.0,
        10.0,
        1.5,
        0.75,
        0.5,
        1e-10,
        1e10,
        1.0 + 2f64.powi(-23),
        1.0 - 2f64.powi(-24),
        1.0 + 2f64.powi(-12),
        0.999,
        1.001,
        4.0,
        65536.0,
        0.1,
        100.0,
        1.0000001,
        7.0,
    ];
    for &x in &bases {
        let log2 = x.log2();
        for limit in [
            128.0f64, 127.0, 149.0, 150.0, 126.0, 125.0, 127.99, 149.9, 1e-7, 3e-8,
        ] {
            for sign in [1.0, -1.0] {
                let y = sign * limit / log2;
                for delta in near(bits(y), 8) {
                    inputs.extend([bits(x), delta]);
                    inputs.extend([bits(1.0 / x), delta]);
                    if (y as f32).fract() == 0.0 {
                        inputs.extend([bits(-x), delta]);
                    }
                }
            }
        }
    }
    // Negative x with integer and non-integer y.
    for x in [-1.0f64, -2.0, -0.5, -3.0, -1.5, -1e-10, -1e10, -0.75] {
        for y in [
            1.0f64,
            2.0,
            3.0,
            0.5,
            1.5,
            -1.0,
            -2.0,
            -3.0,
            2.0f64.powi(23),
            2.0f64.powi(24),
            2.0f64.powi(25),
            2.0f64.powi(30),
            2.0f64.powi(100),
            8388609.0,
            16777215.0,
            16777217.0,
        ] {
            inputs.extend([bits(x), bits(y)]);
            inputs.extend([bits(x), bits(-y)]);
        }
    }
    // Negative x with integer y (odd and even), from a fixed generator.
    let mut state = 0x9e37_79b9_7f4a_7c15u64;
    let mut next = || {
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (state >> 33) as u32
    };
    for _ in 0..100_000 {
        let x = -f64::from(next() % 1_000_000 + 1) / 1000.0;
        let y = f64::from(next() % 400) - 200.0;
        inputs.extend([bits(x), bits(y)]);
    }
    // The tiny |z| branch: x near 1 with ordinary y.
    for k in 0..64u32 {
        for y in [1.0f64, 2.0, 0.5, 3.0, 100.0, -1.0, -7.0, 1000.0, 3.7e5] {
            inputs.extend([0x3f80_0000 + k, bits(y)]);
            inputs.extend([0x3f80_0000 - k, bits(y)]);
        }
    }
}
