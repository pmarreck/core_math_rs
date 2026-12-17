//! The special inputs of hypot.

use crate::{MANTISSA, Rng, SIGN};

/// The pairs (x, y) where hypot changes character, pushed as x then y: two
/// subnormals (the C's integer path), Pythagorean pairs scaled by powers of
/// two (exact results, from the subnormal range to the overflow limit),
/// those pairs moved by an ulp, arguments whose results are near the
/// overflow limit, and pairs 27 and 28 binades apart (the C's far branch).
pub fn hypot_extra(inputs: &mut Vec<u64>) {
    let mut signs = Rng(0x4859_504f_0000_0001);
    let mut pair = |x: u64, y: u64| {
        let (sx, sy) = (signs.next_u64() & SIGN, signs.next_u64() & SIGN);
        inputs.push(x | sx);
        inputs.push(y | sy);
    };
    // Two subnormals, with a mantissa of every length.
    let mut rng = Rng(0x4859_504f_0000_0002);
    for _ in 0..300_000 {
        let a = rng.next_u64() >> (12 + rng.next_u64() % 52);
        let b = rng.next_u64() >> (12 + rng.next_u64() % 52);
        pair(a & MANTISSA, b & MANTISSA);
    }
    // Pythagorean pairs (m^2 - n^2, 2 m n), scaled by 2^e: exact results.
    for m in 2..=400u64 {
        for n in 1..m {
            let (a, b) = (m * m - n * n, 2 * m * n);
            for e in [-1074, -1000, -600, -30, 0, 7, 500, 960, 1000] {
                let scale = |v: u64| -> f64 { v as f64 * 2f64.powi(e / 2) * 2f64.powi(e - e / 2) };
                let (x, y) = (scale(a), scale(b));
                if x.is_finite() && y.is_finite() {
                    pair(x.to_bits(), y.to_bits());
                    pair(x.to_bits() + 1, y.to_bits());
                    pair(x.to_bits(), y.to_bits().wrapping_sub(1));
                }
            }
        }
    }
    // Large Pythagorean pairs (26-bit m and n: 53-bit results), scaled to
    // the subnormal range, around 1 and to the top of the range.
    let mut rng = Rng(0x4859_504f_0000_0003);
    for _ in 0..200_000 {
        let m = (rng.next_u64() >> 38) | 1 << 25;
        let n = rng.next_u64() % m;
        let (a, b) = (m * m - n * n, 2 * m * n);
        for e in [-1126, -1074, -540, 0, 970] {
            let scale = |v: u64| -> f64 { v as f64 * 2f64.powi(e / 2) * 2f64.powi(e - e / 2) };
            pair(scale(a).to_bits(), scale(b).to_bits());
        }
    }
    // Results near the overflow limit.
    for _ in 0..200_000 {
        let exponent = 0x7fb + rng.next_u64() % 4;
        let x = exponent << 52 | (rng.next_u64() & MANTISSA);
        let y = (0x7fa + rng.next_u64() % 5) << 52 | (rng.next_u64() & MANTISSA);
        pair(x.min(0x7fef_ffff_ffff_ffff), y.min(0x7fef_ffff_ffff_ffff));
    }
    pair(0x7fef_ffff_ffff_ffff, 0x7fef_ffff_ffff_ffff);
    pair(0x7fef_ffff_ffff_ffff, 1);
    pair(0x7fef_ffff_ffff_ffff, 0x7c90_0000_0000_0000);
    // Pairs 26 to 29 binades apart, with the mantissas at their edges.
    for exponent in [0x001u64, 0x3ff, 0x5aa, 0x7e3] {
        for gap in 26..=29u64 {
            for mantissa in [0, 1, MANTISSA, 0x8_0000_0000_0000] {
                for y_mantissa in [0, MANTISSA, 0x8_0000_0000_0000] {
                    let y = (exponent - gap.min(exponent - 1)) << 52 | y_mantissa;
                    pair(exponent << 52 | mantissa, y);
                }
            }
        }
    }
}
