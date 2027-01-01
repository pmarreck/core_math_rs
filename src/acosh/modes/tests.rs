//! `acosh_with` in the directed modes against references that do not share its
//! code: the four modes of one argument (the results around acosh(x)), the
//! accurate paths against the fast path's decisions, the exceptional cases'
//! sums against their closed form, and the special values.

use super::super::fast::first_eps;
use super::super::refine_tables::DB;
use super::*;
use crate::rounding::Nearest;
use crate::rounding::tests::{bits_of, reference, split};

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

/// An argument above 1 with any exponent (1 < x < 2^1024), so the branches of
/// the fast path by magnitude are met in proportion to the exponents.
fn any_argument(rng: &mut Rng) -> f64 {
    let exponent = 0x3ff + rng.next() % (0x7fe - 0x3ff + 1);
    let bits = exponent << 52 | rng.next() & ((1 << 52) - 1);
    let x = f64::from_bits(bits);
    // The exponent 0x3ff is [1, 2): never below 1, and never exactly 1.
    if x == 1.0 {
        f64::from_bits(bits + 1)
    } else {
        x
    }
}

/// An argument just above 1, 1 < x < 1.5: the first branch (the square root
/// of 2(x-1)) and the start of the second.
fn near_one_argument(rng: &mut Rng) -> f64 {
    let bits =
        0x3ff0_0000_0000_0000 + 1 + rng.next() % (0x3ff8_0000_0000_0000 - 0x3ff0_0000_0000_0001);
    f64::from_bits(bits)
}

/// The double above the positive double `v`.
fn up(v: f64) -> f64 {
    f64::from_bits(v.to_bits() + 1)
}

/// The four modes of one argument are consistent: downward and upward are
/// neighboring doubles (acosh(x) is never a double for x > 1, so they differ),
/// toward zero is downward (the result is positive), and the nearest is one
/// of them.
fn check_the_four_modes(x: f64) {
    let (down, upward) = (acosh_with::<Downward>(x), acosh_with::<Upward>(x));
    let (zero, nearest) = (acosh_with::<TowardZero>(x), acosh_with::<Nearest>(x));
    assert_eq!(
        up(down).to_bits(),
        upward.to_bits(),
        "acosh({x:e}): downward {down:e}, upward {upward:e}"
    );
    assert_eq!(zero.to_bits(), down.to_bits(), "acosh({x:e}): toward zero");
    assert!(
        nearest.to_bits() == down.to_bits() || nearest.to_bits() == upward.to_bits(),
        "acosh({x:e}): nearest {nearest:e} between {down:e} and {upward:e}"
    );
}

#[test]
fn the_four_modes_bracket_the_inverse_hyperbolic_cosine() {
    let mut rng = Rng(11);
    for _ in 0..300_000 {
        check_the_four_modes(any_argument(&mut rng));
        check_the_four_modes(near_one_argument(&mut rng));
    }
}

/// The accurate path of the C for `x` in the mode `R`, as `c_test` calls it.
fn accurate<R: Rounding>(x: f64) -> f64 {
    let fast = approximate::<R>(x);
    match fast.retry {
        Retry::One { z, sl } => as_acosh_one::<R>(z, fast.h, sl),
        Retry::Refine => {
            let (lb, _) = c_sums::<R>(fast.h, fast.l, fast.eps);
            as_acosh_refine::<R>(x, round_product::<R>(INV_LOG2, lb))
        }
    }
}

/// Where the fast path decides, the accurate path, which is a different
/// computation (double-double with the quadripartite tables, or the
/// polynomial in x - 1), gives the same result in every directed mode; and
/// both are met.
fn the_fast_path_agrees_with_the_accurate_path<R: Rounding>(seed: u64) {
    let mut rng = Rng(seed);
    let (mut decided, mut asked) = (0, 0);
    for i in 0..300_000 {
        let x = if i % 2 == 0 {
            any_argument(&mut rng)
        } else {
            near_one_argument(&mut rng)
        };
        let fast = approximate::<R>(x);
        match decide::<R>(fast.h, fast.l, fast.eps) {
            Some(r) => {
                decided += 1;
                assert_eq!(
                    r.to_bits(),
                    accurate::<R>(x).to_bits(),
                    "acosh({x:e}): the fast path and the accurate path differ"
                );
            }
            None => asked += 1,
        }
    }
    // The first branch's eps is wide (a few percent of the result's gap
    // and more), so a quarter or so of the arguments go to the C's test.
    assert!(decided > 200_000 && asked > 0, "{decided} {asked}");
}

