//! `cos_with` in the directed modes against references that do not share its
//! code: the closed form of the tiny range, the other modes of the same
//! argument (the four results of one argument are the doubles around cos(x)),
//! and the integer accurate path against the floating-point fast path.

use super::*;
use crate::rounding::Nearest;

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

/// An argument of the fast path for 2^-27 <= |x| < 2^31 (`sign` at random).
fn moderate_argument(rng: &mut Rng) -> f64 {
    let exponent = 0x3ff - 27 + rng.next() % 58;
    let bits = exponent << 52 | rng.next() & ((1 << 52) - 1) | (rng.next() & 1) << 63;
    f64::from_bits(bits)
}

/// An argument of the large fast path: 2^31 <= |x| < 2^1024.
fn large_argument(rng: &mut Rng) -> f64 {
    let exponent = 0x3ff + 31 + rng.next() % (0x7fe - 0x3ff - 31 + 1);
    let bits = exponent << 52 | rng.next() & ((1 << 52) - 1) | (rng.next() & 1) << 63;
    f64::from_bits(bits)
}

/// The double just below 1.
const BELOW_ONE: f64 = f64::from_bits(0x3fef_ffff_ffff_ffff);

/// For 0 < |x| < 2^-27, cos(x) = 1 - x^2/2 + x^4/24 - ... is in (1 - 2^-55, 1):
/// below 1, and above the double below 1 (1 - 2^-53) by more than 2^-54, so
/// nearest and upward give 1, and downward and toward zero give 1 - 2^-53. For
/// zero cos is 1 exactly. This is the closed form the C's `fma(x, -x, 1.0)`
/// rounds to, written down independently of `round_fma`.
fn tiny_cosine<R: Rounding>(x: f64) -> f64 {
    if x == 0.0 {
        return 1.0;
    }
    match R::MODE {
        RoundingMode::Nearest | RoundingMode::Upward => 1.0,
        RoundingMode::Downward | RoundingMode::TowardZero => BELOW_ONE,
    }
}

fn tiny_range_is_the_closed_form<R: Rounding>() {
    let mut rng = Rng(7);
    let mut arguments = vec![
        0.0,
        -0.0,
        f64::from_bits(1),
        -f64::from_bits(1),
        f64::from_bits(0x000f_ffff_ffff_ffff),
        f64::from_bits(0x0010_0000_0000_0000),
        // 2^-27 - ulp, the last tiny argument, and 2^-28.
        f64::from_bits(0x3e3f_ffff_ffff_ffff),
        -f64::from_bits(0x3e3f_ffff_ffff_ffff),
        f64::from_bits(0x3e30_0000_0000_0000),
    ];
    for _ in 0..20_000 {
        // Any exponent below 2^-27, subnormals included.
        let bits = (rng.next() % (0x3e40 << 48)) | (rng.next() & 1) << 63;
        arguments.push(f64::from_bits(bits));
    }
    for x in arguments {
        assert!(x.abs() < f64::from_bits(0x3e40_0000_0000_0000));
        assert_eq!(
            cos_with::<R>(x).to_bits(),
            tiny_cosine::<R>(x).to_bits(),
            "cos({x:e})"
        );
    }
}

#[test]
fn the_tiny_range_upward_is_the_closed_form() {
    tiny_range_is_the_closed_form::<Upward>();
}

#[test]
fn the_tiny_range_downward_is_the_closed_form() {
    tiny_range_is_the_closed_form::<Downward>();
}

#[test]
fn the_tiny_range_toward_zero_is_the_closed_form() {
    tiny_range_is_the_closed_form::<TowardZero>();
}

#[test]
fn the_tiny_range_nearest_is_the_closed_form() {
    tiny_range_is_the_closed_form::<Nearest>();
}

/// The bits of the double above `v`, for a finite `v` that is not -0.
fn up(v: f64) -> f64 {
    if v >= 0.0 {
        f64::from_bits(v.to_bits() + 1)
    } else {
        f64::from_bits(v.to_bits() - 1)
    }
}

/// The four modes of one argument are consistent: downward and upward are
/// neighboring doubles (cos(x) is never a double for a nonzero x, so they
/// differ), toward zero is the one of them nearer zero, and the nearest is one
/// of them.
fn check_the_four_modes(x: f64) {
    let (down, upward) = (cos_with::<Downward>(x), cos_with::<Upward>(x));
    let (zero, nearest) = (cos_with::<TowardZero>(x), cos_with::<Nearest>(x));
    assert_eq!(
        up(down).to_bits(),
        upward.to_bits(),
        "cos({x:e}): downward {down:e}, upward {upward:e}"
    );
    let nearer_zero = if down.abs() < upward.abs() {
        down
    } else {
        upward
    };
    assert_eq!(
        zero.to_bits(),
        nearer_zero.to_bits(),
        "cos({x:e}): toward zero"
    );
    assert!(
        nearest.to_bits() == down.to_bits() || nearest.to_bits() == upward.to_bits(),
        "cos({x:e}): nearest {nearest:e} between {down:e} and {upward:e}"
    );
}

