//! `erfc_with` in the directed modes against references that do not share its
//! code: closed forms of the three ranges the C decides before its fast path
//! (erfc near 1, near 2, below half the least subnormal), the other modes of
//! the same argument (the four results of one argument are the doubles around
//! erfc(x)), the accurate path against the fast path's decisions, the exact
//! rounding of the accurate path's double-double in the subnormal range, and
//! the tables of exceptions.

use super::*;
use crate::erfc::accurate::cr_erfc_accurate;
use crate::erfc::asympt_accurate::{asympt_value, finish};
use crate::erfc::tables_exceptions_asympt::EXCEPTIONS_ASYMPT;
use crate::erfc::tables_exceptions_negative::EXCEPTIONS_NEGATIVE;
use crate::erfc::tables_exceptions_positive::EXCEPTIONS_POSITIVE;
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

    /// A double of [0, 1).
    fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 * f64::from_bits(0x3ca0_0000_0000_0000)
    }
}

/// An argument of the fast path or of the accurate path alone: -5.86 < x <
/// 27.3 with the exponent at random (so that the tiny range and the large
/// arguments are well represented), either sign for |x| < 5.86.
fn any_argument(rng: &mut Rng) -> f64 {
    let exponent = 0x3b0 + rng.next() % (0x403 - 0x3b0 + 1);
    let bits = exponent << 52 | rng.next() & ((1 << 52) - 1);
    let x = f64::from_bits(bits);
    if x < 5.8 && rng.next() & 1 == 1 {
        -x
    } else {
        x.min(27.3)
    }
}

