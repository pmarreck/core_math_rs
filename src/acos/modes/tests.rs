//! `acos_with` in the directed modes against references that do not share its
//! code: the closed forms at 1, -1 and 0, the other modes of the same argument
//! (the four results of one argument are the doubles around acos(x)), the
//! accurate path against the fast path, and the arguments of the C's table of
//! exceptions.

use super::*;
use crate::acos::refine::as_acos_refine;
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

/// 2^-15, 0.5 and 1 as bits.
const SMALL: u64 = 0x3f00_0000_0000_0000;
const HALF: u64 = 0x3fe0_0000_0000_0000;
const ONE: u64 = 0x3ff0_0000_0000_0000;

/// An argument with bits in `low..=high` (a magnitude), sign at random.
fn argument_between(rng: &mut Rng, low: u64, high: u64) -> f64 {
    let bits = (low + rng.next() % (high - low + 1)) | ((rng.next() & 1) << 63);
    f64::from_bits(bits)
}

/// The double above `v` in value, for a finite `v` that is not -0.
fn up(v: f64) -> f64 {
    if v >= 0.0 {
        f64::from_bits(v.to_bits() + 1)
    } else {
        f64::from_bits(v.to_bits() - 1)
    }
}

/// pi/2 is 0x1.921fb54442d18p+0 plus 0x1.1a62633145c07p-54 (and more) and pi
/// is 0x1.921fb54442d18p+1 plus 0x1.1a62633145c07p-53: each a little above its
/// double, so nearest, downward and toward zero give the double, upward the
/// next one.
#[test]
fn zero_is_pi_over_two_and_minus_one_is_pi_and_one_is_zero() {
    let (half_pi, pi) = (std::f64::consts::FRAC_PI_2, std::f64::consts::PI);
    assert_eq!(half_pi.to_bits(), 0x3ff9_21fb_5444_2d18);
    assert_eq!(pi.to_bits(), 0x4009_21fb_5444_2d18);
    for zero in [0.0, -0.0] {
        assert_eq!(acos_with::<Nearest>(zero).to_bits(), half_pi.to_bits());
        assert_eq!(acos_with::<Upward>(zero).to_bits(), up(half_pi).to_bits());
        assert_eq!(acos_with::<Downward>(zero).to_bits(), half_pi.to_bits());
        assert_eq!(acos_with::<TowardZero>(zero).to_bits(), half_pi.to_bits());
    }
    assert_eq!(acos_with::<Nearest>(-1.0).to_bits(), pi.to_bits());
    assert_eq!(acos_with::<Upward>(-1.0).to_bits(), up(pi).to_bits());
    assert_eq!(acos_with::<Downward>(-1.0).to_bits(), pi.to_bits());
    assert_eq!(acos_with::<TowardZero>(-1.0).to_bits(), pi.to_bits());
    // acos(1) is exactly +0 in every mode (not -0 downward).
    assert_eq!(acos_with::<Nearest>(1.0).to_bits(), 0);
    assert_eq!(acos_with::<Upward>(1.0).to_bits(), 0);
    assert_eq!(acos_with::<Downward>(1.0).to_bits(), 0);
    assert_eq!(acos_with::<TowardZero>(1.0).to_bits(), 0);
}

/// For |x| below 2^-15 (the C's own branch), and the arguments near 0, the
/// result is pi/2 - x - x^3/6: the double at or next to pi/2's, by the mode.
/// Below 2^-54 the argument changes nothing, so the results are those of 0.
#[test]
fn tiny_arguments_give_the_results_of_zero() {
    let half_pi = std::f64::consts::FRAC_PI_2;
    for bits in [
        1u64,
        0x000f_ffff_ffff_ffff,
        0x0010_0000_0000_0000,
        0x3c00_0000_0000_0000,
    ] {
        for sign in [0u64, 1 << 63] {
            let x = f64::from_bits(bits | sign);
            assert_eq!(acos_with::<Nearest>(x).to_bits(), half_pi.to_bits());
            assert_eq!(acos_with::<Upward>(x).to_bits(), up(half_pi).to_bits());
            assert_eq!(acos_with::<Downward>(x).to_bits(), half_pi.to_bits());
            assert_eq!(acos_with::<TowardZero>(x).to_bits(), half_pi.to_bits());
        }
    }
}

/// The four modes of one argument are consistent: downward and upward are
/// neighboring doubles (acos(x) is never a double for x other than 1, so they
/// differ), toward zero is the downward one (acos is positive), and the
/// nearest is one of them.
fn check_the_four_modes(x: f64) {
    let (down, upward) = (acos_with::<Downward>(x), acos_with::<Upward>(x));
    let (zero, nearest) = (acos_with::<TowardZero>(x), acos_with::<Nearest>(x));
    assert_eq!(
        up(down).to_bits(),
        upward.to_bits(),
        "acos({x:e}): downward {down:e}, upward {upward:e}"
    );
    assert_eq!(zero.to_bits(), down.to_bits(), "acos({x:e}): toward zero");
    assert!(
        nearest.to_bits() == down.to_bits() || nearest.to_bits() == upward.to_bits(),
        "acos({x:e}): nearest {nearest:e} between {down:e} and {upward:e}"
    );
}

/// The ranges of the C: |x| < 2^-15, 2^-15 < |x| <= 0.5, and 0.5 < |x| < 1.
fn ranges() -> [(u64, u64); 3] {
    [
        (0x3c90_0000_0000_0000, SMALL),
        (SMALL + 1, HALF),
        (HALF + 1, ONE - 1),
    ]
}

