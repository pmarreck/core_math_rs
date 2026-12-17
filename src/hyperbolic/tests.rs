//! The shared rounding test against the C's own test, and the two-sum helpers
//! against their definitions.

use super::*;
use crate::rounding::{Downward, Nearest, TowardZero, Upward};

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

/// A double with a binary exponent from -`range` to `range`, either sign.
fn any_double(rng: &mut Rng, range: u64) -> f64 {
    let exponent = 0x3ff - range + rng.next() % (2 * range + 1);
    f64::from_bits(exponent << 52 | rng.next() & ((1 << 52) - 1) | (rng.next() & 1) << 63)
}

fn same(a: Option<f64>, b: Option<f64>) -> bool {
    a.map(f64::to_bits) == b.map(f64::to_bits)
}

/// `rounding_test` is the C's test, `c_test`, in every mode: the fast test
/// ahead of it only ever answers what `c_test` answers. The arguments are a
/// double-double `fh + fl` with a tail of a few units of its last place to
/// 2^-30 of it, and a bound `eps` of either sign from half the tail's unit to
/// 2^-50 of `fh`, so that the test passes and fails in about equal numbers.
fn assert_the_c_test<R: Rounding>(rng: &mut Rng) {
    let (mut passed, mut failed) = (0, 0);
    for _ in 0..400_000 {
        let fh = any_double(rng, 100);
        let scale = fh.abs() * f64::from_bits((0x3ff - 25 - rng.next() % 30) << 52);
        let fl = if rng.next() & 1 == 1 { scale } else { -scale }
            * f64::from_bits(0x3ff0_0000_0000_0000 | rng.next() & ((1 << 52) - 1));
        let eps = fh.abs()
            * f64::from_bits((0x3ff - 52 - rng.next() % 10) << 52)
            * if rng.next() & 1 == 1 { 1.0 } else { -1.0 };
        let (fast, c) = (rounding_test::<R>(fh, fl, eps), c_test::<R>(fh, fl, eps));
        assert!(
            same(fast, c),
            "{fh:e} {fl:e} {eps:e}: {fast:?} against {c:?}"
        );
        if c.is_some() {
            passed += 1
        } else {
            failed += 1
        }
    }
    assert!(
        passed > 1000 && failed > 1000,
        "the inputs must pass and fail the test: {passed} {failed}"
    );
}

#[test]
fn the_rounding_test_is_the_c_test_upward() {
    assert_the_c_test::<Upward>(&mut Rng(1));
}

#[test]
fn the_rounding_test_is_the_c_test_downward() {
    assert_the_c_test::<Downward>(&mut Rng(2));
}

#[test]
fn the_rounding_test_is_the_c_test_toward_zero() {
    assert_the_c_test::<TowardZero>(&mut Rng(3));
}

/// To nearest it is the plain test, not `c_test` (which rounds in the mode,
/// and to nearest that is the same two sums).
#[test]
fn the_rounding_test_is_the_plain_test_to_nearest() {
    let mut rng = Rng(4);
    for _ in 0..200_000 {
        let fh = any_double(&mut rng, 100);
        let fl = fh
            * f64::from_bits((0x3ff - 30) << 52)
            * f64::from_bits(rng.next() & ((1 << 52) - 1) | 0x3ff0_0000_0000_0000);
        let eps = fh.abs() * f64::from_bits((0x3ff - 52 - rng.next() % 10) << 52);
        assert!(same(
            rounding_test::<Nearest>(fh, fl, eps),
            c_test::<Nearest>(fh, fl, eps)
        ));
    }
}
