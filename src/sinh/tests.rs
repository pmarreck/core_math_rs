//! `sinh_with` in the four modes against references that do not share its
//! code: the four results of one argument (sinh(x) is never a double for a
//! nonzero x, so the upward and downward results are adjacent doubles and the
//! others one of them), the odd symmetry that swaps the directed modes, the
//! closed form of the tiny range, the overflow threshold, the NaN rule and
//! the flags.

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

/// The last argument whose sinh is below 2^1024 in magnitude (0x1.633ce8fb9f87dp+9).
const LAST_FINITE: u64 = 0x4086_33ce_8fb9_f87d;

/// An argument with a binary exponent from -30 to 10, either sign.
fn any_argument(rng: &mut Rng) -> f64 {
    let exponent = 0x3ff - 30 + rng.next() % 41;
    let bits = exponent << 52 | rng.next() & ((1 << 52) - 1) | (rng.next() & 1) << 63;
    f64::from_bits(bits)
}

/// An argument from 0.25 to 710.47, where every branch of the fast path and
/// the accurate paths are: the exponents -2 to 9, up to the last finite one.
fn working_argument(rng: &mut Rng) -> f64 {
    let exponent = 0x3ff - 2 + rng.next() % 12;
    let bits = exponent << 52 | rng.next() & ((1 << 52) - 1);
    let x = f64::from_bits(bits.min(LAST_FINITE));
    if rng.next() & 1 == 1 { -x } else { x }
}

/// The four results of `x`.
fn four(x: f64) -> [f64; 4] {
    [
        sinh_with::<Nearest>(x),
        sinh_with::<Upward>(x),
        sinh_with::<Downward>(x),
        sinh_with::<TowardZero>(x),
    ]
}

/// The double after `v` toward positive infinity, for a finite nonzero `v`.
fn next_up(v: f64) -> f64 {
    if v > 0.0 {
        f64::from_bits(v.to_bits() + 1)
    } else {
        f64::from_bits(v.to_bits() - 1)
    }
}

/// sinh(x) is never a double for a nonzero `x`, so the upward result is the
/// double after the downward one, toward zero is downward for a positive
/// result and upward for a negative one, and nearest is one of the two.
fn assert_bracket(x: f64) {
    let [near, up, down, zero] = four(x);
    assert_eq!(
        up.to_bits(),
        next_up(down).to_bits(),
        "adjacent results of {x:e}: {down:e} {up:e}"
    );
    let toward_zero = if x > 0.0 { down } else { up };
    assert_eq!(
        zero.to_bits(),
        toward_zero.to_bits(),
        "toward zero of {x:e}"
    );
    assert!(
        near.to_bits() == up.to_bits() || near.to_bits() == down.to_bits(),
        "nearest of {x:e}"
    );
    assert_eq!(
        x > 0.0,
        down > 0.0 || up > 0.0,
        "sign of the result of {x:e}"
    );
}

#[test]
fn the_four_modes_bracket_sinh_over_all_binades() {
    let mut rng = Rng(1);
    for _ in 0..400_000 {
        assert_bracket(any_argument(&mut rng));
    }
}

#[test]
fn the_four_modes_bracket_sinh_where_the_paths_are() {
    let mut rng = Rng(2);
    for _ in 0..600_000 {
        assert_bracket(working_argument(&mut rng));
    }
}

/// sinh is odd, so negating the argument negates the result and swaps the
/// upward and downward modes.
#[test]
fn sinh_is_odd_and_swaps_the_directed_modes() {
    let mut rng = Rng(3);
    for _ in 0..300_000 {
        let x = if rng.next() & 1 == 1 {
            working_argument(&mut rng)
        } else {
            any_argument(&mut rng)
        };
        assert_eq!(
            sinh_with::<Nearest>(-x).to_bits(),
            (-sinh_with::<Nearest>(x)).to_bits()
        );
        assert_eq!(
            sinh_with::<Upward>(-x).to_bits(),
            (-sinh_with::<Downward>(x)).to_bits()
        );
        assert_eq!(
            sinh_with::<Downward>(-x).to_bits(),
            (-sinh_with::<Upward>(x)).to_bits()
        );
        assert_eq!(
            sinh_with::<TowardZero>(-x).to_bits(),
            (-sinh_with::<TowardZero>(x)).to_bits()
        );
    }
}

