//! `tanh_with` in the four modes against references that do not share its
//! code: the four results of one argument (tanh(x) is never a double for a
//! nonzero x, so the upward and downward results are adjacent doubles and the
//! others one of them), the odd symmetry that swaps the directed modes, the
//! closed forms of the tiny and the saturated ranges, the quotient helper
//! against integer division, the NaN rule and the flags.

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

/// The least argument whose tanh is within 2^-54 of 1 (0x1.30fc1931f09cap+4):
/// it rounds to 1 to nearest.
const SATURATION: u64 = 0x4033_0fc1_931f_09ca;
/// The last tiny argument: 0x1.d12ed0af1a27fp-27 (the C's `aix <= 0x3e4d12ed0af1a27f`).
const LAST_TINY: u64 = 0x3e4d_12ed_0af1_a27f;

/// An argument with a binary exponent from -30 to 10, either sign.
fn any_argument(rng: &mut Rng) -> f64 {
    let exponent = 0x3ff - 30 + rng.next() % 41;
    let bits = exponent << 52 | rng.next() & ((1 << 52) - 1) | (rng.next() & 1) << 63;
    f64::from_bits(bits)
}

/// An argument from 0.25 to 19.06, where every branch of the fast path and
/// the accurate paths are: the exponents -2 to 4, up to the saturation.
fn working_argument(rng: &mut Rng) -> f64 {
    let exponent = 0x3ff - 2 + rng.next() % 7;
    let bits = exponent << 52 | rng.next() & ((1 << 52) - 1);
    let x = f64::from_bits(bits.min(SATURATION - 1));
    if rng.next() & 1 == 1 { -x } else { x }
}

