//! `asinh_with` in the directed modes against references that do not share its
//! code: the closed form of the tiny range, the four modes of one argument
//! (the results around asinh(x)) and the oddness of the function, the
//! accurate paths against the fast path's decisions, the exceptional cases'
//! sums against their closed form, and the special values.

use super::super::refine_tables::DB;
use super::*;
use crate::nan::DEFAULT_NAN;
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

/// The first argument that is not tiny: 0x1.7137449123ef7p-26.
const FIRST_NOT_TINY: u64 = 0x3e57_1374_4912_3ef7;

/// An argument that is not tiny and not infinite, of any exponent and either
/// sign.
fn any_argument(rng: &mut Rng) -> f64 {
    let exponent = 0x3e5 + rng.next() % (0x7fe - 0x3e5 + 1);
    let bits = exponent << 52 | rng.next() & ((1 << 52) - 1) | (rng.next() & 1) << 63;
    let x = f64::from_bits(bits);
    if x.abs().to_bits() < FIRST_NOT_TINY {
        f64::from_bits(bits | 0x3f0 << 52)
    } else {
        x
    }
}

/// An argument of the first branch, 0x1.7137449123ef7p-26 <= |x| < 0x1.bp-4,
/// of either sign.
fn small_argument(rng: &mut Rng) -> f64 {
    let magnitude = FIRST_NOT_TINY + rng.next() % (0x3fbb_0000_0000_0000 - FIRST_NOT_TINY);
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

/// For 0 < |x| < 0x1.7137449123ef7p-26, asinh(x) = x - x^3/6 + ... is below x
/// in magnitude (|x|^3/6 > 0) and above the double before x toward zero by
/// more than the least subnormal can resolve (x^3/6 is below half a gap, down
/// to a subnormal x where it is below the least subnormal, and still not
/// zero). So the mode that rounds the magnitude down (toward zero; downward
/// for x > 0; upward for x < 0) gives the double before x toward zero, and the
/// others give x. This is the closed form the C's `fma(-2^-60, x, x)` rounds
/// to, written down independently of `round_fma`. For a zero asinh is the
/// zero itself.
fn tiny_inverse_sine<R: Rounding>(x: f64) -> f64 {
    if x == 0.0 {
        return x;
    }
    let magnitude_down = match R::MODE {
        RoundingMode::Nearest => false,
        RoundingMode::TowardZero => true,
        RoundingMode::Upward => x < 0.0,
        RoundingMode::Downward => x > 0.0,
    };
    if magnitude_down { toward(x) } else { x }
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
            asinh_with::<R>(x).to_bits(),
            tiny_inverse_sine::<R>(x).to_bits(),
            "asinh({x:e})"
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
/// neighboring doubles (asinh(x) is never a double for a nonzero x, so they
/// differ), toward zero is the one of them nearer zero, and the nearest is one
/// of them. The function is odd, so the mode that rounds up for -x is the one
/// that rounds down for x, with the sign changed.
fn check_the_four_modes(x: f64) {
    let (down, upward) = (asinh_with::<Downward>(x), asinh_with::<Upward>(x));
    let (zero, nearest) = (asinh_with::<TowardZero>(x), asinh_with::<Nearest>(x));
    let (below, above) = if x > 0.0 {
        (down, upward)
    } else {
        (upward, down)
    };
    // `below` is the one nearer zero.
    assert_eq!(
        away(below).to_bits(),
        above.to_bits(),
        "asinh({x:e}): downward {down:e}, upward {upward:e}"
    );
    assert_eq!(zero.to_bits(), below.to_bits(), "asinh({x:e}): toward zero");
    assert!(
        nearest.to_bits() == below.to_bits() || nearest.to_bits() == above.to_bits(),
        "asinh({x:e}): nearest {nearest:e} between {below:e} and {above:e}"
    );
    assert_eq!(
        asinh_with::<Upward>(-x).to_bits(),
        (-asinh_with::<Downward>(x)).to_bits(),
        "asinh({x:e}): oddness"
    );
}

#[test]
fn the_four_modes_bracket_the_inverse_hyperbolic_sine() {
    let mut rng = Rng(11);
    for _ in 0..300_000 {
        check_the_four_modes(any_argument(&mut rng));
        check_the_four_modes(small_argument(&mut rng));
    }
}

/// The accurate path of the C for `x` in the mode `R`, as `c_test` calls it.
fn accurate<R: Rounding>(x: f64) -> f64 {
    let Approx::Test(fast) = approximate(x) else {
        panic!("{x:e} is tiny or not finite");
    };
    let lb = fast.h + (fast.l - fast.eps);
    fast.retry::<R>(x, lb)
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
            any_argument(&mut rng)
        } else {
            small_argument(&mut rng)
        };
        let Approx::Test(fast) = approximate(x) else {
            continue;
        };
        match decide::<R>(fast.h, fast.l, fast.eps) {
            Some(r) => {
                decided += 1;
                assert_eq!(
                    r.to_bits(),
                    accurate::<R>(x).to_bits(),
                    "asinh({x:e}): the fast path and the accurate path differ"
                );
            }
            None => asked += 1,
        }
    }
    assert!(decided > 250_000 && asked > 0, "{decided} {asked}");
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
/// `round_pair_scaled` declines: the same as the accurate path alone, in each
/// directed mode, since the C's test only decides between returning the fast
/// result and the accurate one.
#[test]
fn the_c_test_agrees_with_the_accurate_path_where_the_pair_test_declines() {
    fn run<R: Rounding>(seed: u64) {
        let mut rng = Rng(seed);
        let mut declined = 0;
        for i in 0..300_000 {
            let x = if i % 2 == 0 {
                any_argument(&mut rng)
            } else {
                small_argument(&mut rng)
            };
            let Approx::Test(fast) = approximate(x) else {
                continue;
            };
            if decide::<R>(fast.h, fast.l, fast.eps).is_none() {
                declined += 1;
                assert_eq!(
                    c_test::<R>(x, &fast).to_bits(),
                    accurate::<R>(x).to_bits(),
                    "asinh({x:e})"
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
                (asinh_with::<Nearest>(x), f),
                (asinh_with::<Upward>(x), upward),
                (asinh_with::<Downward>(x), downward),
                (asinh_with::<TowardZero>(x), toward_zero),
            ] {
                assert_eq!(mode.to_bits(), expected.to_bits(), "asinh({x:e})");
            }
        }
    }
}

/// The first branch's `eps` has the sign of x, and the pair test takes its
/// magnitude: the arguments of that branch are decided by it, all but a few
/// in a hundred, in every directed mode. A test that took `eps` as it is would
/// decline every negative argument and send it to the C's own test, with the
/// right result and a slower path.
#[test]
fn the_pair_test_decides_the_first_branch() {
    fn run<R: Rounding>(seed: u64) {
        let mut rng = Rng(seed);
        let (mut decided, mut total, mut negative) = (0, 0, 0);
        for _ in 0..100_000 {
            let x = small_argument(&mut rng);
            let Approx::Test(fast) = approximate(x) else {
                continue;
            };
            total += 1;
            negative += usize::from(fast.eps < 0.0);
            decided += usize::from(decide::<R>(fast.h, fast.l, fast.eps).is_some());
        }
        assert!(
            negative > total / 3,
            "eps is negative for {negative} of {total}"
        );
        assert!(decided * 100 > total * 90, "{decided} of {total} decided");
    }
    run::<Upward>(41);
    run::<Downward>(42);
    run::<TowardZero>(43);
}

/// The special values follow the NaN rule in every mode: a NaN argument is
/// quieted, the infinities and the zeros are themselves.
fn special_values<R: Rounding>() {
    for bits in [
        0x7ff8_0000_0000_0000u64,
        0xfff8_0000_0000_0001,
        0x7ff4_0000_0000_0000,
        0xfff0_0000_0000_0001,
    ] {
        let x = f64::from_bits(bits);
        assert_eq!(
            asinh_with::<R>(x).to_bits(),
            quieted(x).to_bits(),
            "{bits:#x}"
        );
        assert_ne!(asinh_with::<R>(x).to_bits(), DEFAULT_NAN.to_bits() + 1);
    }
    for x in [f64::INFINITY, f64::NEG_INFINITY, 0.0, -0.0] {
        assert_eq!(asinh_with::<R>(x).to_bits(), x.to_bits());
    }
}

#[test]
fn the_special_values_in_every_mode() {
    special_values::<Nearest>();
    special_values::<Upward>();
    special_values::<Downward>();
    special_values::<TowardZero>();
}

/// The largest double: asinh is 710.47..., finite in every mode, with the sign.
#[test]
fn the_largest_double_has_a_finite_result() {
    for sign in [1.0, -1.0] {
        for result in [
            asinh_with::<Nearest>(sign * f64::MAX),
            asinh_with::<Upward>(sign * f64::MAX),
            asinh_with::<Downward>(sign * f64::MAX),
            asinh_with::<TowardZero>(sign * f64::MAX),
        ] {
            assert!((710.4..710.5).contains(&(sign * result)), "{result}");
        }
    }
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

/// The C's `eps` of the first branch is `0x1.79p-53 * (x2h * x)` rounded in
/// the mode: against the integer reference, for the arguments of the branch,
/// of either sign.
fn the_first_eps_is_the_rounded_product<R: Rounding>(seed: u64) {
    let mut rng = Rng(seed);
    for _ in 0..200_000 {
        let x = small_argument(&mut rng);
        let x2h = x * x;
        let x3h = x2h * x;
        let ((ma, qa), (mb, qb)) = (split(f64::from_bits(0x3ca7_9000_0000_0000)), split(x3h));
        let want = reference(ma * mb, qa + qb, R::MODE);
        let got = first_eps::<R>(x2h, x);
        assert_eq!(got.to_bits(), want.to_bits(), "x {}", bits_of(x));
    }
}

#[test]
fn the_first_eps_is_the_rounded_product_upward() {
    the_first_eps_is_the_rounded_product::<Upward>(51);
}

#[test]
fn the_first_eps_is_the_rounded_product_downward() {
    the_first_eps_is_the_rounded_product::<Downward>(52);
}

#[test]
fn the_first_eps_is_the_rounded_product_toward_zero() {
    the_first_eps_is_the_rounded_product::<TowardZero>(53);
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
            small_argument(&mut rng)
        };
        let Approx::Test(fast) = approximate(x) else {
            continue;
        };
        let lb = fast.h + (fast.l - fast.eps);
        let ub = fast.h + (fast.l + fast.eps);
        if lb == ub {
            agree += 1;
            assert_eq!(lb.to_bits(), asinh(x).to_bits(), "asinh({x:e})");
        }
    }
    assert!(agree > 250_000, "{agree}");
}

/// The double-double helpers of the accurate paths (`exact.rs`) round each of
/// their operations in the mode: against the same formulas evaluated with the
/// integer reference at each step, on operands where the modes differ at
/// almost every step. A helper with one plain operation fails.
fn the_helpers_round_each_operation<R: Rounding>(seed: u64) {
    use super::super::exact::{adddd, horner, muldd_acc, mulddd, polydd};
    use crate::rounding::tests::{Rng as RefRng, dd_operand, xadd, xfma, xmul};
    let mode = R::MODE;
    let mut rng = RefRng(seed);
    let mut checked = 0;
    for _ in 0..50_000 {
        let ((xh, xl), (ch, cl)) = (dd_operand(&mut rng), dd_operand(&mut rng));
        // adddd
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
        // muldd_acc: the product, normalized by the C's two lines
        let mul_acc = || {
            let ahhh = xmul(ch, xh, mode)?;
            let ahhl = xadd(
                xfma(ch, xh, -ahhh, mode)?,
                xadd(xmul(cl, xh, mode)?, xmul(ch, xl, mode)?, mode)?,
                mode,
            )?;
            let c = xadd(ahhh, ahhl, mode)?;
            Some((c, xadd(xadd(ahhh, -c, mode)?, ahhl, mode)?))
        };
        let mul_d = || {
            let ahhh = xmul(ch, xh, mode)?;
            let ahhl = xadd(xfma(ch, xh, -ahhh, mode)?, xmul(ch, xl, mode)?, mode)?;
            let c = xadd(ahhh, ahhl, mode)?;
            Some((c, xadd(xadd(ahhh, -c, mode)?, ahhl, mode)?))
        };
        let poly = || {
            let p = xadd(cl, xmul(xh, ch, mode)?, mode)?;
            xadd(xl, xmul(xh, p, mode)?, mode)
        };
        // polydd with one coefficient: ch = c0 + l, cl = ((c0 - ch) + l) + c1
        let poly_dd = || {
            let c = [xl, cl];
            let top = xadd(c[0], ch, mode)?;
            let tail = xadd(xadd(xadd(c[0], -top, mode)?, ch, mode)?, c[1], mode)?;
            Some((top, tail))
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
        if let Some(p) = poly() {
            assert_eq!(
                horner::<R>(xh, &[xl, cl, ch]).to_bits(),
                p.to_bits(),
                "horner"
            );
            checked += 1;
        }
        if let Some((top, tail)) = poly_dd() {
            let got = polydd::<R>(xh, xl, &[[xl, cl]], ch);
            assert_eq!(
                (got.0.to_bits(), got.1.to_bits()),
                (top.to_bits(), tail.to_bits()),
                "polydd"
            );
            checked += 1;
        }
    }
    assert!(checked > 100_000, "{checked}");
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

/// asinh's `muldd_acc` with the integer reference at each step.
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
    let c = xadd(ahhh, low, mode)?;
    Some((c, xadd(xadd(ahhh, -c, mode)?, low, mode)?))
}

/// `polydd` of two coefficients (the loop runs once), against the integer
/// reference: the sums of the last coefficient and `l`, a product, and
/// the sums with the first coefficient.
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
            let top = xadd(c1.0, l, mode)?;
            let cl = xadd(xadd(xadd(c1.0, -top, mode)?, l, mode)?, c1.1, mode)?;
            let (mh, ml) = reference_muldd_acc(mode, x, (top, cl))?;
            let t = xadd(mh, c0.0, mode)?;
            let tl = xadd(xadd(c0.0, -t, mode)?, mh, mode)?;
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
