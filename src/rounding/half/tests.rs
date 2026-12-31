//! The conversions to binary16 against an independent computation in
//! integers, rounding the exact value by comparing the discarded bits.

use super::*;
use crate::rounding::tests::Rng;
use crate::rounding::{Downward, Nearest, TowardZero, Upward};

fn modes() -> [RoundingMode; 4] {
    [
        RoundingMode::Nearest,
        RoundingMode::Upward,
        RoundingMode::Downward,
        RoundingMode::TowardZero,
    ]
}

/// The bits of the exact value `m * 2^e` (`m` nonzero, signed) rounded to a
/// binary16 in the mode, by integer arithmetic: the quantum of the result is
/// 2^q with q the larger of the value's exponent minus 10 and -24, the
/// significand `n` is at most 2048, and the bits are put together by hand.
fn reference(m: i128, e: i32, mode: RoundingMode) -> u16 {
    let negative = m < 0;
    let magnitude = m.unsigned_abs();
    let top = 127 - magnitude.leading_zeros() as i32 + e; // 2^top <= |value| < 2^(top+1)
    let mut q = (top - 10).max(-24);
    let shift = q - e;
    let (mut n, remainder, half) = if shift <= 0 {
        (magnitude << -shift, 0u128, 1u128)
    } else if shift >= 127 {
        (0, magnitude, u128::MAX)
    } else {
        (
            magnitude >> shift,
            magnitude & ((1u128 << shift) - 1),
            1u128 << (shift - 1),
        )
    };
    let up = match mode {
        RoundingMode::Nearest => remainder > half || (remainder == half && n & 1 == 1),
        RoundingMode::Upward => !negative && remainder != 0,
        RoundingMode::Downward => negative && remainder != 0,
        RoundingMode::TowardZero => false,
    };
    n += u128::from(up);
    if n == 2048 {
        n = 1024;
        q += 1;
    }
    let sign = if negative { 0x8000u16 } else { 0 };
    // The value n * 2^q, with n < 1024 a subnormal (q is -24), and otherwise
    // 1.f * 2^(q + 10), whose exponent field is q + 25.
    let overflow = n >= 1024 && q + 25 >= 31;
    if overflow {
        // The infinity or the largest finite value, as the mode says.
        let infinity = match mode {
            RoundingMode::Nearest => true,
            RoundingMode::Upward => !negative,
            RoundingMode::Downward => negative,
            RoundingMode::TowardZero => false,
        };
        return sign | if infinity { 0x7c00 } else { 0x7bff };
    }
    let field = if n >= 1024 {
        (((q + 25) as u16) << 10) | (n as u16 - 1024)
    } else {
        n as u16
    };
    sign | field
}

/// `to_f16` in the mode named at run time, from a float.
fn convert_float(mode: RoundingMode, x: f32) -> u16 {
    match mode {
        RoundingMode::Nearest => to_f16::<Nearest>(x),
        RoundingMode::Upward => to_f16::<Upward>(x),
        RoundingMode::Downward => to_f16::<Downward>(x),
        RoundingMode::TowardZero => to_f16::<TowardZero>(x),
    }
    .to_bits()
}

/// `to_f16_from_f64` in the mode named at run time.
fn convert_double(mode: RoundingMode, d: f64) -> u16 {
    match mode {
        RoundingMode::Nearest => to_f16_from_f64::<Nearest>(d),
        RoundingMode::Upward => to_f16_from_f64::<Upward>(d),
        RoundingMode::Downward => to_f16_from_f64::<Downward>(d),
        RoundingMode::TowardZero => to_f16_from_f64::<TowardZero>(d),
    }
    .to_bits()
}

/// `(m, e)` with `d = m * 2^e` exactly, for a finite nonzero double.
fn split(d: f64) -> (i128, i32) {
    let bits = d.to_bits();
    let exponent = ((bits >> 52) & 0x7ff) as i32;
    let fraction = (bits & ((1 << 52) - 1)) as i128;
    let (m, e) = if exponent == 0 {
        (fraction, -1074)
    } else {
        (fraction | (1 << 52), exponent - 1075)
    };
    let zeros = m.trailing_zeros();
    let (m, e) = (m >> zeros, e + zeros as i32);
    (if d < 0.0 { -m } else { m }, e)
}

/// The value of a finite binary16's bits as a double, by integers (not by the
/// language's conversion, which the conversions under test use).
fn value_of(bits: u16) -> f64 {
    let magnitude = bits & 0x7fff;
    let (field, fraction) = (i32::from(magnitude >> 10), i32::from(magnitude & 0x3ff));
    let value = if field == 0 {
        f64::from(fraction) * 2f64.powi(-24)
    } else {
        f64::from(1024 + fraction) * 2f64.powi(field - 25)
    };
    if bits >> 15 == 1 { -value } else { value }
}

