//! `round_div` against a reference that shares none of its integer code: the
//! quotient to nearest, its exact remainder from one fused multiply-add, and
//! the helper `round_sum` moving the quotient by a tiny number of the sign
//! of the remainder (the construction `sqrt` of `scale.rs` uses).

use super::*;
use crate::rounding::{Downward, Nearest, TowardZero, Upward, round_sum};

/// A splitmix64 generator, for fixed pseudo-random inputs.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    /// A double with an exponent within `radius` of 0 and a random sign.
    fn double(&mut self, radius: u64) -> f64 {
        let exponent = 0x3ff - radius + self.next() % (2 * radius + 1);
        f64::from_bits(exponent << 52 | self.next() & ((1 << 52) - 1) | (self.next() & 1) << 63)
    }
}

/// The quotient in the mode from the exact remainder of the quotient to
/// nearest, for operands whose quotient and remainder are normal doubles.
fn reference<R: Rounding>(a: f64, b: f64) -> f64 {
    let q = a / b;
    let remainder = crate::fma::fma(-q, b, a);
    if remainder == 0.0 {
        return q;
    }
    // The exact quotient is q + remainder / b, so it is above q when the
    // remainder and b have the same sign.
    let above = (remainder > 0.0) == (b > 0.0);
    let tiny = f64::from_bits(0x0170_0000_0000_0000);
    round_sum::<R>(q, if above { tiny } else { -tiny })
}

fn quotients_are_the_reference<R: Rounding>(seed: u64) {
    let mut rng = Rng(seed);
    for _ in 0..400_000 {
        let (a, b) = (rng.double(300), rng.double(300));
        assert_eq!(
            round_div::<R>(a, b).to_bits(),
            reference::<R>(a, b).to_bits(),
            "{a:e} / {b:e}"
        );
    }
}

#[test]
fn quotients_upward_are_the_reference() {
    quotients_are_the_reference::<Upward>(1);
}

#[test]
fn quotients_downward_are_the_reference() {
    quotients_are_the_reference::<Downward>(2);
}

#[test]
fn quotients_toward_zero_are_the_reference() {
    quotients_are_the_reference::<TowardZero>(3);
}

#[test]
fn quotients_to_nearest_are_the_division() {
    let mut rng = Rng(4);
    for _ in 0..100_000 {
        let (a, b) = (rng.double(1000), rng.double(1000));
        assert_eq!(round_div::<Nearest>(a, b).to_bits(), (a / b).to_bits());
    }
}

/// Exact quotients, the one third, the overflow and the underflow, subnormal
/// operands and results, the zeros, infinities and NaNs.
#[test]
fn the_edges_are_the_hardwares() {
    let third = |bits: u64| f64::from_bits(bits);
    // 6 / 3 and 1 / 2: exact, the same in every mode.
    for (a, b, q) in [(6.0, 3.0, 2.0), (1.0, 2.0, 0.5), (-9.0, 3.0, -3.0)] {
        assert_eq!(round_div::<Upward>(a, b), q);
        assert_eq!(round_div::<Downward>(a, b), q);
        assert_eq!(round_div::<TowardZero>(a, b), q);
    }
    // 1 / 3 = 0.0101..., nearest 0x3fd5555555555555 (below the exact value).
    assert_eq!(
        round_div::<Downward>(1.0, 3.0).to_bits(),
        0x3fd5_5555_5555_5555
    );
    assert_eq!(round_div::<Upward>(1.0, 3.0), third(0x3fd5_5555_5555_5556));
    assert_eq!(
        round_div::<TowardZero>(1.0, 3.0).to_bits(),
        0x3fd5_5555_5555_5555
    );
    assert_eq!(
        round_div::<Downward>(-1.0, 3.0),
        third(0xbfd5_5555_5555_5556)
    );
    assert_eq!(
        round_div::<Upward>(-1.0, 3.0).to_bits(),
        0xbfd5_5555_5555_5555
    );
    // Overflow: toward the infinity of the sign, or the largest double.
    let (big, small) = (1e308, 1e-10);
    assert_eq!(round_div::<Upward>(big, small), f64::INFINITY);
    assert_eq!(round_div::<Downward>(big, small), f64::MAX);
    assert_eq!(round_div::<TowardZero>(-big, small), -f64::MAX);
    assert_eq!(round_div::<Downward>(-big, small), f64::NEG_INFINITY);
    // Underflow: the least subnormal away from zero, a zero otherwise.
    let least = f64::from_bits(1);
    assert_eq!(round_div::<Upward>(1e-300, 1e300), least);
    assert_eq!(round_div::<Downward>(1e-300, 1e300).to_bits(), 0);
    assert_eq!(round_div::<Downward>(-1e-300, 1e300), -least);
    assert_eq!(
        round_div::<TowardZero>(-1e-300, 1e300).to_bits(),
        (-0.0f64).to_bits()
    );
    // A subnormal operand and a subnormal exact quotient.
    assert_eq!(round_div::<Upward>(least, 2.0), least);
    assert_eq!(round_div::<Downward>(least, 2.0).to_bits(), 0);
    assert_eq!(round_div::<Upward>(least * 3.0, 1.0), least * 3.0);
    assert_eq!(round_div::<Downward>(least * 3.0, 2.0), least);
    assert_eq!(round_div::<Upward>(least * 3.0, 2.0), least * 2.0);
    // Zero, infinite and NaN operands give the division to nearest.
    for (a, b) in [
        (0.0, 3.0),
        (-0.0, 3.0),
        (3.0, 0.0),
        (3.0, -0.0),
        (f64::INFINITY, 2.0),
        (2.0, f64::INFINITY),
        (f64::INFINITY, f64::INFINITY),
        (f64::NAN, 1.0),
        (1.0, f64::NAN),
        (0.0, 0.0),
    ] {
        for q in [
            round_div::<Upward>(a, b),
            round_div::<Downward>(a, b),
            round_div::<TowardZero>(a, b),
        ] {
            assert_eq!(q.to_bits(), (a / b).to_bits(), "{a:e} / {b:e}");
        }
    }
}