#[test]
fn the_fast_path_agrees_with_the_accurate_path_upward() {
    the_fast_path_agrees_with_the_accurate_path::<Upward>(21);
}

#[test]
fn the_fast_path_agrees_with_the_accurate_path_downward() {
    the_fast_path_agrees_with_the_accurate_path::<Downward>(22);
}

#[test]
fn the_fast_path_agrees_with_the_accurate_path_toward_zero() {
    the_fast_path_agrees_with_the_accurate_path::<TowardZero>(23);
}

/// What the C's own test and the accurate path give, for the arguments where
/// `round_pair_scaled` declines (they are met, about 1 in 100 here): the same
/// as the accurate path alone, in each directed mode, since the C's test only
/// decides between returning the fast result and the accurate one.
#[test]
fn the_c_test_agrees_with_the_accurate_path_where_the_pair_test_declines() {
    fn run<R: Rounding>(seed: u64) {
        let mut rng = Rng(seed);
        let mut declined = 0;
        for i in 0..300_000 {
            let x = if i % 2 == 0 {
                any_argument(&mut rng)
            } else {
                near_one_argument(&mut rng)
            };
            let fast = approximate::<R>(x);
            if decide::<R>(fast.h, fast.l, fast.eps).is_none() {
                declined += 1;
                assert_eq!(
                    c_test::<R>(x, fast.h, fast.l, fast.eps, fast.retry).to_bits(),
                    accurate::<R>(x).to_bits(),
                    "acosh({x:e})"
                );
            }
        }
        assert!(declined > 0);
    }
    run::<Upward>(31);
    run::<Downward>(32);
    run::<TowardZero>(33);
}

/// The exceptional cases of the accurate path (`db` of the C): each entry is
/// `f + lo` with `lo` a power of two far below a half gap of `f`, so the sum
/// is `f` to nearest, and in a directed mode the double beyond `f` when the
/// mode rounds toward `lo`'s side. That closed form is independent of
/// `round_sum`.
#[test]
fn the_exceptional_cases_are_rounded_in_each_mode() {
    for entry in DB.iter() {
        let (x, f, lo) = (entry[0], entry[1], entry[2]);
        let upward = if lo > 0.0 { up(f) } else { f };
        let downward = if lo > 0.0 {
            f
        } else {
            f64::from_bits(f.to_bits() - 1)
        };
        for (mode, expected) in [
            (acosh_with::<Nearest>(x), f),
            (acosh_with::<Upward>(x), upward),
            (acosh_with::<Downward>(x), downward),
            (acosh_with::<TowardZero>(x), downward),
        ] {
            assert_eq!(mode.to_bits(), expected.to_bits(), "acosh({x:e})");
        }
    }
}

#[test]
fn one_is_plus_zero_in_every_mode() {
    for result in [
        acosh_with::<Nearest>(1.0),
        acosh_with::<Upward>(1.0),
        acosh_with::<Downward>(1.0),
        acosh_with::<TowardZero>(1.0),
    ] {
        assert_eq!(result.to_bits(), 0);
    }
}

/// The special values follow the NaN rule in every mode: an argument below 1
/// (-0, the negatives, -inf, [+0, 1)) is invalid and gives `DEFAULT_NAN`, a NaN
/// argument is quieted, +inf is +inf.
fn special_values<R: Rounding>() {
    for bits in [
        0x0000_0000_0000_0000u64,
        0x8000_0000_0000_0000,
        0x0000_0000_0000_0001,
        0x3fef_ffff_ffff_ffff,
        0xbff0_0000_0000_0000,
        0xffef_ffff_ffff_ffff,
        0xfff0_0000_0000_0000,
    ] {
        let result = acosh_with::<R>(f64::from_bits(bits));
        assert_eq!(result.to_bits(), DEFAULT_NAN.to_bits(), "{bits:#x}");
    }
    for bits in [
        0x7ff8_0000_0000_0000u64,
        0xfff8_0000_0000_0001,
        0x7ff4_0000_0000_0000,
        0xfff0_0000_0000_0001,
    ] {
        let x = f64::from_bits(bits);
        assert_eq!(
            acosh_with::<R>(x).to_bits(),
            quieted(x).to_bits(),
            "{bits:#x}"
        );
    }
    assert_eq!(acosh_with::<R>(f64::INFINITY), f64::INFINITY);
}

#[test]
fn the_special_values_in_every_mode() {
    special_values::<Nearest>();
    special_values::<Upward>();
    special_values::<Downward>();
    special_values::<TowardZero>();
}