/// Doubles at the places where the conversion changes character: every
/// binary16 (all 31744 finite values and their negatives), the midpoint with
/// each neighbor, and a double-ulp either side of both.
fn edge_doubles() -> Vec<f64> {
    let mut edges = vec![0.0, 1.0, 1.5, 65504.0, 65520.0, 1e300, 1e-300, f64::MAX];
    for bits in 0..0x7bffu16 {
        let (here, next) = (value_of(bits), value_of(bits + 1));
        for c in [here, (here + next) / 2.0, next] {
            for delta in -2i64..=2 {
                edges.push(f64::from_bits((c.to_bits() as i64 + delta) as u64));
            }
        }
    }
    // The overflow end: the largest value and the midpoint above it, 65520.
    for c in [
        65504.0f64,
        65512.0,
        65519.99999999999,
        65520.0,
        65520.00000000001,
    ] {
        edges.push(c);
    }
    // Below half the least subnormal and around it.
    let least = 2f64.powi(-24);
    for scale in [0.25, 0.5, 0.75, 1.0, 1.25, 1.5, 2.0, 2.5] {
        edges.push(least * scale);
        edges.push(least * scale * (1.0 + f64::EPSILON));
        edges.push(least * scale * (1.0 - f64::EPSILON));
    }
    edges
}

#[test]
fn the_reference_makes_the_bits_of_known_values() {
    // 1, 1 + 2^-10, the largest, the least subnormal, the least normal.
    for (m, e, mode, bits) in [
        (1i128, 0, RoundingMode::Nearest, 0x3c00u16),
        (1025, -10, RoundingMode::Nearest, 0x3c01),
        (2047, 5, RoundingMode::Nearest, 0x7bff),
        (1, -24, RoundingMode::Nearest, 0x0001),
        (1, -14, RoundingMode::Nearest, 0x0400),
        // 65520 is the midpoint above the largest value: a tie to even goes to infinity.
        (4095, 4, RoundingMode::Nearest, 0x7c00),
        (4095, 4, RoundingMode::TowardZero, 0x7bff),
        (4095, 4, RoundingMode::Downward, 0x7bff),
        (4095, 4, RoundingMode::Upward, 0x7c00),
        // A quarter of the least subnormal: zero, or the least subnormal away from zero.
        (1, -26, RoundingMode::Nearest, 0),
        (1, -26, RoundingMode::Upward, 1),
        (-1, -26, RoundingMode::Upward, 0x8000),
        (-1, -26, RoundingMode::Downward, 0x8001),
        // 1 + 2^-11 is a tie: to even gives 1; 1 + 3 * 2^-11 ties to 1 + 2^-9.
        (2049, -11, RoundingMode::Nearest, 0x3c00),
        (2051, -11, RoundingMode::Nearest, 0x3c02),
    ] {
        assert_eq!(reference(m, e, mode), bits, "{m} * 2^{e} {mode:?}");
    }
}

#[test]
fn a_float_and_a_double_convert_to_a_binary16_as_the_integer_reference_rounds_them() {
    let mut count = 0usize;
    let mut check = |d: f64| {
        if d == 0.0 || !d.is_finite() {
            return;
        }
        let (m, e) = split(d);
        for mode in modes() {
            for sign in [1.0, -1.0] {
                let value = sign * d;
                let (m, e) = (if sign < 0.0 { -m } else { m }, e);
                let want = reference(m, e, mode);
                let got = convert_double(mode, value);
                assert!(
                    got == want,
                    "{mode:?}: {value:e} ({:#018x}) converts to {got:#06x}, not {want:#06x}",
                    value.to_bits()
                );
                count += 1;
                // A double that is a float converts the same from the float.
                let float = value as f32;
                if f64::from(float) == value {
                    let got = convert_float(mode, float);
                    assert!(
                        got == want,
                        "{mode:?}: the float {float:e} converts to {got:#06x}, not {want:#06x}"
                    );
                    count += 1;
                }
            }
        }
    };
    for d in edge_doubles() {
        check(d);
    }
    let mut rng = Rng(0x4631_3600_c0de);
    for _ in 0..400_000 {
        let r = rng.next();
        check(f64::from_bits(r));
        // Every exponent of the binary16 range and the subnormal range below it, with a margin.
        let e = 1023 - 28 + r % 46; // 2^-28 ... 2^17
        check(f64::from_bits(e << 52 | (rng.next() & ((1 << 52) - 1))));
        // A value whose float is not it: a double next to a tie of binary16 values, which
        // rounding through a float would move across the tie.
        let bits = (rng.next() % 0x7bff) as u16;
        let tie = (value_of(bits) + value_of(bits + 1)) / 2.0;
        check(f64::from_bits(tie.to_bits() + 1));
        check(f64::from_bits(tie.to_bits() - 1));
        check(tie);
    }
    assert!(count > 5_000_000, "only {count} conversions were compared");
}

