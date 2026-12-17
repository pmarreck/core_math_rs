//! `cosh_with` in the four modes against references that do not share its
//! code: the four results of one argument (cosh(x) is never a double, so the
//! upward and downward results are adjacent doubles and the others one of
//! them), the closed form of the tiny range, the overflow threshold, the NaN
//! rule and the flags.

use super::*;
use crate::status::Status;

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
}

/// The last argument whose cosh is below 2^1024 (0x1.633ce8fb9f87dp+9).
const LAST_FINITE: u64 = 0x4086_33ce_8fb9_f87d;

/// An argument with a binary exponent from -30 to 10 (so below 2^11), either sign.
fn any_argument(rng: &mut Rng) -> f64 {
    let exponent = 0x3ff - 30 + rng.next() % 41;
    let bits = exponent << 52 | rng.next() & ((1 << 52) - 1) | (rng.next() & 1) << 63;
    f64::from_bits(bits)
}

/// An argument from 0.125 to 710.47, where every branch of the fast path and
/// the accurate paths are: the exponents -3 to 9 and the arguments up to the
/// last finite one.
fn working_argument(rng: &mut Rng) -> f64 {
    let exponent = 0x3ff - 3 + rng.next() % 13;
    let bits = exponent << 52 | rng.next() & ((1 << 52) - 1);
    let x = f64::from_bits(bits.min(LAST_FINITE));
    if rng.next() & 1 == 1 { -x } else { x }
}

/// The four results of `x`.
fn four(x: f64) -> [f64; 4] {
    [
        cosh_with::<Nearest>(x),
        cosh_with::<Upward>(x),
        cosh_with::<Downward>(x),
        cosh_with::<TowardZero>(x),
    ]
}

/// cosh(x) is above 1 for every x but zero and is never a double, so the
/// upward result is the double after the downward one, toward zero is
/// downward (the result is positive) and nearest is one of the two. Where the
/// downward result is the largest double, the upward one is infinity.
fn assert_bracket(x: f64) {
    let [near, up, down, zero] = four(x);
    assert_eq!(zero.to_bits(), down.to_bits(), "toward zero of {x:e}");
    assert_eq!(
        up.to_bits(),
        down.to_bits() + 1,
        "adjacent results of {x:e}: {down:e} {up:e}"
    );
    assert!(
        near.to_bits() == up.to_bits() || near.to_bits() == down.to_bits(),
        "nearest of {x:e}"
    );
    assert!(down >= 1.0, "cosh({x:e}) is at least 1");
}

#[test]
fn the_four_modes_bracket_cosh_over_all_binades() {
    let mut rng = Rng(1);
    for _ in 0..400_000 {
        assert_bracket(any_argument(&mut rng));
    }
}

#[test]
fn the_four_modes_bracket_cosh_where_the_paths_are() {
    let mut rng = Rng(2);
    for _ in 0..600_000 {
        assert_bracket(working_argument(&mut rng));
    }
}

/// The results do not depend on the sign of the argument (cosh is even).
#[test]
fn cosh_is_even_in_every_mode() {
    let mut rng = Rng(3);
    for _ in 0..200_000 {
        let x = working_argument(&mut rng);
        let [a, b, c, d] = four(x);
        let [e, f, g, h] = four(-x);
        assert_eq!(
            [a.to_bits(), b.to_bits(), c.to_bits(), d.to_bits()],
            [e.to_bits(), f.to_bits(), g.to_bits(), h.to_bits()]
        );
    }
}

/// For |x| < 2^-26, cosh(x) = 1 + x^2/2 + ... is above 1 by less than half
/// the gap after 1 (x^2/2 < 2^-53): upward gives the double after 1, every
/// other mode gives 1. For a zero it is 1 in every mode.
#[test]
fn the_tiny_range_is_one_or_the_double_after_it() {
    let mut rng = Rng(4);
    for _ in 0..200_000 {
        let exponent = rng.next() % (0x3e5 + 1);
        let bits = exponent << 52 | rng.next() & ((1 << 52) - 1);
        let x = f64::from_bits(bits.min(0x3e4f_ffff_ffff_ffff));
        let after = f64::from_bits(1.0f64.to_bits() + 1);
        let expected = |upward: bool| if upward && x != 0.0 { after } else { 1.0 };
        assert_eq!(cosh_with::<Nearest>(x), 1.0);
        assert_eq!(cosh_with::<Upward>(x), expected(true));
        assert_eq!(cosh_with::<Downward>(x), 1.0);
        assert_eq!(cosh_with::<TowardZero>(x), 1.0);
        assert_eq!(cosh_with::<Upward>(-x), expected(true));
    }
    for x in [0.0, -0.0] {
        assert_eq!(four(x).map(f64::to_bits), [1.0f64.to_bits(); 4]);
    }
}

/// The last argument with a finite result and the first without one (MPFR:
/// cosh of the first is below 2^1024 by a relative 7.9e-14, of the second
/// above it by 3.5e-14).
#[test]
fn overflow_is_an_infinity_or_the_largest_double_by_the_mode() {
    let last = f64::from_bits(LAST_FINITE);
    let [n, u, d, z] = four(last);
    assert!(n.is_finite() && u.is_finite() && d.is_finite() && z.is_finite());
    assert_eq!(u.to_bits(), d.to_bits() + 1);
    for sign in [1.0, -1.0] {
        let first = sign * f64::from_bits(LAST_FINITE + 1);
        for x in [first, sign * 1000.0, sign * f64::MAX] {
            assert_eq!(cosh_with::<Nearest>(x), f64::INFINITY);
            assert_eq!(cosh_with::<Upward>(x), f64::INFINITY);
            assert_eq!(cosh_with::<Downward>(x), f64::MAX);
            assert_eq!(cosh_with::<TowardZero>(x), f64::MAX);
        }
    }
}

#[test]
fn the_nan_rule_and_infinities() {
    for bits in [
        0x7ff8_0000_0000_0000u64,
        0xfff8_0000_0000_0001,
        0x7ff0_0000_0000_0001,
        0xfff4_0000_0000_0000,
    ] {
        let x = f64::from_bits(bits);
        for r in four(x) {
            assert_eq!(r.to_bits(), x.to_bits() | 1 << 51, "NaN argument {bits:#x}");
        }
    }
    for x in [f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(four(x).map(f64::to_bits), [f64::INFINITY.to_bits(); 4]);
    }
}

#[test]
fn the_flags_are_those_of_the_results() {
    let mut rng = Rng(5);
    for _ in 0..100_000 {
        let x = any_argument(&mut rng);
        let (r, s) = cosh_status::<Upward>(x);
        assert_eq!(r.to_bits(), cosh_with::<Upward>(x).to_bits());
        let overflow = x.abs() > f64::from_bits(LAST_FINITE);
        let expected = if x == 0.0 {
            Status::NONE
        } else if overflow {
            Status::OVERFLOW | Status::INEXACT
        } else {
            Status::INEXACT
        };
        assert_eq!(s, expected, "flags of {x:e}");
    }
    assert_eq!(
        cosh_status::<Nearest>(f64::from_bits(0x7ff4_0000_0000_0000)).1,
        Status::INVALID
    );
    assert_eq!(
        cosh_status::<Nearest>(f64::from_bits(0x7ff8_0000_0000_0000)).1,
        Status::NONE
    );
}