/// For |x| < 0x1.7137449123ef7p-26, sinh(x) = x + x^3/6 + ... is beyond x in
/// magnitude by less than half the gap after x (down to a subnormal x, where
/// it is less than the least subnormal and still not zero): the mode that
/// rounds away from zero for the sign of x (upward for x > 0, downward for
/// x < 0) gives the double beyond x, and the others give x. For a zero it is
/// the zero itself. Written down independently of `round_fma`.
#[test]
fn the_tiny_range_is_x_or_the_double_beyond_it() {
    let mut rng = Rng(4);
    for _ in 0..300_000 {
        let exponent = rng.next() % (0x3e5 + 1);
        let bits = exponent << 52 | rng.next() & ((1 << 52) - 1) | (rng.next() & 1) << 63;
        let x = f64::from_bits(bits);
        if x.abs() >= f64::from_bits(0x3e57_1374_4912_3ef7) || x == 0.0 {
            continue;
        }
        let beyond = f64::from_bits(x.to_bits() + 1);
        assert_eq!(sinh_with::<Nearest>(x).to_bits(), x.to_bits());
        assert_eq!(sinh_with::<TowardZero>(x).to_bits(), x.to_bits());
        let up = sinh_with::<Upward>(x);
        let down = sinh_with::<Downward>(x);
        if x > 0.0 {
            assert_eq!(
                (up.to_bits(), down.to_bits()),
                (beyond.to_bits(), x.to_bits()),
                "{x:e}"
            );
        } else {
            assert_eq!(
                (up.to_bits(), down.to_bits()),
                (x.to_bits(), beyond.to_bits()),
                "{x:e}"
            );
        }
    }
    for x in [0.0, -0.0] {
        assert_eq!(four(x).map(f64::to_bits), [x.to_bits(); 4]);
    }
}

/// The last argument with a finite result and the first without one (MPFR:
/// sinh of the first is below 2^1024 by a relative 7.9e-14, of the second
/// above it by 3.5e-14).
#[test]
fn overflow_is_an_infinity_or_the_largest_double_by_the_mode() {
    let last = f64::from_bits(LAST_FINITE);
    for x in [last, -last] {
        assert!(four(x).iter().all(|r| r.is_finite()));
    }
    let first = f64::from_bits(LAST_FINITE + 1);
    for x in [first, 1000.0, f64::MAX] {
        assert_eq!(four(x), [f64::INFINITY, f64::INFINITY, f64::MAX, f64::MAX]);
        assert_eq!(
            four(-x),
            [f64::NEG_INFINITY, f64::MIN, f64::NEG_INFINITY, f64::MIN]
        );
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
        assert_eq!(four(x).map(f64::to_bits), [x.to_bits(); 4]);
    }
}

#[test]
fn the_flags_are_those_of_the_results() {
    let mut rng = Rng(5);
    for _ in 0..100_000 {
        let x = any_argument(&mut rng);
        let (r, s) = sinh_status::<Upward>(x);
        assert_eq!(r.to_bits(), sinh_with::<Upward>(x).to_bits());
        let mut expected = if x == 0.0 {
            Status::NONE
        } else {
            Status::INEXACT
        };
        if x.abs() > f64::from_bits(LAST_FINITE) {
            expected |= Status::OVERFLOW;
        }
        if x != 0.0 && x.abs() < f64::MIN_POSITIVE {
            expected |= Status::UNDERFLOW;
        }
        assert_eq!(s, expected, "flags of {x:e}");
    }
    assert_eq!(
        sinh_status::<Nearest>(f64::from_bits(0x0010_0000_0000_0000)).1,
        Status::INEXACT
    );
    assert_eq!(
        sinh_status::<Upward>(f64::from_bits(0x000f_ffff_ffff_ffff)).1,
        Status::INEXACT | Status::UNDERFLOW
    );
    assert_eq!(
        sinh_status::<Nearest>(f64::from_bits(0x7ff4_0000_0000_0000)).1,
        Status::INVALID
    );
    assert_eq!(
        sinh_status::<Nearest>(f64::from_bits(0x7ff8_0000_0000_0000)).1,
        Status::NONE
    );
}
