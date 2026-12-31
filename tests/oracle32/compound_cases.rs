//! The special pairs of `compoundf` (the arguments in the C's order: x, then y).

use super::inputs::SIGN;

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

/// `compoundf`: x = -1 and its neighbors, the zero, tiny and huge x, and the arguments where
/// `y log2(1 + x)` is near the limits of the C's range.
pub fn compoundf_extra(inputs: &mut Vec<u32>) {
    // In downward mode, 1 + x rounds to 1 in binary64, while the
    // accurate logarithm retains x. The power lies just below a float.
    // The final conversion must round down. On neighboring inputs
    // the C can confuse the rounded sum with an exact power of two.
    for (x, y) in [
        (0x2528_0a81, 0xcdc3_0000),
        (0x252e_4ffb, 0xd276_0000),
        (0x253a_97f5, 0xd2c9_0000),
        (0x254e_7f8f, 0xd2fe_0000),
    ] {
        inputs.extend([x - 1, y, x, y, x + 1, y]);
    }
    // The neighbors of -1 and of 0 against many y.
    let ys = [
        1.0f64, 2.0, 3.0, 0.5, -1.0, -2.0, 1.5, 100.0, -100.0, 1e10, -1e10, 0.25, -0.25, 15.0,
        16.0, 24.0, 25.0,
    ];
    for delta in 0..=16u32 {
        for base in [
            0xbf80_0000u32,
            0xbf7f_ffff,
            0x0000_0000,
            0x8000_0000,
            0x3f80_0000,
        ] {
            for x in [base.wrapping_add(delta), base.wrapping_sub(delta)] {
                for &y in &ys {
                    inputs.extend([x, bits(y)]);
                }
            }
        }
    }
    // Tiny x (the C's branch for |x| < 2^-29) and x around it.
    for e in 90..=126u32 {
        for mantissa in [0u32, 1, 0x40_0000, 0x7f_ffff, 0x12_3456] {
            for &y in &ys {
                inputs.extend([e << 23 | mantissa, bits(y)]);
                inputs.extend([e << 23 | mantissa | SIGN, bits(y)]);
            }
        }
    }
    // The pairs where y log2(1+x) is near +-128 and +-150, for several x.
    for x in [
        1.0f64,
        3.0,
        9.0,
        1e5,
        1e10,
        1e30,
        3e38,
        0.5,
        -0.5,
        -0.9,
        -0.99999,
        2f64.powi(-20),
        2f64.powi(-10),
        0.001,
        -0.001,
    ] {
        let log2 = (1.0 + x).log2();
        for limit in [
            128.0f64, 127.0, 149.0, 150.0, 126.0, 125.0, 127.99, 149.9, 1e-7, 3e-8, 1.5e-7,
        ] {
            for sign in [1.0, -1.0] {
                let y = sign * limit / log2;
                for delta in near(bits(y), 8) {
                    inputs.extend([bits(x), delta]);
                }
            }
        }
    }
    // The exact and midpoint cases of the C's `is_exact_or_midpoint`: 1+x a power of two or a
    // small integer with y an integer or n 2^-k.
    for e in -30..=30i32 {
        let x = 2f64.powi(e) - 1.0;
        for &y in &[
            1.0f64, 2.0, 3.0, 0.5, 0.25, -1.0, -2.0, -0.5, 4.0, 8.0, 15.0, 16.0, 24.0, 7.0, -7.0,
            0.75,
        ] {
            signed_pairs_one(inputs, bits(x), bits(y));
        }
    }
    for m in 2..=40u32 {
        for &y in &[
            1.0f64, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 15.0, 16.0, 0.5, 0.25, 1.5, 2.5,
        ] {
            let x = f64::from(m) - 1.0;
            signed_pairs_one(inputs, bits(x), bits(y));
            let square = f64::from(m * m) - 1.0;
            if (square as f32) as f64 == square {
                signed_pairs_one(inputs, bits(square), bits(0.5 * y));
            }
        }
    }
}

/// The pair as it is (compound has no symmetry): `x` and `y` and the pair with `y` negated.
fn signed_pairs_one(inputs: &mut Vec<u32>, x: u32, y: u32) {
    inputs.extend([x, y, x, y ^ SIGN]);
}
