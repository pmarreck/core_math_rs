//! `asin_with` in the directed modes against references that do not share its
//! code: the closed forms of the tiny range and of |x| = 1, the other modes of
//! the same argument (the four results of one argument are the doubles around
//! asin(x)), the accurate path against the fast path, and the arguments of the
//! C's table of exceptions.

use super::*;
use crate::asin::refine::as_asin_refine;
use crate::asin::refine_tables::DB;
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

/// The first argument that is not tiny (the C's `ax < 0x7cae26e892247dec`, on
/// the bits shifted left by one): 0x1.7137449123ef6p-26.
const FIRST_NOT_TINY: u64 = 0x3e57_1374_4912_3ef6;
/// 0.5 and 1 as bits.
const HALF: u64 = 0x3fe0_0000_0000_0000;
const ONE: u64 = 0x3ff0_0000_0000_0000;

/// An argument with bits in `low..=high` (a magnitude), sign at random.
fn argument_between(rng: &mut Rng, low: u64, high: u64) -> f64 {
    let bits = (low + rng.next() % (high - low + 1)) | ((rng.next() & 1) << 63);
    f64::from_bits(bits)
}

/// The double beyond `v` away from zero, for a finite nonzero `v`.
fn away(v: f64) -> f64 {
    f64::from_bits(v.to_bits() + 1)
}