/// The largest double: acosh is 710.47..., finite in every mode.
#[test]
fn the_largest_double_has_a_finite_result() {
    for result in [
        acosh_with::<Nearest>(f64::MAX),
        acosh_with::<Upward>(f64::MAX),
        acosh_with::<Downward>(f64::MAX),
        acosh_with::<TowardZero>(f64::MAX),
    ] {
        assert!((710.4..710.5).contains(&result), "{result}");
    }
}

/// The first branch's `eps` is negative where its `ds` is, and the pair test
/// takes its magnitude: the arguments of that branch (1 < x < 0x1.1e83e425aee63p+0)
/// are decided by it, all but a few in a hundred, in every directed mode. A
/// test that took `eps` as it is would decline them all (the contract of
/// `round_pair_scaled` wants a positive `eps`) and send each to the C's own
/// test, with the right result and a slower path.
#[test]
fn the_pair_test_decides_the_first_branch() {
    fn run<R: Rounding>(seed: u64) {
        let mut rng = Rng(seed);
        let (mut decided, mut total, mut negative) = (0, 0, 0);
        for _ in 0..100_000 {
            let bits = 0x3ff0_0000_0000_0001
                + rng.next() % (0x3ff1_e83e_425a_ee63 - 0x3ff0_0000_0000_0001);
            let fast = approximate::<R>(f64::from_bits(bits));
            total += 1;
            negative += usize::from(fast.eps < 0.0);
            decided += usize::from(decide::<R>(fast.h, fast.l, fast.eps).is_some());
        }
        assert!(
            negative > total / 2,
            "eps is negative for {negative} of {total}"
        );
        assert!(decided * 100 > total * 80, "{decided} of {total} decided");
    }
    run::<Upward>(41);
    run::<Downward>(42);
    run::<TowardZero>(43);
}

/// The C's rounding test in the mode: `h + (l - eps)` and `h + (l + eps)`,
/// each addition rounded in the mode, and the result when the two agree.
fn c_decision<R: Rounding>(h: f64, l: f64, eps: f64) -> Option<f64> {
    let (lb, ub) = c_sums::<R>(h, l, eps);
    if lb == ub { Some(lb) } else { None }
}

/// The decisions on a synthetic fast path, where the right answer is known in
/// closed form: `h + l` with a double `h = 1.5` and `eps = 2^-60`. When `l`
/// is within `eps` of zero, `h` itself, a double, is within `eps` of the
/// value, so the two tests must decline (the rounding of the value is not
/// certain); further away, the value is strictly above or below `h`, and the
/// directed result is `h` or the double beside it.
fn the_decisions_on_a_synthetic_fast_path<R: Rounding>(decision: fn(f64, f64, f64) -> Option<f64>) {
    let (h, eps) = (1.5_f64, f64::from_bits(0x3c30_0000_0000_0000)); // 2^-60
    let above = f64::from_bits(h.to_bits() + 1);
    let below = f64::from_bits(h.to_bits() - 1);
    for l in [0.0, 0.5 * eps, -0.5 * eps, 0.9 * eps, -0.9 * eps] {
        assert_eq!(decision(h, l, eps), None, "l = {l:e}");
        assert_eq!(decision(h, l, -eps), None, "l = {l:e}, eps negative");
    }
    // Strictly above h (within a gap): upward is the next double, the rest h.
    let want_above = match R::MODE {
        RoundingMode::Upward => above,
        _ => h,
    };
    // Strictly below h: downward and toward zero (h > 0) the double below.
    let want_below = match R::MODE {
        RoundingMode::Upward => h,
        _ => below,
    };
    // The widened test of the pair test (about 2 eps) declines where the C's
    // test, at 1.5 eps, decides.
    for l in [3.0 * eps, 100.0 * eps] {
        assert_eq!(decision(h, l, eps), Some(want_above), "l = {l:e}");
        assert_eq!(
            decision(h, l, -eps),
            Some(want_above),
            "l = {l:e}, eps negative"
        );
    }
    for l in [-3.0 * eps, -100.0 * eps] {
        assert_eq!(decision(h, l, eps), Some(want_below), "l = {l:e}");
        assert_eq!(
            decision(h, l, -eps),
            Some(want_below),
            "l = {l:e}, eps negative"
        );
    }
}

#[test]
fn the_pair_test_on_a_synthetic_fast_path_upward() {
    the_decisions_on_a_synthetic_fast_path::<Upward>(decide::<Upward>);
}

