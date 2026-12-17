//! The operators of [`F`] are the shared helpers of `src/rounding.rs` (whose own tests and lemmas
//! cover every operand), including the operands the port's own arithmetic once did not: a product
//! below 2^-969, a fused multiply-add of such a product with an addend that does not align with it,
//! and a quotient or a dividend below 2^-969.

use super::*;
use crate::fma::fma;
use crate::rounding::{Downward, Nearest, TowardZero, Upward};

fn random_bits(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

/// A double of any sign with a biased exponent in `low..low + span`.
fn operand(state: &mut u64, low: u64, span: u64) -> f64 {
    f64::from_bits(
        (random_bits(state) & !(0x7ff << 52)) | ((low + random_bits(state) % span) << 52),
    )
}

fn operators_equal_the_helpers<R: Rounding>(a: f64, b: f64, c: f64) {
    assert_eq!(
        (f::<R>(a) + f::<R>(b)).v().to_bits(),
        round_sum::<R>(a, b).to_bits()
    );
    assert_eq!(
        (f::<R>(a) - b).v().to_bits(),
        round_sum::<R>(a, -b).to_bits()
    );
    assert_eq!(
        (a * f::<R>(b)).v().to_bits(),
        round_product::<R>(a, b).to_bits()
    );
    assert_eq!(
        (f::<R>(a) / f::<R>(b)).v().to_bits(),
        round_div::<R>(a, b).to_bits()
    );
    assert_eq!(
        fm(f::<R>(a), f::<R>(b), f::<R>(c)).v().to_bits(),
        round_fma::<R>(a, b, c).to_bits()
    );
    assert_eq!((-f::<R>(a)).v().to_bits(), (-a).to_bits());
}

/// Normal operands, tiny ones (products and quotients below 2^-969) and huge ones.
#[test]
fn operators_are_the_shared_helpers_for_every_range() {
    let mut state = 0x6f70_6572_0000_0001_u64;
    for (low, span) in [(0x3f0, 0x20), (0x1e8, 36), (0x7e0, 0x1f), (0x001, 0x7fe)] {
        for _ in 0..20_000 {
            let (a, b, c) = (
                operand(&mut state, low, span),
                operand(&mut state, low, span),
                operand(&mut state, 0x3e0, 0x40),
            );
            operators_equal_the_helpers::<Nearest>(a, b, c);
            operators_equal_the_helpers::<Upward>(a, b, c);
            operators_equal_the_helpers::<Downward>(a, b, c);
            operators_equal_the_helpers::<TowardZero>(a, b, c);
        }
    }
}

/// The cases the port's former arithmetic got wrong or declined: the product `2^-1000 * 2^-1000`
/// is a tiny positive number, so its sum with 1 is the double above 1 upward, and 1 otherwise
/// (the former fallback gave the round-to-nearest 1 in every mode); the quotient of a tiny
/// dividend rounds in the mode; a quotient that underflows to the least subnormal upward.
#[test]
fn tiny_operands_round_in_the_mode() {
    let tiny = f64::from_bits(0x0170_0000_0000_0000); // 2^-1000
    let one_up = 1.0 + f64::EPSILON;
    let one_down = 1.0 - f64::EPSILON / 2.0;
    assert_eq!(
        fm(f::<Upward>(tiny), f::<Upward>(tiny), f::<Upward>(1.0)).v(),
        one_up
    );
    assert_eq!(
        fm(f::<Downward>(tiny), f::<Downward>(tiny), f::<Downward>(1.0)).v(),
        1.0
    );
    assert_eq!(
        fm(
            f::<TowardZero>(tiny),
            f::<TowardZero>(tiny),
            f::<TowardZero>(1.0)
        )
        .v(),
        1.0
    );
    assert_eq!(
        fm(f::<Nearest>(tiny), f::<Nearest>(tiny), f::<Nearest>(1.0)).v(),
        fma(tiny, tiny, 1.0)
    );
    assert_eq!(
        fm(
            f::<Downward>(-tiny),
            f::<Downward>(tiny),
            f::<Downward>(1.0)
        )
        .v(),
        one_down
    );
    assert_eq!(
        fm(
            f::<TowardZero>(-tiny),
            f::<TowardZero>(tiny),
            f::<TowardZero>(1.0)
        )
        .v(),
        one_down
    );
    assert_eq!(
        fm(f::<Upward>(-tiny), f::<Upward>(tiny), f::<Upward>(1.0)).v(),
        1.0
    );
    // The least subnormal over 2: the quotient is half the least subnormal, rounded in the mode.
    let least = f64::from_bits(1);
    assert_eq!((f::<Upward>(least) / 2.0).v(), least);
    assert_eq!((f::<Downward>(least) / 2.0).v(), 0.0);
    assert_eq!((f::<TowardZero>(least) / 2.0).v(), 0.0);
    assert_eq!((f::<Downward>(-least) / 2.0).v(), -least);
    // 1 / 2^-1074 overflows: the mode decides between the infinity and the largest double.
    assert_eq!((f::<Upward>(1.0) / least).v(), f64::INFINITY);
    assert_eq!((f::<Downward>(1.0) / least).v(), f64::MAX);
    assert_eq!((f::<TowardZero>(1.0) / -least).v(), -f64::MAX);
    assert_eq!((f::<Downward>(1.0) / -least).v(), f64::NEG_INFINITY);
    // A zero divisor and zero over zero are the same in every mode.
    assert_eq!((f::<Downward>(1.0) / 0.0).v(), f64::INFINITY);
    assert!((f::<Upward>(0.0) / 0.0).v().is_nan());
}

/// The product of the two tiny numbers in each directed mode is the double below or above the
/// exact product: 2^-1000 times 1.5 times 2^-1000 is exactly 1.5 * 2^-2000, which underflows.
#[test]
fn a_product_that_underflows_is_the_least_subnormal_or_zero() {
    let a = f64::from_bits(0x0170_0000_0000_0000) * 1.5;
    let b = f64::from_bits(0x0170_0000_0000_0000);
    let least = f64::from_bits(1);
    assert_eq!((f::<Upward>(a) * b).v(), least);
    assert_eq!((f::<Downward>(a) * b).v(), 0.0);
    assert_eq!((f::<TowardZero>(a) * b).v(), 0.0);
    assert_eq!((f::<Downward>(-a) * b).v(), -least);
    assert_eq!((f::<Nearest>(a) * b).v(), 0.0);
}