#[test]
fn the_four_modes_bracket_the_arccosine_in_every_range() {
    let mut rng = Rng(11);
    for (low, high) in ranges() {
        for _ in 0..150_000 {
            check_the_four_modes(argument_between(&mut rng, low, high));
        }
    }
}

/// The accurate path, whose last sum is the mode's, gives the result `acos_with`
/// gives, in every directed mode and range: the fast path's decisions (where
/// they are made) agree with it.
fn the_fast_path_agrees_with_the_accurate_path<R: Rounding>(seed: u64) {
    let mut rng = Rng(seed);
    for (low, high) in ranges() {
        for _ in 0..70_000 {
            let x = argument_between(&mut rng, low, high);
            let nearest = acos_with::<Nearest>(x);
            assert_eq!(
                acos_with::<R>(x).to_bits(),
                as_acos_refine::<R>(x, nearest).to_bits(),
                "acos({x:e}): the fast path and the accurate path differ"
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

/// The five arguments of the C's table of exceptions (the inputs where its
/// accurate path would be a unit off): the C returns `db1 + tail` with a tiny
/// tail of a sign (the first four positive, the last negative) and, for the
/// third, a tail of 0.75 units in the last place. So the exact value lies
/// between the double below it and the double above it, which are the downward
/// and the upward results (and toward zero, the value being positive), and the
/// nearest result is the one `db1 + tail` rounds to: the lower double for four
/// of them and the upper for the third and the last (whose value is just under
/// `db1`, the upper).
#[test]
fn the_table_of_exceptions_is_rounded_in_each_mode() {
    // (argument, the double below the exact value, whether the nearest is the one above)
    let entries: [(u64, u64, bool); 5] = [
        (0x3fef_ffff_ffff_fdc0, 0x3e98_0000_0000_0024, false),
        (0x3fb5_3ea6_c725_5e88, 0x3ff7_cdac_b6bb_e707, false),
        (0x3f4f_d737_be91_4578, 0x3ff9_1e00_6d41_d8d8, true),
        (0x3fef_ffff_ffff_ff70, 0x3e88_0000_0000_0009, false),
        (0x3fa3_90e6_939c_d1a6, 0x3ff8_856a_5d32_96a3, true),
    ];
    for (argument, below, nearest_above) in entries {
        let x = f64::from_bits(argument);
        let (lower, upper) = (f64::from_bits(below), f64::from_bits(below + 1));
        let nearest = if nearest_above { upper } else { lower };
        let cases = [
            ("nearest", acos_with::<Nearest>(x), nearest),
            ("upward", acos_with::<Upward>(x), upper),
            ("downward", acos_with::<Downward>(x), lower),
            ("toward zero", acos_with::<TowardZero>(x), lower),
        ];
        for (mode, got, want) in cases {
            assert_eq!(got.to_bits(), want.to_bits(), "acos({x:e}) {mode}");
        }
    }
}

/// An argument whose arc cosine lies within 2^-52 units in the last place of a
/// double (about 2^-105 relative), where a result in a directed mode is decided
/// by the sign of a tail the accurate path's double-double arithmetic can barely
/// represent, so that it depends on the arithmetic that computed it (see
/// `src/rounding/dd.rs`). The expected results are MPFR's (`mpfr-dir.c`, 53
/// bits, in each mode), which share nothing with this crate or CORE-MATH:
/// (argument, nearest, upward, downward, toward zero), and the fifth argument of
/// the table of exceptions, whose value is 2^-57 units from a double.
#[test]
fn the_arguments_a_hundred_bits_from_a_double_are_rounded_as_mpfr_does() {
    let cases: [(u64, [u64; 4]); 2] = [
        (
            0x3fe7_8daf_0103_6d0d,
            [
                0x3fe7_cb76_4852_6f99,
                0x3fe7_cb76_4852_6f99,
                0x3fe7_cb76_4852_6f98,
                0x3fe7_cb76_4852_6f98,
            ],
        ),
        (
            0x3fa3_90e6_939c_d1a6,
            [
                0x3ff8_856a_5d32_96a4,
                0x3ff8_856a_5d32_96a4,
                0x3ff8_856a_5d32_96a3,
                0x3ff8_856a_5d32_96a3,
            ],
        ),
    ];
    for (argument, [nearest, upward, downward, toward_zero]) in cases {
        let x = f64::from_bits(argument);
        let phi = acos_with::<Nearest>(x);
        assert_eq!(acos_with::<Nearest>(x).to_bits(), nearest, "{x:e} nearest");
        assert_eq!(acos_with::<Upward>(x).to_bits(), upward, "{x:e} upward");
        assert_eq!(
            acos_with::<Downward>(x).to_bits(),
            downward,
            "{x:e} downward"
        );
        assert_eq!(
            acos_with::<TowardZero>(x).to_bits(),
            toward_zero,
            "{x:e} toward zero"
        );
        assert_eq!(
            as_acos_refine::<Upward>(x, phi).to_bits(),
            upward,
            "{x:e} refine"
        );
        assert_eq!(
            as_acos_refine::<Downward>(x, phi).to_bits(),
            downward,
            "{x:e} refine"
        );
    }
}

/// An argument beyond 1 in magnitude, infinities included, gives the default
/// NaN, and a NaN its quieted self, in every mode (the NaN rule of
/// `src/nan.rs`).
#[test]
fn the_domain_follows_the_nan_rule() {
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
                acos_with::<R>(x).to_bits(),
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
                acos_with::<R>(x).to_bits(),
                quieted(x).to_bits(),
                "{bits:#x}"
            );
        }
    }
    check::<Nearest>();
    check::<Upward>();
    check::<Downward>();
    check::<TowardZero>();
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
