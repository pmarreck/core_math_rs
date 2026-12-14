//! `tan_with` in the directed modes against references that do not share its
//! code: the closed form of the tiny range, the other modes of the same
//! argument (the four results of one argument are the doubles around tan(x)),
//! the integer accurate path against the floating-point fast path, and the
//! two arguments of the table of exceptions.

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

/// The last tiny argument: 0x1.d12ed0af1a27ep-27 (the C's `ux <= 0x3e4d12ed0af1a27e`).
const LAST_TINY: u64 = 0x3e4d_12ed_0af1_a27e;

/// An argument of the fast path: 2^-27 <= |x| < 2^1024, any exponent (`sign`
/// at random).
fn any_argument(rng: &mut Rng) -> f64 {
    let exponent = 0x3ff - 27 + rng.next() % (0x7fe - 0x3ff + 27 + 1);
    let bits = exponent << 52 | rng.next() & ((1 << 52) - 1) | (rng.next() & 1) << 63;
    f64::from_bits(bits)
}

/// An argument with the exponent of a moderate size, 2^-5 <= |x| < 2^10, where
/// the reduction is the cheap one and most quotients are in range.
fn moderate_argument(rng: &mut Rng) -> f64 {
    let exponent = 0x3ff - 5 + rng.next() % 15;
    let bits = exponent << 52 | rng.next() & ((1 << 52) - 1) | (rng.next() & 1) << 63;
    f64::from_bits(bits)
}

/// The double beyond `v` away from zero, for a finite nonzero `v`.
fn away(v: f64) -> f64 {
    f64::from_bits(v.to_bits() + 1)
}

/// For 0 < |x| <= 0x1.d12ed0af1a27ep-27, tan(x) = x + x^3/3 + ... is beyond x
/// in magnitude (x^3/3 > 0) and below the double beyond x by more than the
/// least subnormal (x^3/3 < half a gap, down to a subnormal x where it is
/// below the least subnormal, and still not zero). So the mode that rounds away
/// from zero for the sign of x (upward for x > 0, downward for x < 0) gives the
/// double beyond x, and the others give x. For a zero tan is the zero itself.
/// This is the closed form the C's `fma(x, 0x1p-54, x)` rounds to, written down
/// independently of `round_fma`.
fn tiny_tangent<R: Rounding>(x: f64) -> f64 {
    if x == 0.0 {
        return x;
    }
    let away_from_zero = match R::MODE {
        RoundingMode::Nearest | RoundingMode::TowardZero => false,
        RoundingMode::Upward => x > 0.0,
        RoundingMode::Downward => x < 0.0,
    };
    if away_from_zero { away(x) } else { x }
}