/// For 0 < |x| < 0x1.7137449123ef6p-26, asin(x) = x + x^3/6 + ... is beyond x
/// in magnitude (x^3/6 > 0) and below the double beyond x by more than the
/// least subnormal (x^3/6 < half a gap there, down to a subnormal x where it
/// is below the least subnormal, and still not zero). So the mode that rounds
/// away from zero for the sign of x (upward for x > 0, downward for x < 0)
/// gives the double beyond x, and the others give x. For a zero asin is the
/// zero itself. This is the closed form the C's `fma(2^-55, x, x)` rounds to,
/// written down independently of `round_fma`.
fn tiny_arcsine<R: Rounding>(x: f64) -> f64 {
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
        f64::from_bits(FIRST_NOT_TINY - 1),
        -f64::from_bits(FIRST_NOT_TINY - 1),
        f64::from_bits(FIRST_NOT_TINY - 2),
    ];
    for _ in 0..20_000 {
        // Any exponent below the first argument that is not tiny, subnormals included.
        arguments.push(argument_between(&mut rng, 0, FIRST_NOT_TINY - 1));
    }
    for x in arguments {
        assert!(x.abs() < f64::from_bits(FIRST_NOT_TINY));
        assert_eq!(
            asin_with::<R>(x).to_bits(),
            tiny_arcsine::<R>(x).to_bits(),
            "asin({x:e})"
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
/// asin(1) is between that double and the next one up: nearest, downward and
/// toward zero give the double, upward the next one; the mirror image for -1.
#[test]
fn plus_or_minus_one_is_the_double_below_pi_over_two_or_the_next() {
    let half_pi = std::f64::consts::FRAC_PI_2;
    assert_eq!(half_pi.to_bits(), 0x3ff9_21fb_5444_2d18);
    let above = away(half_pi);
    assert_eq!(asin_with::<Nearest>(1.0).to_bits(), half_pi.to_bits());
    assert_eq!(asin_with::<Upward>(1.0).to_bits(), above.to_bits());
    assert_eq!(asin_with::<Downward>(1.0).to_bits(), half_pi.to_bits());
    assert_eq!(asin_with::<TowardZero>(1.0).to_bits(), half_pi.to_bits());
    assert_eq!(asin_with::<Nearest>(-1.0).to_bits(), (-half_pi).to_bits());
    assert_eq!(asin_with::<Upward>(-1.0).to_bits(), (-half_pi).to_bits());
    assert_eq!(asin_with::<Downward>(-1.0).to_bits(), (-above).to_bits());
    assert_eq!(
        asin_with::<TowardZero>(-1.0).to_bits(),
        (-half_pi).to_bits()
    );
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
/// neighboring doubles (asin(x) is never a double for a nonzero x, so they
/// differ), toward zero is the one of them nearer zero, and the nearest is one
/// of them.
fn check_the_four_modes(x: f64) {
    let (down, upward) = (asin_with::<Downward>(x), asin_with::<Upward>(x));
    let (zero, nearest) = (asin_with::<TowardZero>(x), asin_with::<Nearest>(x));
    assert_eq!(
        up(down).to_bits(),
        upward.to_bits(),
        "asin({x:e}): downward {down:e}, upward {upward:e}"
    );
    let nearer_zero = if down.abs() < upward.abs() {
        down
    } else {
        upward
    };
    assert_eq!(
        zero.to_bits(),
        nearer_zero.to_bits(),
        "asin({x:e}): toward zero"
    );
    assert!(
        nearest.to_bits() == down.to_bits() || nearest.to_bits() == upward.to_bits(),
        "asin({x:e}): nearest {nearest:e} between {down:e} and {upward:e}"
    );
}

/// The ranges of the C: |x| <= 0.5 (without the tiny range) and 0.5 < |x| < 1.
fn ranges() -> [(u64, u64); 2] {
    [(FIRST_NOT_TINY, HALF), (HALF + 1, ONE - 1)]
}

#[test]
fn the_four_modes_bracket_the_arcsine_in_every_range() {
    let mut rng = Rng(11);
    for (low, high) in ranges() {
        for _ in 0..200_000 {
            check_the_four_modes(argument_between(&mut rng, low, high));
        }
    }
}

/// The accurate path, whose last sum is the mode's, gives the result `asin_with`
/// gives, in every directed mode and range: the fast path's decisions (where
/// they are made) agree with it.
fn the_fast_path_agrees_with_the_accurate_path<R: Rounding>(seed: u64) {
    let mut rng = Rng(seed);
    for (low, high) in ranges() {
        for _ in 0..100_000 {
            let x = argument_between(&mut rng, low, high);
            let nearest = asin_with::<Nearest>(x);
            assert_eq!(
                asin_with::<R>(x).to_bits(),
                as_asin_refine::<R>(x, nearest).to_bits(),
                "asin({x:e}): the fast path and the accurate path differ"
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
/// path would be a unit off): the exact value is `db1 + db2` for a positive
/// argument, with `db2` tiny and of the sign that says on which side of `db1`
/// the value is, and `-db1 - db2` for a negative one. So the double next to
/// `db1` on that side is the directed result: the nearest is `db1` itself.
#[test]
fn the_table_of_exceptions_is_rounded_in_each_mode() {
    for entry in DB.iter() {
        let [argument, db1, db2] = *entry;
        for negative in [false, true] {
            let x = if negative { -argument } else { argument };
            let nearest = if negative { -db1 } else { db1 };
            // By value: the double above and the double below the table's result.
            let (upper, lower) = (up(nearest), -up(-nearest));
            // The exact value is beyond `db1` in the direction of `db2` for a
            // positive argument, and the mirror for a negative one.
            let above = (db2 > 0.0) != negative;
            let (want_up, want_down) = if above {
                (upper, nearest)
            } else {
                (nearest, lower)
            };
            let want_zero = if negative { want_up } else { want_down };
            let cases = [
                ("nearest", asin_with::<Nearest>(x), nearest),
                ("upward", asin_with::<Upward>(x), want_up),
                ("downward", asin_with::<Downward>(x), want_down),
                ("toward zero", asin_with::<TowardZero>(x), want_zero),
            ];
            for (mode, got, want) in cases {
                assert_eq!(got.to_bits(), want.to_bits(), "asin({x:e}) {mode}");
            }
        }
    }
}

/// An argument beyond 1 in magnitude, infinities included, gives the default
/// NaN, and a NaN its quieted self, in every mode (the NaN rule of
/// `src/nan.rs`); the zeros give themselves.
#[test]
fn the_domain_follows_the_nan_rule_and_zeros_are_exact() {
    fn check<R: Rounding>() {
        for bits in [
            0x3ff0_0000_0000_0001u64,
            0xbff0_0000_0000_0001,
            0x4000_0000_0000_0000,
            0x7fef_ffff_ffff_ffff,
            0xffef_ffff_ffff_ffff,
            0x7ff0_0000_0000_0000,
            0xfff0_0000_0000_0000,
        ] {
            let x = f64::from_bits(bits);
            assert_eq!(
                asin_with::<R>(x).to_bits(),
                DEFAULT_NAN.to_bits(),
                "{bits:#x}"
            );
        }
        for bits in [
            0x7ff0_0000_0000_0001u64,
            0x7ff4_0000_0000_0000,
            0x7ff8_0000_0000_0001,
            0xfff0_0000_0000_0001,
            0xfff8_0000_0000_0000,
            0xffff_ffff_ffff_ffff,
        ] {
            let x = f64::from_bits(bits);
            assert_eq!(
                asin_with::<R>(x).to_bits(),
                quieted(x).to_bits(),
                "{bits:#x}"
            );
        }
        for zero in [0.0, -0.0] {
            assert_eq!(asin_with::<R>(zero).to_bits(), zero.to_bits());
        }
    }
    check::<Nearest>();
    check::<Upward>();
    check::<Downward>();
    check::<TowardZero>();
}

/// Arguments whose arc sine lies within 2^-51 units in the last place of a
/// double (about 2^-105 relative), where a result in a directed mode is decided
/// by the sign of a tail the accurate path's double-double arithmetic can
/// barely represent. The accurate path in round-to-nearest arithmetic gives a
/// zero tail for each of them and so a wrong result in one directed mode (the
/// port's own first version of it did); the C's directed arithmetic, and so the
/// port's emulation of it operation by operation, gives the right sign. The
/// expected results are MPFR's (`mpfr-dir.c`, 53 bits, in each mode), which
/// share nothing with this crate or CORE-MATH:
/// (argument, nearest, upward, downward, toward zero).
#[test]
fn the_arguments_a_hundred_bits_from_a_double_are_rounded_as_mpfr_does() {
    let cases: [(u64, [u64; 4]); 7] = [
        (
            0x3eb5_cd1e_10a0_389c,
            [
                0x3eb5_cd1e_10a0_3f5b,
                0x3eb5_cd1e_10a0_3f5c,
                0x3eb5_cd1e_10a0_3f5b,
                0x3eb5_cd1e_10a0_3f5b,
            ],
        ),
        (
            0x3ed7_388a_0606_0094,
            [
                0x3ed7_388a_0606_8301,
                0x3ed7_388a_0606_8302,
                0x3ed7_388a_0606_8301,
                0x3ed7_388a_0606_8301,
            ],
        ),
        (
            0x3ed7_86bb_be16_e56a,
            [
                0x3ed7_86bb_be17_6d0e,
                0x3ed7_86bb_be17_6d0f,
                0x3ed7_86bb_be17_6d0e,
                0x3ed7_86bb_be17_6d0e,
            ],
        ),
        (
            0x3ef7_7cd8_5dfc_af2b,
            [
                0x3ef7_7cd8_5e05_1ebf,
                0x3ef7_7cd8_5e05_1ec0,
                0x3ef7_7cd8_5e05_1ebf,
                0x3ef7_7cd8_5e05_1ebf,
            ],
        ),
        (
            0x3f43_bc6c_8d1c_5490,
            [
                0x3f43_bc6c_a121_43b6,
                0x3f43_bc6c_a121_43b7,
                0x3f43_bc6c_a121_43b6,
                0x3f43_bc6c_a121_43b6,
            ],
        ),
        (
            0x3fb4_5132_d642_e713,
            [
                0x3fb4_56ac_9846_1b72,
                0x3fb4_56ac_9846_1b73,
                0x3fb4_56ac_9846_1b72,
                0x3fb4_56ac_9846_1b72,
            ],
        ),
        (
            0x3f41_e2e7_1dc3_1872,
            [
                0x3f41_e2e7_2ca9_e866,
                0x3f41_e2e7_2ca9_e866,
                0x3f41_e2e7_2ca9_e865,
                0x3f41_e2e7_2ca9_e865,
            ],
        ),
    ];
    for (argument, [nearest, upward, downward, toward_zero]) in cases {
        let x = f64::from_bits(argument);
        // The accurate path alone, whatever the fast path decides.
        let phi = asin_with::<Nearest>(x);
        assert_eq!(asin_with::<Nearest>(x).to_bits(), nearest, "{x:e} nearest");
        assert_eq!(asin_with::<Upward>(x).to_bits(), upward, "{x:e} upward");
        assert_eq!(
            asin_with::<Downward>(x).to_bits(),
            downward,
            "{x:e} downward"
        );
        assert_eq!(
            asin_with::<TowardZero>(x).to_bits(),
            toward_zero,
            "{x:e} toward zero"
        );
        assert_eq!(
            as_asin_refine::<Upward>(x, phi).to_bits(),
            upward,
            "{x:e} refine"
        );
        assert_eq!(
            as_asin_refine::<Downward>(x, phi).to_bits(),
            downward,
            "{x:e} refine"
        );
        // The mirror image: the results of -x are the negatives, with upward
        // and downward exchanged.
        assert_eq!(
            asin_with::<Upward>(-x).to_bits(),
            downward ^ (1 << 63),
            "{x:e} mirror"
        );
        assert_eq!(
            asin_with::<Downward>(-x).to_bits(),
            upward ^ (1 << 63),
            "{x:e} mirror"
        );
    }
}

/// The two ends of the C's test, each sum rounded in the mode, on operands built
/// so that a plain sum (to nearest) and the sum of the mode differ: the inner
/// sum `fl +- eps` at a power of two, and the outer sum at a tie or just beyond
/// one. The oracle sees these differences too rarely to catch a plain sum.
#[test]
fn the_sums_of_the_test_round_in_the_mode() {
    let p = |e: i32| 2f64.powi(e);
    // Inner sum, upward: 2^-52 + 2^-110 is 2^-52 + 2^-104 upward, 2^-52 to
    // nearest; added to 1.0 and rounded upward, the first is 1 + 2^-51 and
    // the second 1 + 2^-52. The lower end, 2^-52 - 2^-110, rounds up to 2^-52.
    let (ub, lb) = ends::<Upward>(1.0, p(-52), p(-110));
    assert_eq!((ub, lb), (1.0 + p(-51), 1.0 + p(-52)));
    // Inner sum, downward, the mirror image.
    let (ub, lb) = ends::<Downward>(-1.0, -p(-52), p(-110));
    assert_eq!((ub, lb), (-1.0 - p(-52), -1.0 - p(-51)));
    // Inner sum, toward zero: 2^-52 - 2^-110 is the double below 2^-52, which
    // added to 1.0 and truncated is 1.0 (to nearest the inner sum is 2^-52 and
    // the outer sum 1 + 2^-52).
    let (ub, lb) = ends::<TowardZero>(1.0, p(-52), p(-110));
    assert_eq!((ub, lb), (1.0 + p(-52), 1.0));
    // Outer sum: 1 + 2^-53 is a tie, which upward takes to 1 + 2^-52 (to
    // nearest it is 1.0); 1 - 2^-54 downward is 1 - 2^-53 (to nearest, the
    // tie goes to 1.0); 1 + (2^-53 + 2^-105) toward zero is 1.0 (to nearest it
    // is 1 + 2^-52).
    let (ub, lb) = ends::<Upward>(1.0, p(-53), 0.0);
    assert_eq!((ub, lb), (1.0 + p(-52), 1.0 + p(-52)));
    let (ub, lb) = ends::<Downward>(1.0, -p(-54), 0.0);
    assert_eq!((ub, lb), (1.0 - p(-53), 1.0 - p(-53)));
    let (ub, lb) = ends::<TowardZero>(1.0, p(-53) + p(-105), 0.0);
    assert_eq!((ub, lb), (1.0, 1.0));
}