/// An argument spread evenly over [-5.8, 27.3].
fn spread_argument(rng: &mut Rng) -> f64 {
    -5.8 + rng.unit() * 33.1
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
/// neighboring doubles (erfc(x) is never a double for a finite x other than
/// 0, so they differ), toward zero is the downward one (erfc is positive),
/// and the nearest is one of them.
fn check_the_four_modes(x: f64) {
    let (down, upward) = (erfc_with::<Downward>(x), erfc_with::<Upward>(x));
    let (zero, nearest) = (erfc_with::<TowardZero>(x), erfc_with::<Nearest>(x));
    assert_eq!(
        up(down).to_bits(),
        upward.to_bits(),
        "erfc({x:e}): downward {down:e}, upward {upward:e}"
    );
    assert_eq!(zero.to_bits(), down.to_bits(), "erfc({x:e}): toward zero");
    assert!(
        nearest.to_bits() == down.to_bits() || nearest.to_bits() == upward.to_bits(),
        "erfc({x:e}): nearest {nearest:e} between {down:e} and {upward:e}"
    );
}

#[test]
fn the_four_modes_bracket_erfc_for_any_argument() {
    let mut rng = Rng(11);
    for _ in 0..300_000 {
        check_the_four_modes(any_argument(&mut rng));
    }
}

#[test]
fn the_four_modes_bracket_erfc_across_the_range() {
    let mut rng = Rng(13);
    for _ in 0..300_000 {
        check_the_four_modes(spread_argument(&mut rng));
    }
}

#[test]
fn the_four_modes_bracket_erfc_where_it_underflows() {
    let mut rng = Rng(17);
    // From the least argument whose erfc is subnormal, through the C's special
    // argument, to the cutoff beyond which the result is 0 or the least
    // subnormal.
    let (low, high) = (0x403a_0000_0000_0000u64, 0x403b_39dc_41e4_8bfdu64);
    for _ in 0..200_000 {
        check_the_four_modes(f64::from_bits(low + rng.next() % (high - low)));
    }
    for bits in 0x403a_8f7b_fbd1_5400u64..0x403a_8f7b_fbd1_5500 {
        check_the_four_modes(f64::from_bits(bits));
    }
    for bits in high - 20..high + 20 {
        check_the_four_modes(f64::from_bits(bits));
    }
}

/// The ranges the C decides before the fast path, from closed forms. erfc(x)
/// is above 1 by 1.128 |x| for a negative x and below it for a positive one,
/// by less than half a gap, so a mode rounds it to 1 or the double next to
/// it; near 2 (x <= -0x1.7744f8f74e94bp+2) erfc(x) is below 2 by less than a
/// quarter of a gap; beyond 0x1.b39dc41e48bfdp+4 it is positive and below
/// half the least subnormal.
fn the_decided_ranges_are_rounded_in_the_mode<R: Rounding>() {
    let mut rng = Rng(5);
    let below_two = 2.0 - f64::from_bits(0x3cb0_0000_0000_0000); // 2 - 2^-52
    let below_one = 1.0 - f64::from_bits(0x3ca0_0000_0000_0000); // 1 - 2^-53
    let above_one = 1.0 + f64::from_bits(0x3cb0_0000_0000_0000); // 1 + 2^-52
    let down_like = matches!(R::MODE, RoundingMode::Downward | RoundingMode::TowardZero);
    for _ in 0..2000 {
        // near 1, positive and negative: the last tiny arguments and below
        let mag = f64::from_bits(rng.next() % 0x3c8c_5bf8_91b4_ef6b);
        let near_positive = mag;
        assert_eq!(
            erfc_with::<R>(near_positive).to_bits(),
            if down_like && near_positive != 0.0 {
                below_one
            } else {
                1.0
            }
            .to_bits(),
            "erfc({near_positive:e})"
        );
        let near_negative = -f64::from_bits(rng.next() % 0x3c9c_5bf8_91b4_ef6b);
        assert_eq!(
            erfc_with::<R>(near_negative).to_bits(),
            if R::MODE == RoundingMode::Upward && near_negative != 0.0 {
                above_one
            } else {
                1.0
            }
            .to_bits(),
            "erfc({near_negative:e})"
        );
        // near 2
        let large_negative = -f64::from_bits(
            0x4017_744f_8f74_e94b + rng.next() % (0x7fef_ffff_ffff_ffff - 0x4017_744f_8f74_e94b),
        );
        assert_eq!(
            erfc_with::<R>(large_negative).to_bits(),
            if down_like { below_two } else { 2.0 }.to_bits(),
            "erfc({large_negative:e})"
        );
        // near 0
        let large = f64::from_bits(
            0x403b_39dc_41e4_8bfd + rng.next() % (0x7fef_ffff_ffff_ffff - 0x403b_39dc_41e4_8bfd),
        );
        assert_eq!(
            erfc_with::<R>(large).to_bits(),
            if R::MODE == RoundingMode::Upward {
                f64::from_bits(1)
            } else {
                0.0
            }
            .to_bits(),
            "erfc({large:e})"
        );
    }
    for x in [0.0, -0.0] {
        assert_eq!(erfc_with::<R>(x).to_bits(), 1.0f64.to_bits());
    }
    assert_eq!(erfc_with::<R>(f64::INFINITY).to_bits(), 0.0f64.to_bits());
    assert_eq!(
        erfc_with::<R>(f64::NEG_INFINITY).to_bits(),
        2.0f64.to_bits()
    );
    // the edges of the ranges
    for (x, want) in [
        (
            f64::from_bits(0x3c8c_5bf8_91b4_ef6a),
            if down_like { below_one } else { 1.0 },
        ),
        (
            -f64::from_bits(0x3c9c_5bf8_91b4_ef6a),
            if R::MODE == RoundingMode::Upward {
                above_one
            } else {
                1.0
            },
        ),
    ] {
        assert_eq!(erfc_with::<R>(x).to_bits(), want.to_bits(), "erfc({x:e})");
    }
}

#[test]
fn the_decided_ranges_nearest() {
    the_decided_ranges_are_rounded_in_the_mode::<Nearest>();
}

#[test]
fn the_decided_ranges_upward() {
    the_decided_ranges_are_rounded_in_the_mode::<Upward>();
}

#[test]
fn the_decided_ranges_downward() {
    the_decided_ranges_are_rounded_in_the_mode::<Downward>();
}

#[test]
fn the_decided_ranges_toward_zero() {
    the_decided_ranges_are_rounded_in_the_mode::<TowardZero>();
}

/// Where the fast path decides, the accurate path, which is another
/// evaluation, gives the same result, in every directed mode; and both
/// paths are met (the fast one answers most arguments, the accurate path is
/// asked about the rest, as in the C where the rounding test fails).
fn the_fast_path_agrees_with_the_accurate_path<R: Rounding>(seed: u64, spread: bool) {
    let mut rng = Rng(seed);
    let (mut decided, mut asked) = (0, 0);
    for _ in 0..200_000 {
        let x = if spread {
            spread_argument(&mut rng)
        } else {
            any_argument(&mut rng)
        };
        // The ranges the C decides before the fast path.
        if x <= f64::from_bits(0xc017_744f_8f74_e94b)
            || x.abs() <= f64::from_bits(0x3c9c_5bf8_91b4_ef6a)
            || x >= f64::from_bits(0x403b_39dc_41e4_8bfd)
        {
            continue;
        }
        let (h, l, err) = cr_erfc_fast(x);
        match decide::<R>(h, l, err) {
            Some(r) => {
                decided += 1;
                assert_eq!(
                    r.to_bits(),
                    cr_erfc_accurate::<R>(x).to_bits(),
                    "erfc({x:e}): the fast path and the accurate path differ"
                );
                assert_eq!(r.to_bits(), erfc_with::<R>(x).to_bits(), "erfc({x:e})");
            }
            None => {
                asked += 1;
                assert_eq!(
                    erfc_with::<R>(x).to_bits(),
                    cr_erfc_accurate::<R>(x).to_bits(),
                    "erfc({x:e})"
                );
            }
        }
    }
    assert!(decided > 100_000 && asked > 0, "{decided} {asked}");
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

/// `m * 2^e` (positive, `m` below 2^126) rounded to a double in the mode:
/// the exact rounding that the subnormal range's two-step rounding must equal.
fn round_integer<R: Rounding>(m: u128, e: i64) -> f64 {
    let top = 127 - i64::from(m.leading_zeros()) + e;
    let unit = (top - 52).max(-1074);
    let shift = unit - e;
    let (mut q, remainder, half) = if shift <= 0 {
        ((m << -shift) as u64, 0, 1)
    } else if shift >= 128 {
        (0, m, u128::MAX)
    } else {
        (
            (m >> shift) as u64,
            m & ((1u128 << shift) - 1),
            1u128 << (shift - 1),
        )
    };
    let goes_up = match R::MODE {
        RoundingMode::Nearest => remainder > half || (remainder == half && q & 1 == 1),
        RoundingMode::Upward => remainder != 0,
        RoundingMode::Downward | RoundingMode::TowardZero => false,
    };
    q += u64::from(goes_up);
    // q * 2^unit is exact (q is at most 2^53), a power of two or a subnormal
    // unit: build 2^unit from its bits.
    let unit_value = if unit >= -1022 {
        f64::from_bits(((unit + 1023) as u64) << 52)
    } else {
        f64::from_bits(1 << (unit + 1074))
    };
    q as f64 * unit_value
}

/// `h + l` (h positive normal, l any sign, |l| below h) as `(m, e, ok)`:
/// `m * 2^e` equal to it, or when `l` is far below `h`'s last place, within
/// a half unit of the last bit of `m` (a sticky bit that moves it to the
/// right side of the exact value).
fn exact_sum(h: f64, l: f64) -> (u128, i64) {
    let parts = |v: f64| {
        let bits = v.abs().to_bits();
        let field = (bits >> 52) as i64;
        if field == 0 {
            (u128::from(bits & ((1 << 52) - 1)), -1074)
        } else {
            (u128::from(bits & ((1 << 52) - 1) | 1 << 52), field - 1075)
        }
    };
    let (mh, eh) = parts(h);
    if l == 0.0 {
        return (mh << 1, eh - 1);
    }
    let (ml, el) = parts(l);
    // Align at eh - 70 (h shifted up 70 bits), dropping the bits of l below
    // that into a sticky half unit.
    let e = eh - 70;
    let shift = el - e; // l's lowest bit relative to the unit; may be negative
    let (aligned, sticky) = if shift >= 0 {
        (ml << shift, false)
    } else {
        (ml >> -shift, ml & ((1u128 << -shift) - 1) != 0)
    };
    let base = mh << 70;
    // In half units: twice the value, plus or minus one for the sticky bit.
    let twice = |a: u128| a << 1;
    if l > 0.0 {
        (twice(base + aligned) + u128::from(sticky), e - 1)
    } else {
        (twice(base - aligned) - u128::from(sticky), e - 1)
    }
}

/// The accurate path's result for the large arguments is `ldexp(h + l, e)` in
/// the mode with a correction for the subnormal range (the C's "special
/// rounding"): two roundings and a correction, which must equal the exact
/// rounding of `(h + l) 2^e`, in every mode, where the result is subnormal
/// (and next to it).
fn the_subnormal_rounding_is_exact<R: Rounding>(seed: u64) {
    let mut rng = Rng(seed);
    let (low, high) = (0x4039_0000_0000_0000u64, 0x403b_39dc_41e4_8bfdu64);
    let mut subnormal = 0;
    for i in 0..60_000 {
        let bits = if i % 3 == 0 {
            // around the C's special argument and the edge of the range
            0x403a_8f7b_fbd1_5495 - 300 + rng.next() % 600
        } else {
            low + rng.next() % (high - low)
        };
        let x = f64::from_bits(bits);
        if EXCEPTIONS_ASYMPT.iter().any(|row| row[0] == x)
            || x == f64::from_bits(0x403a_8f7b_fbd1_5495)
        {
            continue;
        }
        let (h, l, e) = asympt_value::<R>(x);
        let (m, exponent) = exact_sum(h, l);
        let want = round_integer::<R>(m, exponent + i64::from(e));
        let got = finish::<R>(h, l, e);
        assert_eq!(
            got.to_bits(),
            want.to_bits(),
            "erfc({x:e}): {got:e} against the exact rounding {want:e}"
        );
        assert_eq!(erfc_with::<R>(x).to_bits(), want.to_bits(), "erfc({x:e})");
        subnormal += u32::from(want < f64::from_bits(0x0010_0000_0000_0000));
    }
    assert!(subnormal > 5000, "{subnormal}");
}

#[test]
fn the_subnormal_rounding_is_exact_upward() {
    the_subnormal_rounding_is_exact::<Upward>(31);
}

#[test]
fn the_subnormal_rounding_is_exact_downward() {
    the_subnormal_rounding_is_exact::<Downward>(32);
}

#[test]
fn the_subnormal_rounding_is_exact_toward_zero() {
    the_subnormal_rounding_is_exact::<TowardZero>(33);
}

#[test]
fn the_subnormal_rounding_is_exact_nearest() {
    the_subnormal_rounding_is_exact::<Nearest>(34);
}

/// The one row of the tables of exceptions whose `l` is on the wrong side of
/// `h`: erfc(x) is `h` plus just under half a gap (MPFR, 1000 bits,
/// `mpfr-erfc-exceptions.c`), and `l` is minus that, which also gives `h` to
/// nearest. The other 67 rows have the side of `l` for the exact value (the
/// ones near a double by a tail below 2^-100, the ones near a midpoint by
/// the half gap that the nearest sum needs). A directed mode must follow the
/// exact value, so for this row the accurate path alone (`cr_erfc_accurate`)
/// would be wrong upward and downward; `erfc_with` is not, because the
/// fast path decides it (the value is half a gap from a double) and the
/// table is not consulted.
const WRONG_SIDE_ARGUMENT: f64 = f64::from_bits(0xbdab_71f3_a106_91d9); // -0x1.b71f3a10691d9p-37

/// The tables of exceptions give `h` and `l` with the exact value strictly
/// between `h` and the double on the side of `l` (|l| less than the gap
/// there), for every row but `WRONG_SIDE_ARGUMENT`'s: upward the double
/// above if the value is above `h`, else `h`; downward the double below if it
/// is below `h`, else `h`; toward zero the downward one (erfc is positive);
/// nearest `h + l` (the C's own sum). The arguments of the three tables,
/// each reached by `erfc_with`.
#[test]
fn the_exceptions_are_rounded_in_each_mode() {
    let mut rows: Vec<[f64; 3]> = EXCEPTIONS_NEGATIVE.to_vec();
    rows.extend(EXCEPTIONS_POSITIVE);
    rows.extend(EXCEPTIONS_ASYMPT);
    let mut wrong_side = 0;
    for [x, h, l] in rows {
        let exact_above = if x == WRONG_SIDE_ARGUMENT {
            wrong_side += 1;
            l < 0.0
        } else {
            l > 0.0
        };
        let (below, above) = if !exact_above {
            (f64::from_bits(h.to_bits() - 1), h)
        } else {
            (h, up(h))
        };
        assert!(l != 0.0 && l.abs() < above - below, "{x:e}");
        assert_eq!(
            erfc_with::<Upward>(x).to_bits(),
            above.to_bits(),
            "{x:e} upward"
        );
        assert_eq!(
            erfc_with::<Downward>(x).to_bits(),
            below.to_bits(),
            "{x:e} downward"
        );
        assert_eq!(
            erfc_with::<TowardZero>(x).to_bits(),
            below.to_bits(),
            "{x:e} toward zero"
        );
        assert_eq!(
            erfc_with::<Nearest>(x).to_bits(),
            (h + l).to_bits(),
            "{x:e} nearest"
        );
    }
    assert_eq!(wrong_side, 1);
}

/// The argument whose result is subnormal and cannot be put in the table
/// (0x1.a8f7bfbd15495p+4): the C computes `fma(2^-1074, -0.25, 0x1.99ef5883f656cp-1024)`
/// in the mode, a quarter of the least subnormal below that double.
#[test]
fn the_special_subnormal_argument_is_rounded_in_each_mode() {
    let x = f64::from_bits(0x403a_8f7b_fbd1_5495);
    let h = f64::from_bits(0x0006_67bd_620f_d95b);
    assert_eq!(erfc_with::<Nearest>(x).to_bits(), h.to_bits());
    assert_eq!(erfc_with::<Upward>(x).to_bits(), h.to_bits());
    assert_eq!(erfc_with::<Downward>(x).to_bits(), h.to_bits() - 1);
    assert_eq!(erfc_with::<TowardZero>(x).to_bits(), h.to_bits() - 1);
}

/// A NaN gives its quieted self (the NaN rule of `src/nan.rs`), in every mode.
#[test]
fn nans_follow_the_rule() {
    fn check<R: Rounding>() {
        for bits in [
            0x7ff8_0000_0000_0000u64,
            0x7ff4_0000_0000_0001,
            0xfff8_0000_0000_0123,
            0xfff0_0000_0000_0001,
        ] {
            let x = f64::from_bits(bits);
            assert_eq!(erfc_with::<R>(x).to_bits(), quieted(x).to_bits());
        }
    }
    check::<Nearest>();
    check::<Upward>();
    check::<Downward>();
    check::<TowardZero>();
}

/// A hard case of the directed modes that the accurate path in
/// round-to-nearest arithmetic misses. For x = 0x1.7e7a3b51e09b1p+0, erfc(x)
/// is 0x1.1b83529555987p-5 plus 9.9e-16 of a gap (2^-50 of a gap, MPFR with
/// 1000 bits, `mpfr-erfc-point.c`), so upward gives the double above and the
/// other modes that one. The accurate path's own error (the cancellation in
/// 1 - erf(x) leaves it about 2^-100 relative) is larger than the distance:
/// computed in round-to-nearest arithmetic its sum lands below the double,
/// and only the C's directed arithmetic (each operation of `cr_erf_accurate`
/// rounded in the mode) puts it on the right side. The oracle found this
/// argument among CORE-MATH's worst cases; no table of exceptions has it.
#[test]
fn the_accurate_path_in_the_arithmetic_of_the_mode_rounds_a_hard_case_as_the_c_does() {
    let x = f64::from_bits(0x3ff7_e7a3_b51e_09b1);
    let double = 0x3fa1_b835_2955_5987u64;
    assert_eq!(cr_erfc_accurate::<Upward>(x).to_bits(), double + 1);
    assert_eq!(erfc_with::<Upward>(x).to_bits(), double + 1);
    for result in [
        cr_erfc_accurate::<Downward>(x),
        cr_erfc_accurate::<TowardZero>(x),
        cr_erfc_accurate::<Nearest>(x),
        erfc_with::<Downward>(x),
        erfc_with::<TowardZero>(x),
        erfc_with::<Nearest>(x),
    ] {
        assert_eq!(result.to_bits(), double);
    }
}
