//! `atan_with` in the directed modes against references that do not share its
//! code: the closed forms of the tiny range and of the pair at the top of the
//! range, the other modes of the same argument (the four results of one
//! argument are the doubles around atan(x)), the accurate path against the
//! fast path, and the arguments of the C's table of exceptions.

use super::*;
use crate::atan::as_atan_refine2;
use crate::nan::{DEFAULT_NAN, quieted};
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

/// The least argument that is not tiny (the C's `at < 0x3e40000000000000`).
const FIRST_NOT_TINY: u64 = 0x3e40_0000_0000_0000;
/// The first argument of the pair range (the C's `at >= 0x434d02967c31cdb5`).
const FIRST_PAIR: u64 = 0x434d_0296_7c31_cdb5;

/// An argument with bits in `low..=high` (a magnitude), sign at random.
fn argument_between(rng: &mut Rng, low: u64, high: u64) -> f64 {
    let bits = (low + rng.next() % (high - low + 1)) | ((rng.next() & 1) << 63);
    f64::from_bits(bits)
}

/// The double beyond `v` toward zero, for a finite nonzero `v`.
fn toward_zero_of(v: f64) -> f64 {
    f64::from_bits(v.to_bits() - 1)
}

/// For 0 < |x| < 2^-27, atan(x) = x - x^3/3 + ... is below x in magnitude by
/// less than half a gap and by more than the least subnormal... except for
/// the least subnormal itself, where it is just below it, by less than half of
/// it, and still not zero. So the mode that rounds toward zero for the sign of
/// x (downward for x > 0, upward for x < 0, and toward zero) gives the double
/// beyond x toward zero, and the others give x. For a zero atan is the zero
/// itself. This is the closed form the C's `fma(-2^-54, x, x)` rounds to,
/// written down independently of `round_fma`.
fn tiny_arctangent<R: Rounding>(x: f64) -> f64 {
    if x == 0.0 {
        return x;
    }
    let toward_zero = match R::MODE {
        RoundingMode::Nearest => false,
        RoundingMode::TowardZero => true,
        RoundingMode::Upward => x < 0.0,
        RoundingMode::Downward => x > 0.0,
    };
    if toward_zero { toward_zero_of(x) } else { x }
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
        -f64::from_bits(0x0010_0000_0000_0000),
        f64::from_bits(0x0010_0000_0000_0001),
        // Powers of two, where the gap below is the smaller one.
        f64::from_bits(0x0020_0000_0000_0000),
        -f64::from_bits(0x3e30_0000_0000_0000),
        f64::from_bits(0x3e30_0000_0000_0000),
        // The last tiny argument, its negative, and the first beyond it.
        f64::from_bits(FIRST_NOT_TINY - 1),
        -f64::from_bits(FIRST_NOT_TINY - 1),
    ];
    for _ in 0..20_000 {
        // Any exponent below 2^-27, subnormals included.
        arguments.push(argument_between(&mut rng, 0, FIRST_NOT_TINY - 1));
    }
    for x in arguments {
        assert!(x.abs() < f64::from_bits(FIRST_NOT_TINY));
        assert_eq!(
            atan_with::<R>(x).to_bits(),
            tiny_arctangent::<R>(x).to_bits(),
            "atan({x:e})"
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

/// pi/2 is 0x1.921fb54442d18p+0 plus 0x1.1a62633145c07p-54 (and more), so
/// for every |x| from the first of the pair range up, atan(x) is between that
/// double and the next one away from zero (and above it, as 1/x is below that
/// excess): nearest, downward and toward zero (for a positive x) give the
/// double, upward the next one; the mirror image for a negative x.
#[test]
fn the_pair_range_is_the_double_below_pi_over_two_or_the_next() {
    let half_pi = std::f64::consts::FRAC_PI_2;
    assert_eq!(half_pi.to_bits(), 0x3ff9_21fb_5444_2d18);
    let above = f64::from_bits(half_pi.to_bits() + 1);
    let mut rng = Rng(5);
    let mut arguments = vec![
        f64::from_bits(FIRST_PAIR),
        f64::from_bits(FIRST_PAIR + 1),
        f64::MAX,
        f64::INFINITY,
    ];
    for _ in 0..20_000 {
        arguments.push(f64::from_bits(
            rng.next() % (0x7ff0_0000_0000_0000 - FIRST_PAIR + 1) + FIRST_PAIR,
        ));
    }
    for magnitude in arguments {
        for x in [magnitude, -magnitude] {
            let sign = x.signum();
            let by_sign = |positive: f64| positive.copysign(sign);
            assert_eq!(
                atan_with::<Nearest>(x).to_bits(),
                by_sign(half_pi).to_bits()
            );
            assert_eq!(
                atan_with::<Upward>(x).to_bits(),
                by_sign(if sign > 0.0 { above } else { half_pi }).to_bits(),
                "atan({x:e}) upward"
            );
            assert_eq!(
                atan_with::<Downward>(x).to_bits(),
                by_sign(if sign > 0.0 { half_pi } else { above }).to_bits(),
                "atan({x:e}) downward"
            );
            assert_eq!(
                atan_with::<TowardZero>(x).to_bits(),
                by_sign(half_pi).to_bits(),
                "atan({x:e}) toward zero"
            );
        }
    }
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
/// neighboring doubles (atan(x) is never a double for a nonzero x, so they
/// differ), toward zero is the one of them nearer zero, and the nearest is one
/// of them.
fn check_the_four_modes(x: f64) {
    let (down, upward) = (atan_with::<Downward>(x), atan_with::<Upward>(x));
    let (zero, nearest) = (atan_with::<TowardZero>(x), atan_with::<Nearest>(x));
    assert_eq!(
        up(down).to_bits(),
        upward.to_bits(),
        "atan({x:e}): downward {down:e}, upward {upward:e}"
    );
    let nearer_zero = if down.abs() < upward.abs() {
        down
    } else {
        upward
    };
    assert_eq!(
        zero.to_bits(),
        nearer_zero.to_bits(),
        "atan({x:e}): toward zero"
    );
    assert!(
        nearest.to_bits() == down.to_bits() || nearest.to_bits() == upward.to_bits(),
        "atan({x:e}): nearest {nearest:e} between {down:e} and {upward:e}"
    );
}

/// The four ranges of the C: small (below 0x1.b21c475e6362ap-8), central, the
/// range of `h = -1/x` and the pair range.
fn ranges() -> [(u64, u64); 4] {
    [
        (FIRST_NOT_TINY, 0x3f7b_21c4_75e6_3629),
        (0x3f7b_21c4_75e6_362a, 0x4062_ded8_e34a_9035),
        (0x4062_ded8_e34a_9036, FIRST_PAIR - 1),
        (FIRST_PAIR, 0x7fef_ffff_ffff_ffff),
    ]
}

#[test]
fn the_four_modes_bracket_the_arctangent_in_every_range() {
    let mut rng = Rng(11);
    for (low, high) in ranges() {
        for _ in 0..150_000 {
            check_the_four_modes(argument_between(&mut rng, low, high));
        }
    }
}

/// The accurate path, which has no rounding test of its own and whose last sum
/// is the mode's, gives the result `atan_with` gives, in every directed mode
/// and range: the fast path's decisions (where they are made) agree with it.
fn the_fast_path_agrees_with_the_accurate_path<R: Rounding>(seed: u64) {
    let mut rng = Rng(seed);
    for (low, high) in &ranges()[..3] {
        for _ in 0..100_000 {
            let x = argument_between(&mut rng, *low, *high);
            let nearest = atan_with::<Nearest>(x);
            assert_eq!(
                atan_with::<R>(x).to_bits(),
                as_atan_refine2::<R>(x, nearest).to_bits(),
                "atan({x:e}): the fast path and the accurate path differ"
            );
        }
    }
}

#[test]
fn the_fast_path_agrees_with_the_accurate_path_upward() {
    the_fast_path_agrees_with_the_accurate_path::<Upward>(21);
}

#[test]
fn the_fast_path_agrees_with_the_accurate_path_downward() {
    the_fast_path_agrees_with_the_accurate_path::<Downward>(23);
}

#[test]
fn the_fast_path_agrees_with_the_accurate_path_toward_zero() {
    the_fast_path_agrees_with_the_accurate_path::<TowardZero>(25);
}

/// The arguments of the C's table of exceptions (the inputs where its accurate
/// path would be a unit off): the exact value is `result + db2`, with `db2`
/// tiny of the sign of the third column (CORE-MATH's table, for the positive
/// argument). So the double next to the result on that side is the directed
/// result: upward for a positive tail, downward for a negative one, in both
/// signs of the argument (mirrored), and the nearest is the result itself.
#[test]
fn the_table_of_exceptions_is_rounded_in_each_mode() {
    // (argument, result of the table, whether the exact value is above it)
    let entries: [(u64, u64, bool); 10] = [
        (0x3f80_dc89_a3b5_5010, 0x3f80_dc70_ac22_8717, true),
        (0x3f7e_3fb4_1d2d_2260, 0x3f7e_3f90_13a8_52f8, true),
        (0x3fe7_ba49_f739_829f, 0x3fe4_6ac3_7224_3536, true),
        (0x3fca_933f_e176_b375, 0x3fca_33f3_2ac5_ceb5, false),
        (0x3f7b_b04a_7982_0063, 0x3f7b_b02e_d5c5_e956, false),
        (0x3f7c_d30a_9499_618b, 0x3f7c_d2eb_65f9_2a46, false),
        (0x3f8f_44aa_37b8_e66b, 0x3f8f_440b_0418_7c87, false),
        (0x3f7f_d2ac_95e5_7ef9, 0x3f7f_d282_9feb_c03a, false),
        (0x3f96_4190_79bb_f601, 0x3f96_40aa_de8f_5427, true),
        (0x3fcd_7688_0448_7b07, 0x3fcc_f567_6f37_3ec1, false),
    ];
    for (argument, result, above) in entries {
        for negative in [false, true] {
            let x = f64::from_bits(argument | u64::from(negative) << 63);
            let nearest = f64::from_bits(result | u64::from(negative) << 63);
            // The double above and the double below the table's result, by value.
            let (upper, lower) = (up(nearest), -up(-nearest));
            // The exact value is beyond the table's result in the direction
            // `above` says for a positive argument, and the mirror for a negative one.
            let (want_up, want_down) = if above != negative {
                (upper, nearest)
            } else {
                (nearest, lower)
            };
            let want_zero = if negative { want_up } else { want_down };
            let cases = [
                ("nearest", atan_with::<Nearest>(x), nearest),
                ("upward", atan_with::<Upward>(x), want_up),
                ("downward", atan_with::<Downward>(x), want_down),
                ("toward zero", atan_with::<TowardZero>(x), want_zero),
            ];
            for (mode, got, want) in cases {
                assert_eq!(got.to_bits(), want.to_bits(), "atan({x:e}) {mode}");
            }
        }
    }
}

/// A NaN gives its quieted self, in every mode (the NaN rule of `src/nan.rs`);
/// atan has no invalid operation of its own, so the default NaN is never its
/// result; the zeros give themselves.
#[test]
fn nans_follow_the_nan_rule_and_zeros_are_exact() {
    fn check<R: Rounding>() {
        for bits in [
            0x7ff0_0000_0000_0001u64,
            0x7ff4_0000_0000_0000,
            0x7ff8_0000_0000_0001,
            0xfff0_0000_0000_0001,
            0xfff8_0000_0000_0000,
            0xffff_ffff_ffff_ffff,
        ] {
            let x = f64::from_bits(bits);
            let result = atan_with::<R>(x);
            assert_eq!(result.to_bits(), quieted(x).to_bits(), "{bits:#x}");
            assert_ne!(result.to_bits(), DEFAULT_NAN.to_bits());
        }
        for zero in [0.0, -0.0] {
            assert_eq!(atan_with::<R>(zero).to_bits(), zero.to_bits());
        }
    }
    check::<Nearest>();
    check::<Upward>();
    check::<Downward>();
    check::<TowardZero>();
}

/// The two sums of the C's test, each rounded in the mode, on operands built
/// so that a plain sum (to nearest) and the sum of the mode differ: the inner
/// sum `f + up` at a power of two (to nearest it drops a tail that a directed
/// mode keeps or moves), and the outer sum at a tie or just beyond one. The
/// oracle sees these differences too rarely to catch a plain sum, since
/// `f` is far below the gap at the outer operand over most of the range.
#[test]
fn the_sums_of_the_test_round_in_the_mode() {
    let p = |e: i32| 2f64.powi(e);
    // Inner sum, upward: 2^-52 + 2^-110 is 2^-52 + 2^-104 upward, 2^-52 to
    // nearest; added to 1.0 and rounded upward, the first is 1 + 2^-51 and
    // the second 1 + 2^-52.
    let (ub, lb) = ends::<Upward>(1.0, p(-52), p(-110), p(-110));
    assert_eq!((ub, lb), (1.0 + p(-51), 1.0 + p(-51)));
    // Inner sum, downward, the mirror image.
    let (ub, lb) = ends::<Downward>(-1.0, -p(-52), -p(-110), -p(-110));
    assert_eq!((ub, lb), (-1.0 - p(-51), -1.0 - p(-51)));
    // Inner sum, toward zero: 2^-52 - 2^-110 is the double below 2^-52
    // toward zero, which added to 1.0 and truncated is 1.0 (to nearest the
    // inner sum is 2^-52 and the outer sum 1 + 2^-52).
    let (ub, lb) = ends::<TowardZero>(1.0, p(-52), -p(-110), -p(-110));
    assert_eq!((ub, lb), (1.0, 1.0));
    // Outer sum: 1 + 2^-53 is a tie, which upward takes to 1 + 2^-52 (to
    // nearest it is 1.0); 1 - 2^-54 downward is 1 - 2^-53 (to nearest, the
    // tie goes to 1.0); 1 + (2^-53 + 2^-105) toward zero is 1.0 (to nearest
    // it is 1 + 2^-52).
    let (ub, lb) = ends::<Upward>(1.0, p(-53), 0.0, 0.0);
    assert_eq!((ub, lb), (1.0 + p(-52), 1.0 + p(-52)));
    let (ub, lb) = ends::<Downward>(1.0, -p(-54), 0.0, 0.0);
    assert_eq!((ub, lb), (1.0 - p(-53), 1.0 - p(-53)));
    let (ub, lb) = ends::<TowardZero>(1.0, p(-53) + p(-105), 0.0, 0.0);
    assert_eq!((ub, lb), (1.0, 1.0));
    // The two ends are separate sums: `up` and `down` apply to `ub` and `lb`.
    let (ub, lb) = ends::<Upward>(1.0, p(-52), p(-110), -p(-110));
    assert_eq!((ub, lb), (1.0 + p(-51), 1.0 + p(-52)));
}