#[test]
fn the_four_modes_bracket_the_cosine_for_moderate_arguments() {
    let mut rng = Rng(11);
    for _ in 0..300_000 {
        check_the_four_modes(moderate_argument(&mut rng));
    }
}

#[test]
fn the_four_modes_bracket_the_cosine_for_large_arguments() {
    let mut rng = Rng(13);
    for _ in 0..300_000 {
        check_the_four_modes(large_argument(&mut rng));
    }
}

/// Where the fast path decides, the integer accurate path, which does not
/// share its arithmetic, gives the same result, in every directed mode; and
/// both paths are met (the fast one answers most arguments, the accurate path
/// is asked about the rest).
fn the_fast_path_agrees_with_the_accurate_path<R: Rounding>(seed: u64, large: bool) {
    let mut rng = Rng(seed);
    let (mut decided, mut asked) = (0, 0);
    for _ in 0..300_000 {
        let (z, (fh, fl), eps) = if large {
            let z = large_argument(&mut rng).abs();
            (z, approx::large(z), EPS_LARGE)
        } else {
            let z = moderate_argument(&mut rng).abs();
            (z, approx::moderate(z), EPS_MODERATE)
        };
        match decide::<R>(fh, fl, eps) {
            Some(r) => {
                decided += 1;
                assert_eq!(
                    r.to_bits(),
                    cos_large_accurate_with::<R>(z).to_bits(),
                    "cos({z:e}): the fast path and the accurate path differ"
                );
            }
            None => asked += 1,
        }
    }
    assert!(decided > 250_000 && asked > 0, "{decided} {asked}");
}

#[test]
fn the_fast_path_agrees_with_the_accurate_path_upward() {
    the_fast_path_agrees_with_the_accurate_path::<Upward>(21, false);
    the_fast_path_agrees_with_the_accurate_path::<Upward>(22, true);
}

#[test]
fn the_fast_path_agrees_with_the_accurate_path_downward() {
    the_fast_path_agrees_with_the_accurate_path::<Downward>(23, false);
    the_fast_path_agrees_with_the_accurate_path::<Downward>(24, true);
}

#[test]
fn the_fast_path_agrees_with_the_accurate_path_toward_zero() {
    the_fast_path_agrees_with_the_accurate_path::<TowardZero>(25, false);
    the_fast_path_agrees_with_the_accurate_path::<TowardZero>(26, true);
}

/// The four arguments of the table of exceptions: the fast path of a directed
/// mode gives up on them (cos(x) is a double plus 2^-143 or less, within
/// `eps`), the accurate path's table decides, and each directed result is the
/// one the value just above the double requires.
#[test]
fn the_exceptions_reach_the_accurate_path_in_the_directed_modes() {
    for (bits, hi) in [
        (0x3e88_0000_0000_0009u64, 0x3fef_ffff_ffff_ff70u64),
        (0x3e98_0000_0000_0024, 0x3fef_ffff_ffff_fdc0),
        (0x3ea8_0000_0000_0090, 0x3fef_ffff_ffff_f700),
        (0x3eb2_0000_0000_00f3, 0x3fef_ffff_ffff_ebc0),
    ] {
        let x = f64::from_bits(bits);
        let (fh, fl) = approx::moderate(x);
        assert_eq!(decide::<Upward>(fh, fl, EPS_MODERATE), None, "{x:e}");
        assert_eq!(decide::<Downward>(fh, fl, EPS_MODERATE), None, "{x:e}");
        assert_eq!(decide::<TowardZero>(fh, fl, EPS_MODERATE), None, "{x:e}");
        let hi = f64::from_bits(hi);
        // To nearest the same fast path decides them: both ends of its interval round to `hi`.
        assert_eq!(
            decide::<Nearest>(fh, fl, EPS_MODERATE).map(f64::to_bits),
            Some(hi.to_bits()),
            "{x:e}"
        );
        assert_eq!(cos_with::<Upward>(x).to_bits(), up(hi).to_bits(), "{x:e}");
        assert_eq!(cos_with::<Downward>(x).to_bits(), hi.to_bits(), "{x:e}");
        assert_eq!(cos_with::<TowardZero>(x).to_bits(), hi.to_bits(), "{x:e}");
        assert_eq!(cos_with::<Nearest>(x).to_bits(), hi.to_bits(), "{x:e}");
    }
}
