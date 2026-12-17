//! `atanh_with` in the directed modes against references that do not share its
//! code: the closed form of the tiny range, the four modes of one argument
//! (the results around atanh(x)) and the oddness of the function, the
//! accurate paths against the fast path's decisions, the C's `eps` against
//! exact integer arithmetic, the exceptional cases' sums against their closed
//! form, and the special values.

use super::super::refine_tables::DB;
use super::*;
use crate::nan::{DEFAULT_NAN, quieted};
use crate::rounding::Nearest;
use crate::rounding::tests::{bits_of, fits, reference, split};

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

/// The first argument that is not tiny: 0x1.d12ed0af1a27fp-27.
const FIRST_NOT_TINY: u64 = 0x3e4d_12ed_0af1_a27f;

/// An argument of the second branch, 1/4 <= |x| < 1, of either sign.
fn large_argument(rng: &mut Rng) -> f64 {
    let magnitude =
        0x3fd0_0000_0000_0000 + rng.next() % (0x3ff0_0000_0000_0000 - 0x3fd0_0000_0000_0000);
    f64::from_bits(magnitude | (rng.next() & 1) << 63)
}

/// An argument of the first branch, 0x1.d12ed0af1a27fp-27 <= |x| < 1/4, of
/// either sign, any exponent.
fn small_argument(rng: &mut Rng) -> f64 {
    let magnitude = FIRST_NOT_TINY + rng.next() % (0x3fd0_0000_0000_0000 - FIRST_NOT_TINY);
    f64::from_bits(magnitude | (rng.next() & 1) << 63)
}

/// The double beyond `v` away from zero, for a finite nonzero `v`.
fn away(v: f64) -> f64 {
    f64::from_bits(v.to_bits() + 1)
}

/// The double beyond `v` toward zero, for a finite nonzero `v`.
fn toward(v: f64) -> f64 {
    f64::from_bits(v.to_bits() - 1)
}

/// The double above `v`, for a finite nonzero `v`.
fn next_up(v: f64) -> f64 {
    if v > 0.0 { away(v) } else { toward(v) }
}