#[test]
fn every_float_converts_as_the_integer_reference_rounds_it() {
    // The floats whose binary16 conversion is not trivial: the exponents from
    // 2^-26 to 2^17, with the 13 extra significand bits that are rounded away
    // (every pattern of the bits next to the cut and a spread of the others).
    let mut count = 0usize;
    for exponent in 101u32..=144 {
        for low in (0..(1u32 << 13))
            .step_by(37)
            .chain([0, 0x1000, 0x0fff, 0x1001, 0x1fff])
        {
            for high in [0u32, 1, 0x155, 0x2aa, 0x3fe, 0x3ff] {
                let bits = exponent << 23 | high << 13 | low;
                for float in [f32::from_bits(bits), -f32::from_bits(bits)] {
                    let (m, e) = split(f64::from(float));
                    for mode in modes() {
                        let want = reference(m, e, mode);
                        let got = convert_float(mode, float);
                        assert!(
                            got == want,
                            "{mode:?}: {float:e} ({:#010x}) converts to {got:#06x}, not {want:#06x}",
                            float.to_bits()
                        );
                        count += 1;
                    }
                }
            }
        }
    }
    assert!(count > 100_000, "only {count} conversions were compared");
}

#[test]
fn infinities_zeros_and_nan_convert_as_they_are() {
    for mode in modes() {
        assert_eq!(convert_double(mode, f64::INFINITY), 0x7c00);
        assert_eq!(convert_double(mode, f64::NEG_INFINITY), 0xfc00);
        assert_eq!(convert_double(mode, 0.0), 0);
        assert_eq!(convert_double(mode, -0.0), 0x8000);
        assert_eq!(convert_float(mode, f32::INFINITY), 0x7c00);
        assert_eq!(convert_float(mode, f32::NEG_INFINITY), 0xfc00);
        assert_eq!(convert_float(mode, 0.0), 0);
        assert_eq!(convert_float(mode, -0.0), 0x8000);
        assert!(f16::from_bits(convert_double(mode, f64::NAN)).is_nan());
        assert!(f16::from_bits(convert_float(mode, f32::NAN)).is_nan());
    }
    // The largest float overflows: the infinity or the largest value, as the mode says.
    assert_eq!(convert_float(RoundingMode::Nearest, f32::MAX), 0x7c00);
    assert_eq!(convert_float(RoundingMode::Upward, f32::MAX), 0x7c00);
    assert_eq!(convert_float(RoundingMode::Downward, f32::MAX), 0x7bff);
    assert_eq!(convert_float(RoundingMode::TowardZero, f32::MAX), 0x7bff);
    assert_eq!(convert_float(RoundingMode::Downward, -f32::MAX), 0xfc00);
    assert_eq!(convert_float(RoundingMode::Upward, -f32::MAX), 0xfbff);
}

/// A double that is within half a double-ulp of a tie of binary16 values is
/// converted by one rounding: through a float it would round twice and move
/// across the tie, which is why `to_f16_from_f64` is not `to_f16(d as f32)`.
#[test]
fn a_double_just_above_a_tie_is_not_rounded_through_a_float() {
    // 1 + 2^-11 is the tie between 1 and 1 + 2^-10; 2^-40 above it is not a float.
    let d = 1.0 + 2f64.powi(-11) + 2f64.powi(-40);
    assert_eq!(convert_double(RoundingMode::Nearest, d), 0x3c01);
    assert_eq!(convert_float(RoundingMode::Nearest, d as f32), 0x3c00);
}

/// `next_up16` and `next_down16` give the adjacent value, for every pattern that
/// is not a NaN and not the infinity they would step past: the least value above
/// (below) in the order of the values, a zero of either sign being one value, whose
/// next up is the least subnormal, and the zero reached by stepping from a value of
/// the other sign has the sign of the value stepped from.
#[test]
fn the_next_value_up_and_down_is_the_adjacent_one_for_every_pattern() {
    // The finite values and the infinities in increasing order, by their key: the
    // magnitude with the sign, and zero for both zeros.
    let key = |bits: u16| -> i32 {
        let magnitude = i32::from(bits & 0x7fff);
        if bits >> 15 == 1 {
            -magnitude
        } else {
            magnitude
        }
    };
    for bits in 0..=u16::MAX {
        if is_nan(bits) {
            continue;
        }
        if bits != 0x7c00 {
            // The least key above this one.
            let above = key(bits) + 1;
            // Stepping a negative value up to zero gives -0, the sign of the value stepped from.
            let want = if above > 0 {
                above as u16
            } else if above == 0 && bits >> 15 == 0 {
                0
            } else {
                (-above) as u16 | 0x8000
            };
            assert_eq!(next_up16(bits), want, "next_up16({bits:#06x})");
        }
        if bits != 0xfc00 {
            let below = key(bits) - 1;
            // Stepping a positive value down to zero gives +0.
            let want = if below > 0 || (below == 0 && bits >> 15 == 0) {
                below as u16
            } else {
                (-below) as u16 | 0x8000
            };
            assert_eq!(next_down16(bits), want, "next_down16({bits:#06x})");
        }
    }
}

fn is_nan(bits: u16) -> bool {
    bits & 0x7fff > 0x7c00
}