fn tiny_range_is_the_closed_form<R: Rounding>() {
    let mut rng = Rng(7);
    let mut arguments = vec![
        0.0,
        -0.0,
        f64::from_bits(1),
        -f64::from_bits(1),
        f64::from_bits(2),
        f64::from_bits(0x000f_ffff_ffff_ffff),
        -f64::from_bits(0x000f_ffff_ffff_ffff),
        f64::from_bits(0x0010_0000_0000_0000),
        // Powers of two, where the gap below is the smaller one.
        f64::from_bits(0x0020_0000_0000_0000),
        -f64::from_bits(0x3e30_0000_0000_0000),
        f64::from_bits(0x3e30_0000_0000_0000),
        // The last tiny argument, its negative, and its neighbor below.
        f64::from_bits(LAST_TINY),
        -f64::from_bits(LAST_TINY),
        f64::from_bits(LAST_TINY - 1),
    ];
    for _ in 0..20_000 {
        // Any exponent up to the last tiny argument, subnormals included.
        let bits = (rng.next() % (LAST_TINY + 1)) | (rng.next() & 1) << 63;
        arguments.push(f64::from_bits(bits));
    }
    for x in arguments {
        assert!(x.abs() <= f64::from_bits(LAST_TINY));
        assert_eq!(
            tan_with::<R>(x).to_bits(),
            tiny_tangent::<R>(x).to_bits(),
            "tan({x:e})"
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
/// neighboring doubles (tan(x) is never a double for a nonzero x, so they
/// differ), toward zero is the one of them nearer zero, and the nearest is one
/// of them.
fn check_the_four_modes(x: f64) {
    let (down, upward) = (tan_with::<Downward>(x), tan_with::<Upward>(x));
    let (zero, nearest) = (tan_with::<TowardZero>(x), tan_with::<Nearest>(x));
    assert_eq!(
        up(down).to_bits(),
        upward.to_bits(),
        "tan({x:e}): downward {down:e}, upward {upward:e}"
    );
    let nearer_zero = if down.abs() < upward.abs() {
        down
    } else {
        upward
    };
    assert_eq!(
        zero.to_bits(),
        nearer_zero.to_bits(),
        "tan({x:e}): toward zero"
    );
    assert!(
        nearest.to_bits() == down.to_bits() || nearest.to_bits() == upward.to_bits(),
        "tan({x:e}): nearest {nearest:e} between {down:e} and {upward:e}"
    );
}

#[test]
fn the_four_modes_bracket_the_tangent_for_moderate_arguments() {
    let mut rng = Rng(11);
    for _ in 0..300_000 {
        check_the_four_modes(moderate_argument(&mut rng));
    }
}

#[test]
fn the_four_modes_bracket_the_tangent_for_any_argument() {
    let mut rng = Rng(13);
    for _ in 0..300_000 {
        check_the_four_modes(any_argument(&mut rng));
    }
}

/// Where the fast path decides, the integer accurate path, which does not
/// share its arithmetic, gives the same result, in every directed mode; and
/// both paths are met (the fast one answers most arguments, the accurate path
/// is asked about the rest).
fn the_fast_path_agrees_with_the_accurate_path<R: Rounding>(seed: u64, moderate: bool) {
    let mut rng = Rng(seed);
    let (mut decided, mut asked) = (0, 0);
    for _ in 0..300_000 {
        let x = if moderate {
            moderate_argument(&mut rng)
        } else {
            any_argument(&mut rng)
        };
        let (h, l, err) = tan_fast(x);
        match decide::<R>(h, l, err.abs()) {
            Some(r) => {
                decided += 1;
                assert_eq!(
                    r.to_bits(),
                    tan_accurate::<R>(x).to_bits(),
                    "tan({x:e}): the fast path and the accurate path differ"
                );
            }
            None => asked += 1,
        }
    }
    assert!(decided > 250_000 && asked > 0, "{decided} {asked}");
}

#[test]
fn the_fast_path_agrees_with_the_accurate_path_upward() {
    the_fast_path_agrees_with_the_accurate_path::<Upward>(21, true);
    the_fast_path_agrees_with_the_accurate_path::<Upward>(22, false);
}

#[test]
fn the_fast_path_agrees_with_the_accurate_path_downward() {
    the_fast_path_agrees_with_the_accurate_path::<Downward>(23, true);
    the_fast_path_agrees_with_the_accurate_path::<Downward>(24, false);
}

#[test]
fn the_fast_path_agrees_with_the_accurate_path_toward_zero() {
    the_fast_path_agrees_with_the_accurate_path::<TowardZero>(25, true);
    the_fast_path_agrees_with_the_accurate_path::<TowardZero>(26, false);
}

/// The arguments near a multiple of 2 pi, where the fast path gives up before
/// computing (it returns the bound 1.0, which no decision can pass): each
/// directed mode takes the accurate path, and `tan_with` is its result.
#[test]
fn the_fast_path_that_gives_up_goes_to_the_accurate_path() {
    let two_pi = std::f64::consts::TAU;
    let mut gave_up = 0;
    for k in 1..2000u32 {
        // The doubles around k times 2 pi: the reduced argument is tiny or not.
        let around = f64::from(k) * two_pi;
        for x in [around, f64::from_bits(around.to_bits() + 1), -around] {
            let (h, l, err) = tan_fast(x);
            if err.abs() == 1.0 {
                gave_up += 1;
                assert_eq!(decide::<Upward>(h, l, err.abs()), None, "{x:e}");
                assert_eq!(decide::<Downward>(h, l, err.abs()), None, "{x:e}");
                assert_eq!(decide::<TowardZero>(h, l, err.abs()), None, "{x:e}");
                for (r, accurate) in [
                    (tan_with::<Upward>(x), tan_accurate::<Upward>(x)),
                    (tan_with::<Downward>(x), tan_accurate::<Downward>(x)),
                    (tan_with::<TowardZero>(x), tan_accurate::<TowardZero>(x)),
                ] {
                    assert_eq!(r.to_bits(), accurate.to_bits(), "{x:e}");
                }
            }
        }
    }
    assert!(gave_up > 0, "no argument made the fast path give up");
}

/// The table of exceptions of the accurate path: for each of its two
/// arguments, `e1 + e2` of the table is the correctly rounded tangent to
/// nearest. MPFR (`tan-modes/mpfr-exceptions.c`) gives tan(x) - e1 positive
/// for the first (tan(x) is e1 plus just under half a gap) and negative for
/// the second (tan(x) is 2^-146 below e1). So for a positive x the first lies
/// between e1 and the double above it, the second between the double below
/// e1 and e1: upward gives the upper one, downward and toward zero the lower
/// (the nearer to zero), and the mirror image holds for -x. The accurate path
/// alone gives these in each mode (the table's sums round in the mode), and
/// `tan_with` is its result.
#[test]
fn the_exceptions_are_rounded_in_each_mode() {
    // (the argument, e1 of the table, whether tan(x) is above e1)
    for (bits, e1, above) in [
        (0x3e9d_ffff_ffff_ff1fu64, 0x3e9e_0000_0000_0151u64, true),
        (0x3ead_ffff_ffff_fc7c, 0x3eae_0000_0000_0546, false),
    ] {
        // The doubles of positive magnitude that bracket tan(|x|).
        let (low, high) = if above { (e1, e1 + 1) } else { (e1 - 1, e1) };
        let (low, high) = (f64::from_bits(low), f64::from_bits(high));
        for negative in [false, true] {
            let x = f64::from_bits(bits | u64::from(negative) << 63);
            // By value: the lower and the upper double around tan(x).
            let (lower, upper) = if negative { (-high, -low) } else { (low, high) };
            let nearer_zero = if negative { upper } else { lower };
            let cases = [
                (
                    "upward",
                    tan_accurate::<Upward>(x),
                    tan_with::<Upward>(x),
                    upper,
                ),
                (
                    "downward",
                    tan_accurate::<Downward>(x),
                    tan_with::<Downward>(x),
                    lower,
                ),
                (
                    "toward zero",
                    tan_accurate::<TowardZero>(x),
                    tan_with::<TowardZero>(x),
                    nearer_zero,
                ),
            ];
            for (mode, accurate, with, want) in cases {
                assert_eq!(
                    accurate.to_bits(),
                    want.to_bits(),
                    "{x:e} {mode}: accurate path"
                );
                assert_eq!(with.to_bits(), want.to_bits(), "{x:e} {mode}: tan_with");
            }
            // To nearest the result is e1 for both: tan(x) is 2^-128 (relative)
            // below the midpoint above e1 for the first, 2^-146 below e1 for the
            // second. (The accurate path's integer result is already on the right
            // side of both: a run with the table never consulted passes this test,
            // so no control can tell the table's use from its absence.)
            let nearest = f64::from_bits(e1 | u64::from(negative) << 63);
            assert_eq!(
                tan_accurate::<Nearest>(x).to_bits(),
                nearest.to_bits(),
                "{x:e} nearest: accurate path"
            );
            assert_eq!(
                tan_with::<Nearest>(x).to_bits(),
                nearest.to_bits(),
                "{x:e} nearest: tan_with"
            );
        }
    }
}

/// An infinity gives the default NaN and a NaN its quieted self, in every mode
/// (the NaN rule of `src/nan.rs`).
#[test]
fn infinities_and_nans_follow_the_nan_rule() {
    fn check<R: Rounding>() {
        for x in [f64::INFINITY, f64::NEG_INFINITY] {
            assert_eq!(tan_with::<R>(x).to_bits(), DEFAULT_NAN.to_bits());
        }
        for bits in [
            0x7ff8_0000_0000_0000u64,
            0x7ff4_0000_0000_0001,
            0xfff8_0000_0000_0123,
            0xfff0_0000_0000_0001,
        ] {
            let x = f64::from_bits(bits);
            assert_eq!(tan_with::<R>(x).to_bits(), quieted(x).to_bits());
        }
    }
    check::<Nearest>();
    check::<Upward>();
    check::<Downward>();
    check::<TowardZero>();
}

/// No double argument gives an overflow, and none an underflow outside the
/// tiny range: the doubles nearest to an odd multiple of pi/2 have the largest
/// tangents, and the least is |x| itself for |x| < 1. The nearest one to a
/// multiple of pi/2 among all doubles is 6381956970095103 * 2^797 (the C's
/// comment on its reduction: no double is within 2^-60.888 of a multiple of
/// pi/2): its tangent is about 2^60.9.
#[test]
fn the_largest_tangent_is_far_below_overflow() {
    let x = 6_381_956_970_095_103.0 * 2f64.powi(797);
    let t = tan_with::<Nearest>(x).abs();
    assert!(t > 2f64.powi(60) && t < 2f64.powi(62), "{t:e}");
    for t in [
        tan_with::<Upward>(x),
        tan_with::<Downward>(x),
        tan_with::<TowardZero>(x),
    ] {
        assert!(t.abs() > 2f64.powi(60) && t.abs() < 2f64.powi(62), "{t:e}");
    }
}

/// Which of the two arguments of the table of exceptions reach it from
/// `tan` and `tan_with`. To nearest the C's test (`left == right`) fails for
/// the first (tan(x) is just under half a gap above e1 and the bound reaches
/// across the midpoint) and passes for the second (tan(x) is 2^-146 below the
/// double e1, so both ends of the interval round to e1): only the first row of
/// the table decides in round-to-nearest. In a directed mode it is the other
/// way round: the first lies far from every double, so the fast path decides
/// it, and the second, within the bound of a double, goes to the accurate path
/// and its second row. `the_exceptions_are_rounded_in_each_mode` has the results.
#[test]
fn each_exception_reaches_the_table_in_the_modes_the_fast_path_cannot_decide_it() {
    for (bits, nearest_reaches, directed_reaches) in [
        (0x3e9d_ffff_ffff_ff1fu64, true, false),
        (0x3ead_ffff_ffff_fc7c, false, true),
    ] {
        let x = f64::from_bits(bits);
        let (h, l, err) = tan_fast(x);
        let err = err.abs();
        let (left, right) = (h + (l - err), h + (l + err));
        assert_eq!(left != right, nearest_reaches, "{x:e} nearest");
        assert_eq!(
            decide::<Upward>(h, l, err).is_none(),
            directed_reaches,
            "{x:e} upward"
        );
        assert_eq!(
            decide::<Downward>(h, l, err).is_none(),
            directed_reaches,
            "{x:e} downward"
        );
        assert_eq!(
            decide::<TowardZero>(h, l, err).is_none(),
            directed_reaches,
            "{x:e} toward zero"
        );
    }
}