/// The four results of `x`.
fn four(x: f64) -> [f64; 4] {
    [
        tanh_with::<Nearest>(x),
        tanh_with::<Upward>(x),
        tanh_with::<Downward>(x),
        tanh_with::<TowardZero>(x),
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

/// tanh(x) is never a double for a nonzero `x`, so the upward result is the
/// double after the downward one, toward zero is downward for a positive
/// result and upward for a negative one, nearest is one of the two, and the
/// result is smaller than 1 in magnitude (and than `x`) in every mode.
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
    for r in [near, up, down, zero] {
        assert!(
            r.abs() <= 1.0 && r.abs() <= x.abs(),
            "|tanh({x:e})| = {r:e}"
        );
    }
}

#[test]
fn the_four_modes_bracket_tanh_over_all_binades() {
    let mut rng = Rng(1);
    for _ in 0..400_000 {
        assert_bracket(any_argument(&mut rng));
    }
}

#[test]
fn the_four_modes_bracket_tanh_where_the_paths_are() {
    let mut rng = Rng(2);
    for _ in 0..600_000 {
        assert_bracket(working_argument(&mut rng));
    }
}

/// tanh is odd, so negating the argument negates the result and swaps the
/// upward and downward modes.
#[test]
fn tanh_is_odd_and_swaps_the_directed_modes() {
    let mut rng = Rng(3);
    for _ in 0..300_000 {
        let x = if rng.next() & 1 == 1 {
            working_argument(&mut rng)
        } else {
            any_argument(&mut rng)
        };
        assert_eq!(
            tanh_with::<Nearest>(-x).to_bits(),
            (-tanh_with::<Nearest>(x)).to_bits()
        );
        assert_eq!(
            tanh_with::<Upward>(-x).to_bits(),
            (-tanh_with::<Downward>(x)).to_bits()
        );
        assert_eq!(
            tanh_with::<Downward>(-x).to_bits(),
            (-tanh_with::<Upward>(x)).to_bits()
        );
        assert_eq!(
            tanh_with::<TowardZero>(-x).to_bits(),
            (-tanh_with::<TowardZero>(x)).to_bits()
        );
    }
}

/// For 0 < |x| <= 0x1.d12ed0af1a27fp-27, tanh(x) = x - x^3/3 + ... is below
/// `x` in magnitude by less than half the gap before `x` (down to a subnormal
/// x, where it is less than the least subnormal and still not zero): the modes
/// that round toward zero give the double before `x` (toward zero), and the
/// others give `x`; for a zero it is the zero itself. Written down
/// independently of `round_fma`.
#[test]
fn the_tiny_range_is_x_or_the_double_toward_zero() {
    let mut rng = Rng(4);
    for _ in 0..300_000 {
        let exponent = rng.next() % (0x3e5 + 1);
        let bits = exponent << 52 | rng.next() & ((1 << 52) - 1) | (rng.next() & 1) << 63;
        let x = f64::from_bits(bits);
        if x.abs().to_bits() > LAST_TINY || x == 0.0 {
            continue;
        }
        let before = f64::from_bits(x.to_bits() - 1);
        let [near, up, down, zero] = four(x);
        assert_eq!(near.to_bits(), x.to_bits());
        assert_eq!(zero.to_bits(), before.to_bits(), "{x:e}");
        let (toward, away) = if x > 0.0 { (down, up) } else { (up, down) };
        assert_eq!(
            (toward.to_bits(), away.to_bits()),
            (before.to_bits(), x.to_bits()),
            "{x:e}"
        );
    }
    for x in [0.0, -0.0] {
        assert_eq!(four(x).map(f64::to_bits), [x.to_bits(); 4]);
    }
}

/// From the saturation on, 1 - tanh(x) is below 2^-54, less than half the gap
/// below 1 and above 0: the exact result is just below 1 in magnitude, so
/// nearest and the mode toward +-1 give +-1 and the modes toward zero give the
/// double before it.
#[test]
fn the_saturated_range_is_one_or_the_double_below_it() {
    let mut rng = Rng(5);
    let below_one = f64::from_bits(1.0f64.to_bits() - 1);
    for i in 0..200_000 {
        let bits = if i < 50 {
            SATURATION + i
        } else {
            SATURATION + rng.next() % (0x7fef_ffff_ffff_ffff - SATURATION)
        };
        let x = f64::from_bits(bits);
        assert_eq!(four(x), [1.0, 1.0, below_one, below_one], "{x:e}");
        assert_eq!(four(-x), [-1.0, -below_one, -1.0, -below_one], "{:e}", -x);
    }
    for x in [f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(four(x).map(f64::to_bits), [1.0f64.copysign(x).to_bits(); 4]);
    }
}

/// `round_quotient::<R>(1, b)` against the quotient of integers: with the
/// mantissa m of b (2^52 <= m < 2^53), 1/b = 2^52 / m * 2^-e is 2^105 / m
/// units of 2^-53 (for b in [1, 2)), whose floor and ceiling in integers are
/// the downward and upward results.
#[test]
fn the_quotient_helper_rounds_as_integer_division_does() {
    let mut rng = Rng(6);
    for i in 0..400_000u64 {
        let m = if i == 0 {
            1 << 52
        } else {
            (1u64 << 52) | rng.next() & ((1 << 52) - 1)
        };
        let b = f64::from_bits((0x3ffu64 << 52) | (m & ((1 << 52) - 1)));
        let n = (1u128 << 105) / u128::from(m);
        let remainder = (1u128 << 105) % u128::from(m);
        // n is in (2^52, 2^53]: the quotient in units of 2^-53.
        let down = n as f64 * f64::from_bits(0x3ca0_0000_0000_0000);
        let up = (n + u128::from(remainder != 0)) as f64 * f64::from_bits(0x3ca0_0000_0000_0000);
        assert_eq!(
            accurate_quotient::<Downward>(b).to_bits(),
            down.to_bits(),
            "downward 1/{b:e}"
        );
        assert_eq!(
            accurate_quotient::<TowardZero>(b).to_bits(),
            down.to_bits(),
            "toward zero 1/{b:e}"
        );
        assert_eq!(
            accurate_quotient::<Upward>(b).to_bits(),
            up.to_bits(),
            "upward 1/{b:e}"
        );
        let nearest = accurate_quotient::<Nearest>(b);
        assert!(nearest.to_bits() == up.to_bits() || nearest.to_bits() == down.to_bits());
    }
}

fn accurate_quotient<R: Rounding>(b: f64) -> f64 {
    round_quotient::<R>(1.0, b)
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
}

#[test]
fn the_flags_are_those_of_the_results() {
    let mut rng = Rng(7);
    for _ in 0..100_000 {
        let x = any_argument(&mut rng);
        let (r, s) = tanh_status::<Downward>(x);
        assert_eq!(r.to_bits(), tanh_with::<Downward>(x).to_bits());
        let mut expected = if x == 0.0 {
            Status::NONE
        } else {
            Status::INEXACT
        };
        if x != 0.0 && x.abs() < f64::MIN_POSITIVE {
            expected |= Status::UNDERFLOW;
        }
        assert_eq!(s, expected, "flags of {x:e}");
    }
    let least_normal = f64::MIN_POSITIVE;
    assert_eq!(tanh_status::<Nearest>(least_normal).1, Status::INEXACT);
    assert_eq!(tanh_status::<Upward>(least_normal).1, Status::INEXACT);
    assert_eq!(
        tanh_status::<Downward>(least_normal).1,
        Status::INEXACT | Status::UNDERFLOW
    );
    assert_eq!(
        tanh_status::<TowardZero>(least_normal).1,
        Status::INEXACT | Status::UNDERFLOW
    );
    assert_eq!(
        tanh_status::<Upward>(-least_normal).1,
        Status::INEXACT | Status::UNDERFLOW
    );
    assert_eq!(
        tanh_status::<Nearest>(f64::from_bits(0x7ff4_0000_0000_0000)).1,
        Status::INVALID
    );
    assert_eq!(
        tanh_status::<Nearest>(f64::from_bits(0x7ff8_0000_0000_0000)).1,
        Status::NONE
    );
}