/// For 0 < |x| < 0x1.d12ed0af1a27fp-27, atanh(x) = x + x^3/3 + ... is beyond x
/// in magnitude and short of the double beyond x by more than the least
/// subnormal can resolve (x^3/3 is below half a gap, down to a subnormal x
/// where it is below the least subnormal, and still not zero). So the mode
/// that rounds the magnitude up (upward for x > 0, downward for x < 0) gives
/// the double beyond x away from zero, and the others give x. This is the
/// closed form the C's `fma(x, 2^-55, x)` rounds to, written down
/// independently of `round_fma`. For a zero atanh is the zero itself.
fn tiny_inverse_tangent<R: Rounding>(x: f64) -> f64 {
    if x == 0.0 {
        return x;
    }
    let magnitude_up = match R::MODE {
        RoundingMode::Nearest | RoundingMode::TowardZero => false,
        RoundingMode::Upward => x > 0.0,
        RoundingMode::Downward => x < 0.0,
    };
    if magnitude_up { away(x) } else { x }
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
        // Any exponent up to the last tiny argument, subnormals included.
        let bits = (rng.next() % FIRST_NOT_TINY) | (rng.next() & 1) << 63;
        arguments.push(f64::from_bits(bits));
    }
    for x in arguments {
        assert!(x.abs().to_bits() < FIRST_NOT_TINY);
        assert_eq!(
            atanh_with::<R>(x).to_bits(),
            tiny_inverse_tangent::<R>(x).to_bits(),
            "atanh({x:e})"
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

/// The four modes of one argument are consistent: downward and upward are
/// neighboring doubles (atanh(x) is never a double for a nonzero x, so they
/// differ), toward zero is the one of them nearer zero, and the nearest is one
/// of them. The function is odd, so the mode that rounds up for -x is the one
/// that rounds down for x, with the sign changed.
fn check_the_four_modes(x: f64) {
    let (down, upward) = (atanh_with::<Downward>(x), atanh_with::<Upward>(x));
    let (zero, nearest) = (atanh_with::<TowardZero>(x), atanh_with::<Nearest>(x));
    let (below, above) = if x > 0.0 {
        (down, upward)
    } else {
        (upward, down)
    };
    // `below` is the one nearer zero.
    assert_eq!(
        away(below).to_bits(),
        above.to_bits(),
        "atanh({x:e}): downward {down:e}, upward {upward:e}"
    );
    assert_eq!(zero.to_bits(), below.to_bits(), "atanh({x:e}): toward zero");
    assert!(
        nearest.to_bits() == below.to_bits() || nearest.to_bits() == above.to_bits(),
        "atanh({x:e}): nearest {nearest:e} between {below:e} and {above:e}"
    );
    assert_eq!(
        atanh_with::<Upward>(-x).to_bits(),
        (-atanh_with::<Downward>(x)).to_bits(),
        "atanh({x:e}): oddness"
    );
}

#[test]
fn the_four_modes_bracket_the_inverse_hyperbolic_tangent() {
    let mut rng = Rng(11);
    for _ in 0..300_000 {
        check_the_four_modes(large_argument(&mut rng));
        check_the_four_modes(small_argument(&mut rng));
    }
}

/// The accurate path of the C for `x` in the mode `R`, as `c_test` calls it.
fn accurate<R: Rounding>(x: f64) -> f64 {
    let Approx::Test(fast) = approximate(x) else {
        panic!("{x:e} is tiny or not a number in the domain");
    };
    fast.retry::<R>(x)
}

/// Where the fast path decides, the accurate path, which is a different
/// computation (double-double with the quadripartite tables, or the
/// polynomial in x^2), gives the same result in every directed mode; and both
/// are met.
fn the_fast_path_agrees_with_the_accurate_path<R: Rounding>(seed: u64) {
    let mut rng = Rng(seed);
    let (mut decided, mut asked) = (0, 0);
    for i in 0..300_000 {
        let x = if i % 2 == 0 {
            large_argument(&mut rng)
        } else {
            small_argument(&mut rng)
        };
        let Approx::Test(fast) = approximate(x) else {
            continue;
        };
        match decide_fast::<R>(fast.h, fast.l, fast.eps) {
            Some(r) => {
                decided += 1;
                assert_eq!(
                    r.to_bits(),
                    accurate::<R>(x).to_bits(),
                    "atanh({x:e}): the fast path and the accurate path differ"
                );
            }
            None => asked += 1,
        }
    }
    assert!(decided > 290_000, "{decided} {asked}");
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

/// Where the pair test declines (a few in a thousand: the C's `eps` is far
/// below the gap), the C's own test and the accurate path give the accurate
/// path's result in each directed mode, since the C's test only decides between
/// returning the fast result and the accurate one. Those arguments are found by
/// their number: the declined ones among a million and a half random arguments
/// of each branch, in each mode.
#[test]
fn the_c_test_agrees_with_the_accurate_path_where_the_pair_test_declines() {
    fn run<R: Rounding>(seed: u64) -> usize {
        let mut rng = Rng(seed);
        let mut declined = 0;
        for i in 0..1_500_000 {
            let x = if i % 2 == 0 {
                large_argument(&mut rng)
            } else {
                small_argument(&mut rng)
            };
            let Approx::Test(fast) = approximate(x) else {
                continue;
            };
            if decide_fast::<R>(fast.h, fast.l, fast.eps).is_none() {
                declined += 1;
                assert_eq!(
                    c_test::<R>(x, &fast).to_bits(),
                    accurate::<R>(x).to_bits(),
                    "atanh({x:e})"
                );
            }
        }
        declined
    }
    let declined = run::<Upward>(31) + run::<Downward>(32) + run::<TowardZero>(33);
    assert!(declined > 0);
}

/// The exceptional cases of the accurate path (`db` of the C): each entry is
/// `f + lo` with `lo` a power of two far below a half gap of `f`, so the sum
/// is `f` to nearest, and in a directed mode the double beyond `f` when the
/// mode rounds toward `lo`'s side; the entry is for |x|, and the result has
/// the sign of x. That closed form is independent of `round_sum`.
#[test]
fn the_exceptional_cases_are_rounded_in_each_mode() {
    for entry in DB.iter() {
        for sign in [1.0, -1.0] {
            let (x, f, lo) = (sign * entry[0], sign * entry[1], sign * entry[2]);
            // The exact value is f + lo, a hair beyond f on the side of lo.
            let upward = if lo > 0.0 { next_up(f) } else { f };
            let downward = if lo < 0.0 { -next_up(-f) } else { f };
            let toward_zero = if f > 0.0 { downward } else { upward };
            for (mode, expected) in [
                (atanh_with::<Nearest>(x), f),
                (atanh_with::<Upward>(x), upward),
                (atanh_with::<Downward>(x), downward),
                (atanh_with::<TowardZero>(x), toward_zero),
            ] {
                assert_eq!(mode.to_bits(), expected.to_bits(), "atanh({x:e})");
            }
        }
    }
}

/// `a * b` rounded in the mode, by the integer reference.
fn exact_product(a: f64, b: f64, mode: RoundingMode) -> f64 {
    let ((ma, qa), (mb, qb)) = (split(a), split(b));
    reference(ma * mb, qa + qb, mode)
}

/// `a + b` rounded in the mode, by the integer reference (the operands'
/// exponents are within the range that `i128` holds).
fn exact_sum(a: f64, b: f64, mode: RoundingMode) -> f64 {
    let ((ma, qa), (mb, qb)) = (split(a), split(b));
    let q = qa.min(qb);
    assert!(fits(&[(ma, qa), (mb, qb)], q));
    reference((ma << (qa - q)) + (mb << (qb - q)), q, mode)
}

/// The C's `eps` of the first branch is `x*(x4*0x1.dp-53 + 0x1p-103)`, three
/// operations rounded in the mode: against the integer reference, for the
/// arguments of the branch, of either sign.
fn the_first_eps_is_the_rounded_expression<R: Rounding>(seed: u64) {
    let mut rng = Rng(seed);
    for _ in 0..200_000 {
        let x = small_argument(&mut rng);
        let x2 = x * x;
        let x4 = x2 * x2;
        let product = exact_product(x4, b(0x3cad000000000000), R::MODE);
        let inner = exact_sum(product, b(0x3980000000000000), R::MODE);
        let want = exact_product(x, inner, R::MODE);
        let got = first_eps::<R>(x, x4);
        assert_eq!(got.to_bits(), want.to_bits(), "x {}", bits_of(x));
    }
}

#[test]
fn the_first_eps_is_the_rounded_expression_upward() {
    the_first_eps_is_the_rounded_expression::<Upward>(51);
}

#[test]
fn the_first_eps_is_the_rounded_expression_downward() {
    the_first_eps_is_the_rounded_expression::<Downward>(52);
}

#[test]
fn the_first_eps_is_the_rounded_expression_toward_zero() {
    the_first_eps_is_the_rounded_expression::<TowardZero>(53);
}

/// The C's `eps` of the second branch is `38e-24 + dx2*0x1p-49` (the product
/// exact), the sum rounded in the mode, for the `dx2` of the branch (a square,
/// below 2^-16).
fn the_second_eps_is_the_rounded_sum<R: Rounding>(seed: u64) {
    let mut rng = Rng(seed);
    for _ in 0..200_000 {
        let dx = f64::from_bits((0x3e0 + rng.next() % 0x1f) << 52 | (rng.next() & ((1 << 52) - 1)));
        let dx2 = dx * dx;
        let want = exact_sum(38e-24, dx2 * b(0x3ce0000000000000), R::MODE);
        let got = second_eps::<R>(dx2);
        assert_eq!(got.to_bits(), want.to_bits(), "dx2 {}", bits_of(dx2));
    }
}

#[test]
fn the_second_eps_is_the_rounded_sum_upward() {
    the_second_eps_is_the_rounded_sum::<Upward>(61);
}

#[test]
fn the_second_eps_is_the_rounded_sum_downward() {
    the_second_eps_is_the_rounded_sum::<Downward>(62);
}

#[test]
fn the_second_eps_is_the_rounded_sum_toward_zero() {
    the_second_eps_is_the_rounded_sum::<TowardZero>(63);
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
/// value, so the tests must decline (the rounding of the value is not
/// certain); further away, the value is strictly above or below `h`, and the
/// directed result is `h` or the double beside it. A negative `eps` gives the
/// same answers (the first branch's has the sign of x).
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
    the_decisions_on_a_synthetic_fast_path::<Upward>(decide_fast::<Upward>);
}

#[test]
fn the_pair_test_on_a_synthetic_fast_path_downward() {
    the_decisions_on_a_synthetic_fast_path::<Downward>(decide_fast::<Downward>);
}

#[test]
fn the_pair_test_on_a_synthetic_fast_path_toward_zero() {
    the_decisions_on_a_synthetic_fast_path::<TowardZero>(decide_fast::<TowardZero>);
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

/// The first branch's `eps` has the sign of x, and the pair test takes its
/// magnitude: the arguments of that branch are decided by it, all but a few in
/// a thousand, in every directed mode. A test that took `eps` as it is would
/// decline every negative argument and send it to the C's own test, with the
/// right result and a slower path.
#[test]
fn the_pair_test_decides_the_first_branch() {
    fn run<R: Rounding>(seed: u64) {
        let mut rng = Rng(seed);
        let (mut decided, mut total) = (0, 0);
        for _ in 0..100_000 {
            let x = small_argument(&mut rng);
            let Approx::Test(fast) = approximate(x) else {
                continue;
            };
            total += 1;
            decided += usize::from(decide_fast::<R>(fast.h, fast.l, fast.eps).is_some());
        }
        assert!(decided * 1000 > total * 990, "{decided} of {total} decided");
    }
    run::<Upward>(41);
    run::<Downward>(42);
    run::<TowardZero>(43);
}

/// The special values follow the NaN rule in every mode: a NaN argument is
/// quieted, an argument of magnitude above 1 (the infinities included) is
/// invalid and gives `DEFAULT_NAN`, +-1 are infinities, the zeros themselves.
fn special_values<R: Rounding>() {
    for bits in [
        0x7ff8_0000_0000_0000u64,
        0xfff8_0000_0000_0001,
        0x7ff4_0000_0000_0000,
        0xfff0_0000_0000_0001,
    ] {
        let x = f64::from_bits(bits);
        assert_eq!(
            atanh_with::<R>(x).to_bits(),
            quieted(x).to_bits(),
            "{bits:#x}"
        );
    }
    for bits in [
        0x3ff0_0000_0000_0001u64,
        0xbff0_0000_0000_0001,
        0x7fef_ffff_ffff_ffff,
        0xffef_ffff_ffff_ffff,
        0x7ff0_0000_0000_0000,
        0xfff0_0000_0000_0000,
    ] {
        let result = atanh_with::<R>(f64::from_bits(bits));
        assert_eq!(result.to_bits(), DEFAULT_NAN.to_bits(), "{bits:#x}");
    }
    assert_eq!(atanh_with::<R>(1.0), f64::INFINITY);
    assert_eq!(atanh_with::<R>(-1.0), f64::NEG_INFINITY);
    for x in [0.0, -0.0] {
        assert_eq!(atanh_with::<R>(x).to_bits(), x.to_bits());
    }
}

#[test]
fn the_special_values_in_every_mode() {
    special_values::<Nearest>();
    special_values::<Upward>();
    special_values::<Downward>();
    special_values::<TowardZero>();
}

/// The double just below 1: atanh is 18.714..., finite in every mode, with the sign.
#[test]
fn the_double_below_one_has_a_finite_result() {
    let x = f64::from_bits(0x3fef_ffff_ffff_ffff);
    for sign in [1.0, -1.0] {
        for result in [
            atanh_with::<Nearest>(sign * x),
            atanh_with::<Upward>(sign * x),
            atanh_with::<Downward>(sign * x),
            atanh_with::<TowardZero>(sign * x),
        ] {
            assert!((18.7..18.8).contains(&(sign * result)), "{result}");
        }
    }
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
            large_argument(&mut rng)
        } else {
            small_argument(&mut rng)
        };
        let Approx::Test(fast) = approximate(x) else {
            continue;
        };
        let lb = fast.h + (fast.l - fast.eps);
        let ub = fast.h + (fast.l + fast.eps);
        if lb == ub {
            agree += 1;
            assert_eq!(lb.to_bits(), atanh(x).to_bits(), "atanh({x:e})");
        }
    }
    assert!(agree > 290_000, "{agree}");
}

/// The double-double helpers of the accurate paths (`exact.rs`) round each of
/// their operations in the mode: against the same formulas evaluated with the
/// integer reference at each step, on operands where the modes differ at
/// almost every step. A helper with one plain operation fails.
fn the_helpers_round_each_operation<R: Rounding>(seed: u64) {
    use super::super::exact::{adddd, fasttwosub, horner, muldd_acc, mulddd, polydd};
    use crate::rounding::tests::{Rng as RefRng, dd_operand, xadd, xfma, xmul};
    let mode = R::MODE;
    let mut rng = RefRng(seed);
    let mut checked = 0;
    for _ in 0..50_000 {
        let ((xh, xl), (ch, cl)) = (dd_operand(&mut rng), dd_operand(&mut rng));
        let add_dd = || {
            let s = xadd(xh, ch, mode)?;
            let d = xadd(s, -xh, mode)?;
            let low = xadd(
                xadd(ch, -d, mode)?,
                xadd(xh, xadd(d, -s, mode)?, mode)?,
                mode,
            )?;
            Some((s, xadd(low, xadd(xl, cl, mode)?, mode)?))
        };
        // muldd_acc: the product, then fasttwosum
        let mul_acc = || {
            let ahhh = xmul(ch, xh, mode)?;
            let low = xadd(
                xfma(ch, xh, -ahhh, mode)?,
                xadd(xmul(cl, xh, mode)?, xmul(ch, xl, mode)?, mode)?,
                mode,
            )?;
            let s = xadd(ahhh, low, mode)?;
            let z = xadd(s, -ahhh, mode)?;
            Some((s, xadd(low, -z, mode)?))
        };
        let mul_d = || {
            let hh = xmul(xh, ch, mode)?;
            Some((
                hh,
                xadd(xfma(ch, xh, -hh, mode)?, xmul(xl, ch, mode)?, mode)?,
            ))
        };
        let two_sub = || {
            let s = xadd(xh, -ch, mode)?;
            let z = xadd(xh, -s, mode)?;
            Some((s, xadd(z, -ch, mode)?))
        };
        let poly = || {
            let p = xadd(cl, xmul(xh, ch, mode)?, mode)?;
            xadd(xl, xmul(xh, p, mode)?, mode)
        };
        // polydd with one coefficient: fasttwosum(c0, l) and the tail plus c1
        let poly_dd = || {
            let s = xadd(xl, ch, mode)?;
            let z = xadd(s, -xl, mode)?;
            let e = xadd(ch, -z, mode)?;
            Some((s, xadd(e, cl, mode)?))
        };
        if let Some((s, l)) = add_dd() {
            let got = adddd::<R>(xh, xl, ch, cl);
            assert_eq!(
                (got.0.to_bits(), got.1.to_bits()),
                (s.to_bits(), l.to_bits()),
                "adddd"
            );
            checked += 1;
        }
        if let Some((s, l)) = mul_acc() {
            let got = muldd_acc::<R>(xh, xl, ch, cl);
            assert_eq!(
                (got.0.to_bits(), got.1.to_bits()),
                (s.to_bits(), l.to_bits()),
                "muldd_acc"
            );
            checked += 1;
        }
        if let Some((s, l)) = mul_d() {
            let got = mulddd::<R>(xh, xl, ch);
            assert_eq!(
                (got.0.to_bits(), got.1.to_bits()),
                (s.to_bits(), l.to_bits()),
                "mulddd"
            );
            checked += 1;
        }
        if let Some((s, l)) = two_sub() {
            let got = fasttwosub::<R>(xh, ch);
            assert_eq!(
                (got.0.to_bits(), got.1.to_bits()),
                (s.to_bits(), l.to_bits()),
                "fasttwosub"
            );
            checked += 1;
        }
        if let Some(p) = poly() {
            assert_eq!(
                horner::<R>(xh, &[xl, cl, ch]).to_bits(),
                p.to_bits(),
                "horner"
            );
            checked += 1;
        }
        if let Some((s, l)) = poly_dd() {
            let got = polydd::<R>(xh, xl, &[[xl, cl]], ch);
            assert_eq!(
                (got.0.to_bits(), got.1.to_bits()),
                (s.to_bits(), l.to_bits()),
                "polydd"
            );
            checked += 1;
        }
    }
    assert!(checked > 200_000, "{checked}");
}

#[test]
fn the_helpers_round_each_operation_upward() {
    the_helpers_round_each_operation::<Upward>(81);
}

#[test]
fn the_helpers_round_each_operation_downward() {
    the_helpers_round_each_operation::<Downward>(82);
}

#[test]
fn the_helpers_round_each_operation_toward_zero() {
    the_helpers_round_each_operation::<TowardZero>(83);
}

/// `muldd_acc` of the C with the integer reference at each step, then
/// normalized by a `fasttwosum`.
fn reference_muldd_acc(
    mode: RoundingMode,
    (xh, xl): (f64, f64),
    (ch, cl): (f64, f64),
) -> Option<(f64, f64)> {
    use crate::rounding::tests::{xadd, xfma, xmul};
    let ahhh = xmul(ch, xh, mode)?;
    let low = xadd(
        xfma(ch, xh, -ahhh, mode)?,
        xadd(xmul(cl, xh, mode)?, xmul(ch, xl, mode)?, mode)?,
        mode,
    )?;
    let s = xadd(ahhh, low, mode)?;
    let z = xadd(s, -ahhh, mode)?;
    Some((s, xadd(low, -z, mode)?))
}

/// `fasttwosum` of the C with the integer reference at each step.
fn reference_fasttwosum(mode: RoundingMode, x: f64, y: f64) -> Option<(f64, f64)> {
    use crate::rounding::tests::xadd;
    let s = xadd(x, y, mode)?;
    let z = xadd(s, -x, mode)?;
    Some((s, xadd(y, -z, mode)?))
}

/// `polydd` of two coefficients (the loop runs once), against the integer
/// reference: a `fasttwosum` of the last coefficient and `l`, a product, and
/// a `fasttwosum` with the first coefficient.
fn the_polynomial_rounds_each_operation<R: Rounding>(seed: u64) {
    use super::super::exact::polydd;
    use crate::rounding::tests::{Rng as RefRng, dd_operand, xadd};
    let mode = R::MODE;
    let mut rng = RefRng(seed);
    let mut checked = 0;
    for _ in 0..50_000 {
        let (x, c1, c0) = (
            dd_operand(&mut rng),
            dd_operand(&mut rng),
            dd_operand(&mut rng),
        );
        let l = dd_operand(&mut rng).1;
        let reference = || {
            let (s, e) = reference_fasttwosum(mode, c1.0, l)?;
            let cl = xadd(e, c1.1, mode)?;
            let (mh, ml) = reference_muldd_acc(mode, x, (s, cl))?;
            let (t, tl) = reference_fasttwosum(mode, c0.0, mh)?;
            Some((t, xadd(ml, xadd(tl, c0.1, mode)?, mode)?))
        };
        if let Some((h, low)) = reference() {
            let got = polydd::<R>(x.0, x.1, &[[c0.0, c0.1], [c1.0, c1.1]], l);
            assert_eq!(
                (got.0.to_bits(), got.1.to_bits()),
                (h.to_bits(), low.to_bits()),
                "polydd"
            );
            checked += 1;
        }
    }
    assert!(checked > 5_000, "{checked}");
}

#[test]
fn the_polynomial_rounds_each_operation_upward() {
    the_polynomial_rounds_each_operation::<Upward>(91);
}

#[test]
fn the_polynomial_rounds_each_operation_downward() {
    the_polynomial_rounds_each_operation::<Downward>(92);
}

#[test]
fn the_polynomial_rounds_each_operation_toward_zero() {
    the_polynomial_rounds_each_operation::<TowardZero>(93);
}