#[test]
fn the_pair_test_on_a_synthetic_fast_path_downward() {
    the_decisions_on_a_synthetic_fast_path::<Downward>(decide::<Downward>);
}

#[test]
fn the_pair_test_on_a_synthetic_fast_path_toward_zero() {
    the_decisions_on_a_synthetic_fast_path::<TowardZero>(decide::<TowardZero>);
}

#[test]
fn the_c_test_on_a_synthetic_fast_path_upward() {
    the_decisions_on_a_synthetic_fast_path::<Upward>(c_decision::<Upward>);
}

#[test]
fn the_c_test_on_a_synthetic_fast_path_downward() {
    the_decisions_on_a_synthetic_fast_path::<Downward>(c_decision::<Downward>);
}

#[test]
fn the_c_test_on_a_synthetic_fast_path_toward_zero() {
    the_decisions_on_a_synthetic_fast_path::<TowardZero>(c_decision::<TowardZero>);
}

/// The C's `eps` of the first branch is the exact difference
/// `l * 2^-50 - h * 2^-104` rounded in the mode: against the integer reference,
/// for the arguments `h` (a square root, 2^-26 to 0.6) and `l` (a tenth of
/// `h` times 1 - x to 2^-54 of it, either sign) the first branch produces.
fn the_first_eps_is_the_rounded_difference<R: Rounding>(seed: u64) {
    let mut rng = Rng(seed);
    for _ in 0..200_000 {
        let h =
            f64::from_bits(((0x3e5 + rng.next() % 0x1f) << 52) | (rng.next() & ((1 << 52) - 1)));
        let l = f64::from_bits(
            ((0x3c9 + rng.next() % 0x1f) << 52)
                | (rng.next() & ((1 << 52) - 1))
                | (rng.next() & 1) << 63,
        );
        let ((ml, ql), (mh, qh)) = (
            split(l * f64::from_bits(0x3cd0_0000_0000_0000)),
            split(h * f64::from_bits(0x3970_0000_0000_0000)),
        );
        let q = ql.min(qh);
        let m = (ml << (ql - q)) - (mh << (qh - q));
        if m == 0 || 128 - m.unsigned_abs().leading_zeros() > 120 {
            continue;
        }
        let want = reference(m, q, R::MODE);
        let got = first_eps::<R>(h, l);
        assert_eq!(
            got.to_bits(),
            want.to_bits(),
            "h {} l {}",
            bits_of(h),
            bits_of(l)
        );
    }
}

#[test]
fn the_first_eps_is_the_rounded_difference_upward() {
    the_first_eps_is_the_rounded_difference::<Upward>(51);
}

#[test]
fn the_first_eps_is_the_rounded_difference_downward() {
    the_first_eps_is_the_rounded_difference::<Downward>(52);
}

#[test]
fn the_first_eps_is_the_rounded_difference_toward_zero() {
    the_first_eps_is_the_rounded_difference::<TowardZero>(53);
}

/// The directed modes' fast path (`approximate`, in `fast.rs`) is a copy of
/// the plain function's body, so that the plain function keeps its machine
/// code: where its test passes, the plain function returns the same double.
#[test]
fn the_shared_fast_path_is_the_plain_functions() {
    let mut rng = Rng(71);
    let mut agree = 0;
    for i in 0..300_000 {
        let x = if i % 2 == 0 {
            any_argument(&mut rng)
        } else {
            near_one_argument(&mut rng)
        };
        let fast = approximate::<Nearest>(x);
        let lb = fast.h + (fast.l - fast.eps);
        let ub = fast.h + (fast.l + fast.eps);
        if lb == ub {
            agree += 1;
            assert_eq!(lb.to_bits(), acosh(x).to_bits(), "acosh({x:e})");
        }
    }
    assert!(agree > 200_000, "{agree}");
}

/// cr_acosh before the rounding test on both branches. In particular,
/// downward at 0x3ff4e4a441585337, nearest arithmetic would skip refinement.
#[test]
fn fast_bounds_match_c_in_every_mode() {
    fn parts<R: Rounding>(x: f64) -> [f64; 5] {
        let fast = approximate::<R>(x);
        let (lb, ub) = c_sums::<R>(fast.h, fast.l, fast.eps);
        [fast.h, fast.l, fast.eps, lb, ub]
    }
    crate::rounding::tests::check_bounds(
        include_str!("fast.txt"),
        12,
        [
            parts::<Nearest>,
            parts::<Upward>,
            parts::<Downward>,
            parts::<TowardZero>,
        ],
    );
}
