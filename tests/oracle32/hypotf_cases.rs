//! The special pairs of `hypotf`, and the helpers the cases of the functions of two arguments
//! share.

use super::inputs::SIGN;

/// Both orders and all four signs of the pair of floats `x` and `y` (bits).
pub fn signed_pairs(inputs: &mut Vec<u32>, x: u32, y: u32) {
    for (a, b) in [(x, y), (y, x)] {
        for (sa, sb) in [(0, 0), (SIGN, 0), (0, SIGN), (SIGN, SIGN)] {
            inputs.extend([a | sa, b | sb]);
        }
    }
}

/// The primitive Pythagorean triples (a, b, c) with `m` below `limit`.
fn pythagorean_triples(limit: u32) -> Vec<(u32, u32, u32)> {
    let mut triples = Vec::new();
    for m in 2..limit {
        for n in 1..m {
            // Primitive: coprime, of opposite parity.
            let (mut p, mut q) = (m, n);
            while q != 0 {
                (p, q) = (q, p % q);
            }
            if p == 1 && (m - n) % 2 == 1 {
                triples.push((m * m - n * n, 2 * m * n, m * m + n * n));
            }
        }
    }
    triples
}

/// The float `value * 2^shift` where it is exact, as bits.
fn scaled_exactly(value: u32, shift: i32) -> Option<u32> {
    let scaled = f64::from(value) * 2f64.powi(shift);
    let float = scaled as f32;
    (f64::from(float) == scaled && float.is_finite()).then(|| float.to_bits())
}

/// The special pairs of `hypotf`: the Pythagorean triples scaled by powers of two (the results
/// are exact floats, subnormal ones included), the ratio where the C takes its shortcut
/// (`y < x * 0x1.fffffep-13`) at every exponent, the overflow of the sum of the squares, and the
/// small subnormal pairs whose hypotenuse is tiny.
pub fn hypotf_extra(inputs: &mut Vec<u32>) {
    for (a, b, _) in pythagorean_triples(40) {
        for shift in (-149..=127)
            .step_by(5)
            .chain([-149, -148, -147, 100, 103, 104, 110])
        {
            if let (Some(x), Some(y)) = (scaled_exactly(a, shift), scaled_exactly(b, shift)) {
                signed_pairs(inputs, x, y);
            }
        }
    }
    for exponent in 20..=254u32 {
        for mantissa in [0, 0x40_0000, 0x7f_ffff] {
            let x = f32::from_bits(exponent << 23 | mantissa);
            for ratio in [
                f64::from_bits(0x3f2f_ffff_e000_0000),
                2f64.powi(-12),
                2f64.powi(-13),
            ] {
                let y = (f64::from(x) * ratio) as f32;
                for delta in 0..=4u32 {
                    signed_pairs(inputs, x.to_bits(), y.to_bits().wrapping_add(delta));
                    signed_pairs(inputs, x.to_bits(), y.to_bits().wrapping_sub(delta));
                }
            }
        }
    }
    // The sum of the squares near the overflow of the result.
    for x in 0..8u32 {
        for y in [
            0x7f7f_ffffu32,
            0x7f35_04f3,
            0x7f35_04f4,
            0x7f00_0000,
            0x7ef0_0000,
            0x7e80_0000,
        ] {
            signed_pairs(inputs, 0x7f7f_ffff - x, y - x);
        }
    }
    // Subnormal pairs, and pairs around the least normal, whose hypotenuse is tiny.
    for i in 0..=40u32 {
        for j in 0..=40u32 {
            signed_pairs(inputs, i, j);
            signed_pairs(inputs, 0x7f_ffff - i, j);
            signed_pairs(inputs, 0x80_0000 + i, j);
        }
    }
}
