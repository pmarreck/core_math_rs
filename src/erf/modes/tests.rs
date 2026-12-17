//! `erf_with` in the directed modes against references that do not share its
//! code: the tiny range rounded from 2/sqrt(pi) in integers, the other modes
//! of the same argument (the four results of one argument are the doubles
//! around erf(x)), the accurate path against the fast path's decisions, the
//! fast path's error bound against the accurate path, the saturation to +-1,
//! and the tables of exceptions.

use super::*;
use crate::erf::tables_exceptions::EXCEPTIONS as TINY_EXCEPTIONS;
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

    fn sign(&mut self) -> u64 {
        (self.next() & 1) << 63
    }
}

/// The bits of 2^-61, the first argument of the fast path.
const FIRST_FAST: u64 = 0x3c20_0000_0000_0000;
/// The bits of 0x1.7afb48dc96626p+2, the last argument that is not saturated.
const CUTOFF: u64 = 0x4017_afb4_8dc9_6626;

/// An argument of the fast path: 2^-61 <= |x| <= the cutoff, any exponent.
fn any_argument(rng: &mut Rng) -> f64 {
    let exponent = 0x3c2 + rng.next() % (0x401 - 0x3c2 + 1);
    let bits = exponent << 52 | rng.next() & ((1 << 52) - 1) | rng.sign();
    let x = f64::from_bits(bits);
    if x.abs().to_bits() > CUTOFF {
        f64::from_bits(CUTOFF - rng.next() % 1000) * x.signum()
    } else {
        x
    }
}

/// An argument spread evenly over [-5.92, 5.92], where erf(x) climbs to +-1
/// (the polynomial pieces of the fast path are each 1/16 wide).
fn spread_argument(rng: &mut Rng) -> f64 {
    let x = rng.unit() * f64::from_bits(CUTOFF);
    if rng.sign() == 0 { x } else { -x }
}

/// 2/sqrt(pi) as a 128-bit fraction: floor(2/sqrt(pi) * 2^127), computed with
/// MPFR (`mpfr-two-over-sqrt-pi.c` of the work that added `erf_with`).
const TWO_OVER_SQRT_PI: (u64, u64) = (0x906e_ba82_14db_688d, 0x71d4_8a7f_6bfe_c344);

/// 2^k as a double, for -1074 <= k <= 1023.
fn pow2(k: i32) -> f64 {
    if k >= -1022 {
        f64::from_bits(((k + 1023) as u64) << 52)
    } else {
        f64::from_bits(1 << (k + 1074))
    }
}

/// The result of the mode `R` for `x * 2/sqrt(pi) * (1 - e)`, with e a
/// relative error between 0 and 2^-123 (erf(x) of a tiny x is that: erf(x) =
/// 2/sqrt(pi) x (1 - x^2/3 + ...), and x^2 < 2^-122), from the exact integer
/// product of the 53-bit significand of x and the 128-bit constant; `None`
/// where that is within 2^-60 of a unit of a rounding boundary (the constant
/// is truncated, and the relative error e is not known beyond its bound), which
/// no argument of the tests is.
///
/// This shares nothing with the C's operations that `erf_tiny` follows: one
/// product in integers, one rounding.
fn tiny_reference<R: Rounding>(x: f64) -> Option<f64> {
    let negative = x.is_sign_negative();
    let bits = x.abs().to_bits();
    let (exponent, fraction) = (bits >> 52, bits & ((1 << 52) - 1));
    let (m, e) = if exponent == 0 {
        (fraction, -1074)
    } else {
        (fraction | 1 << 52, exponent as i32 - 1075)
    };
    // The product m * C is P = high * 2^128 + low, over 2^127.
    let (c_high, c_low) = TWO_OVER_SQRT_PI;
    let t0 = u128::from(m) * u128::from(c_low);
    let t1 = u128::from(m) * u128::from(c_high);
    let (low, carry) = (t1 << 64).overflowing_add(t0);
    let high = (t1 >> 64) + u128::from(carry);
    let q = (high << 1) | (low >> 127);
    let r = low & ((1 << 127) - 1);
    // The result's unit is 2^e, or 2^(e + 1) if the product has 54 bits.
    let shift = u32::from(q >= 1 << 53);
    // The fraction beyond the unit, over 2^128.
    let fraction = if shift == 0 {
        r << 1
    } else {
        (q & 1) << 127 | r
    };
    let q = q >> shift;
    let margin = 1u128 << 68;
    let toward_zero_side = fraction < margin;
    let away_side = fraction > u128::MAX - margin;
    // Whether the mode rounds the magnitude away from zero.
    let magnitude = match R::MODE {
        RoundingMode::Nearest => {
            let half = 1u128 << 127;
            if fraction.abs_diff(half) < margin {
                return None;
            }
            if fraction > half { q + 1 } else { q }
        }
        RoundingMode::TowardZero => {
            if toward_zero_side || away_side {
                return None;
            }
            q
        }
        RoundingMode::Upward | RoundingMode::Downward => {
            if toward_zero_side || away_side {
                return None;
            }
            let away = (R::MODE == RoundingMode::Upward) != negative;
            if away { q + 1 } else { q }
        }
    };
    let value = magnitude as f64 * pow2(e + shift as i32);
    Some(if negative { -value } else { value })
}

fn tiny_range_is_rounded_from_the_constant<R: Rounding>() {
    let mut rng = Rng(7);
    let mut arguments = vec![
        f64::from_bits(1),
        f64::from_bits(2),
        f64::from_bits(3),
        f64::from_bits(0x000f_ffff_ffff_ffff),
        // the doubles around X0 = 0x1.c5bf891b4ef6ap-1023, where erf(x) is
        // 2^-1022
        f64::from_bits(0x000e_2dfc_48da_77b4),
        f64::from_bits(0x000e_2dfc_48da_77b5),
        f64::from_bits(0x000e_2dfc_48da_77b6),
        f64::from_bits(0x0010_0000_0000_0000),
        f64::from_bits(0x0010_0000_0000_0001),
        f64::from_bits(0x0020_0000_0000_0000),
        // the last tiny argument and its neighbor
        f64::from_bits(FIRST_FAST - 1),
        f64::from_bits(FIRST_FAST - 2),
        f64::from_bits(0x3c1f_ffff_ffff_0000),
    ];
    for _ in 0..40_000 {
        // Any exponent below 2^-61, subnormals included; half of them subnormal
        // or near it, where the rounding position is the subnormal grid.
        let bits = if rng.next() & 1 == 0 {
            rng.next() % FIRST_FAST
        } else {
            rng.next() % 0x0030_0000_0000_0000
        };
        arguments.push(f64::from_bits(bits));
    }
    let mut undecided = 0;
    for magnitude in arguments {
        for x in [magnitude, -magnitude] {
            assert!(x.abs() < f64::from_bits(FIRST_FAST));
            match tiny_reference::<R>(x) {
                Some(want) => {
                    assert_eq!(
                        erf_with::<R>(x).to_bits(),
                        want.to_bits(),
                        "erf({x:e}) = {:e}, the rounding of x * 2/sqrt(pi) is {want:e}",
                        erf_with::<R>(x)
                    );
                }
                None => undecided += 1,
            }
        }
    }
    assert_eq!(undecided, 0, "arguments within 2^-60 of a boundary");
}

#[test]
fn the_tiny_range_nearest_is_rounded_from_the_constant() {
    tiny_range_is_rounded_from_the_constant::<Nearest>();
}

#[test]
fn the_tiny_range_upward_is_rounded_from_the_constant() {
    tiny_range_is_rounded_from_the_constant::<Upward>();
}

#[test]
fn the_tiny_range_downward_is_rounded_from_the_constant() {
    tiny_range_is_rounded_from_the_constant::<Downward>();
}

#[test]
fn the_tiny_range_toward_zero_is_rounded_from_the_constant() {
    tiny_range_is_rounded_from_the_constant::<TowardZero>();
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
/// neighboring doubles (erf(x) is never a double for a nonzero finite x, so
/// they differ), toward zero is the one of them nearer zero, and the nearest
/// is one of them.
fn check_the_four_modes(x: f64) {
    let (down, upward) = (erf_with::<Downward>(x), erf_with::<Upward>(x));
    let (zero, nearest) = (erf_with::<TowardZero>(x), erf_with::<Nearest>(x));
    assert_eq!(
        up(down).to_bits(),
        upward.to_bits(),
        "erf({x:e}): downward {down:e}, upward {upward:e}"
    );
    let nearer_zero = if down.abs() < upward.abs() {
        down
    } else {
        upward
    };
    assert_eq!(
        zero.to_bits(),
        nearer_zero.to_bits(),
        "erf({x:e}): toward zero"
    );
    assert!(
        nearest.to_bits() == down.to_bits() || nearest.to_bits() == upward.to_bits(),
        "erf({x:e}): nearest {nearest:e} between {down:e} and {upward:e}"
    );
}

#[test]
fn the_four_modes_bracket_erf_for_any_argument() {
    let mut rng = Rng(11);
    for _ in 0..300_000 {
        check_the_four_modes(any_argument(&mut rng));
    }
}

#[test]
fn the_four_modes_bracket_erf_across_the_range() {
    let mut rng = Rng(13);
    for _ in 0..300_000 {
        check_the_four_modes(spread_argument(&mut rng));
    }
}

#[test]
fn the_four_modes_bracket_erf_beyond_the_fast_path() {
    let mut rng = Rng(15);
    for _ in 0..50_000 {
        // Tiny arguments, subnormals included, and the saturated ones.
        let tiny = f64::from_bits((rng.next() % FIRST_FAST) | rng.sign());
        check_the_four_modes(tiny);
        let saturated = f64::from_bits(
            (CUTOFF + 1 + rng.next() % (0x7fef_ffff_ffff_ffff - CUTOFF)) | rng.sign(),
        );
        check_the_four_modes(saturated);
    }
}

/// The accurate path's own result in the mode: the C's last operation, `h +
/// l`, or `(-h) + (-l)` for a negative argument.
fn accurate<R: Rounding>(x: f64) -> f64 {
    let (h, l) = cr_erf_accurate::<R>(x.abs());
    if x >= 0.0 {
        round_sum::<R>(h, l)
    } else {
        round_sum::<R>(-h, -l)
    }
}

/// Where the fast path decides, the accurate path, which is another
/// polynomial, gives the same result, in every directed mode; and both paths
/// are met (the fast one answers most arguments, the accurate path is asked
/// about the rest, as in the C where the rounding test fails).
fn the_fast_path_agrees_with_the_accurate_path<R: Rounding>(seed: u64, spread: bool) {
    let mut rng = Rng(seed);
    let (mut decided, mut asked) = (0, 0);
    for _ in 0..300_000 {
        let x = if spread {
            spread_argument(&mut rng)
        } else {
            any_argument(&mut rng)
        };
        if x.abs() < f64::from_bits(FIRST_FAST) {
            continue;
        }
        let (h, l, err) = cr_erf_fast(x.abs());
        let sign = x.to_bits() & (1 << 63);
        let (u, v) = (b(h.to_bits() ^ sign), b(l.to_bits() ^ sign));
        match decide::<R>(u, v, bound(u, err)) {
            Some(r) => {
                decided += 1;
                assert_eq!(
                    r.to_bits(),
                    accurate::<R>(x).to_bits(),
                    "erf({x:e}): the fast path and the accurate path differ"
                );
                assert_eq!(r.to_bits(), erf_with::<R>(x).to_bits(), "erf({x:e})");
            }
            None => {
                asked += 1;
                assert_eq!(
                    erf_with::<R>(x).to_bits(),
                    accurate::<R>(x).to_bits(),
                    "erf({x:e})"
                );
            }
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

/// The bound `decide` is given is above the distance of the fast path's `h +
/// l` from the accurate path's, which is erf to about 2^-100 relative: the
/// C's own bound (its analysis) with the factor of `WIDEN`, not weakened by
/// the roundings of the product. Checked on arguments across the range; the
/// distance is computed exactly enough for the check (`h - H` is exact, `h`
/// and `H` being within a few places of each other).
#[test]
fn the_bound_covers_the_fast_path_error() {
    let mut rng = Rng(31);
    let mut worst: f64 = 0.0;
    for i in 0..400_000 {
        let x = if i % 2 == 0 {
            spread_argument(&mut rng)
        } else {
            any_argument(&mut rng)
        }
        .abs();
        if x < f64::from_bits(FIRST_FAST) {
            continue;
        }
        let (h, l, err) = cr_erf_fast(x);
        let (big_h, big_l) = cr_erf_accurate::<Nearest>(x);
        assert!(
            l.abs() <= h * f64::from_bits(0x3cd0_0000_0000_0000),
            "{x:e}"
        );
        let distance = ((h - big_h) + (l - big_l)).abs();
        let eps = bound(h, err);
        assert!(distance < eps, "erf({x:e}): {distance:e} against {eps:e}");
        worst = worst.max(distance / (err * h));
    }
    // The fast path does not use its bound up (the C's bound has margin),
    // and the widening of the bound is far above the roundings.
    println!("the fast path's greatest error is {worst:.3} of its bound err * |h|");
    assert!(worst < 1.0, "{worst}");
}

/// The saturation: beyond the cutoff erf(x) is within half a unit of 1
/// (-1), and the result is the double before 1 (after -1) for the modes that
/// round toward zero and 1 (-1) for those that round away or to nearest.
fn the_saturation_is_rounded_in_the_mode<R: Rounding>() {
    let before_one = 1.0 - pow2(-53);
    let mut rng = Rng(41);
    let mut arguments = vec![
        f64::from_bits(CUTOFF + 1),
        f64::from_bits(CUTOFF + 2),
        6.0,
        10.0,
        27.0,
        1e300,
        f64::MAX,
    ];
    for _ in 0..1000 {
        arguments.push(f64::from_bits(
            CUTOFF + 1 + rng.next() % (0x7fef_ffff_ffff_ffff - CUTOFF),
        ));
    }
    for magnitude in arguments {
        for (x, one) in [(magnitude, 1.0), (-magnitude, -1.0)] {
            let toward_zero = match R::MODE {
                RoundingMode::Nearest => false,
                RoundingMode::Upward => x < 0.0,
                RoundingMode::Downward => x > 0.0,
                RoundingMode::TowardZero => true,
            };
            let want = if toward_zero { one * before_one } else { one };
            assert_eq!(erf_with::<R>(x).to_bits(), want.to_bits(), "erf({x:e})");
        }
    }
}

#[test]
fn the_saturation_nearest_is_one() {
    the_saturation_is_rounded_in_the_mode::<Nearest>();
}

#[test]
fn the_saturation_upward_is_rounded() {
    the_saturation_is_rounded_in_the_mode::<Upward>();
}

#[test]
fn the_saturation_downward_is_rounded() {
    the_saturation_is_rounded_in_the_mode::<Downward>();
}

#[test]
fn the_saturation_toward_zero_is_rounded() {
    the_saturation_is_rounded_in_the_mode::<TowardZero>();
}

/// The tables of exceptions of the accurate path give `h` and `l` with |l|
/// below half a gap of `h`, so the exact value is `h` or the double next to
/// it on the side of `l`, and each mode chooses by the sign of `l`: upward
/// the double above if `l` is positive, downward the one below if `l` is
/// negative, toward zero the one below `h` for a positive `h` and `l`
/// negative, nearest `h`. The arguments are the five of `cr_erf_accurate` and
/// those of `cr_erf_accurate_tiny`; each is reached by `erf_with` (the fast
/// path declines them, which the test checks as well in the modes where
/// `decide` is asked), and the mirror image holds for -x.
#[test]
fn the_exceptions_are_rounded_in_each_mode() {
    let mut rows: Vec<[f64; 3]> = TINY_EXCEPTIONS.to_vec();
    rows.extend([
        [
            b(0x3febc466342a2296),
            b(0x3fe8f7ab15eb5bab),
            b(0xbc8fffffffffffff),
        ],
        [
            b(0x3ff589bbd3ae5489),
            b(0x3fee2d7b84ebf6db),
            b(0x3c8fffffffffffff),
        ],
        [
            b(0x3fff9a4a209ca0e4),
            b(0x3fefd542cdc70993),
            b(0xb93f86f37645446a),
        ],
        [
            b(0x4006c196b0b4ae04),
            b(0x3fefff8760068edd),
            b(0xb906f6f53a83af6b),
        ],
        [
            b(0x3fefd5d9d8c9ef66),
            b(0x3feae5d17eb4f408),
            b(0x39603fa708a553b3),
        ],
    ]);
    for [z, h, l] in rows {
        // The tail is below half a gap of h, which is positive.
        assert!(h > 0.0 && l != 0.0 && l.abs() <= (up(h) - h) / 2.0, "{z:e}");
        let (below, above) = if l < 0.0 {
            (f64::from_bits(h.to_bits() - 1), h)
        } else {
            (h, up(h))
        };
        for negative in [false, true] {
            let x = if negative { -z } else { z };
            // By value: the lower and the upper double around erf(x).
            let (lower, upper) = if negative {
                (-above, -below)
            } else {
                (below, above)
            };
            let nearer_zero = if negative { upper } else { lower };
            assert_eq!(
                erf_with::<Upward>(x).to_bits(),
                upper.to_bits(),
                "{x:e} upward"
            );
            assert_eq!(
                erf_with::<Downward>(x).to_bits(),
                lower.to_bits(),
                "{x:e} downward"
            );
            assert_eq!(
                erf_with::<TowardZero>(x).to_bits(),
                nearer_zero.to_bits(),
                "{x:e} toward zero"
            );
            let nearest = if negative { -h } else { h };
            assert_eq!(
                erf_with::<Nearest>(x).to_bits(),
                nearest.to_bits(),
                "{x:e} nearest"
            );
        }
    }
}

/// The zeros give themselves, the infinities +-1 exactly, a NaN its quieted
/// self (the NaN rule of `src/nan.rs`), in every mode.
#[test]
fn zeros_infinities_and_nans_follow_the_rules() {
    fn check<R: Rounding>() {
        for x in [0.0, -0.0] {
            assert_eq!(erf_with::<R>(x).to_bits(), x.to_bits());
        }
        assert_eq!(erf_with::<R>(f64::INFINITY).to_bits(), 1.0f64.to_bits());
        assert_eq!(
            erf_with::<R>(f64::NEG_INFINITY).to_bits(),
            (-1.0f64).to_bits()
        );
        for bits in [
            0x7ff8_0000_0000_0000u64,
            0x7ff4_0000_0000_0001,
            0xfff8_0000_0000_0123,
            0xfff0_0000_0000_0001,
        ] {
            let x = f64::from_bits(bits);
            assert_eq!(erf_with::<R>(x).to_bits(), quieted(x).to_bits());
        }
    }
    check::<Nearest>();
    check::<Upward>();
    check::<Downward>();
    check::<TowardZero>();
}

/// The result at X0 = 0x1.c5bf891b4ef6ap-1023, where erf(x) is 0.74 of a
/// step of the 53-bit grid below 2^-1022 under 2^-1022 (MPFR): the double
/// result is 2^-1022 to nearest and rounded away, and the double below it
/// rounded toward zero (the subnormal grid is 2^-1074, the 53-bit one
/// 2^-1075 there, so the least of the doubles is the value rounded to
/// 2^-1074).
#[test]
fn the_result_at_the_tiniest_threshold() {
    let x = f64::from_bits(0x000e_2dfc_48da_77b5);
    let least_normal = f64::from_bits(0x0010_0000_0000_0000);
    let below = f64::from_bits(0x000f_ffff_ffff_ffff);
    assert_eq!(erf_with::<Nearest>(x), least_normal);
    assert_eq!(erf_with::<Upward>(x), least_normal);
    assert_eq!(erf_with::<Downward>(x), below);
    assert_eq!(erf_with::<TowardZero>(x), below);
    assert_eq!(erf_with::<Upward>(-x), -below);
    assert_eq!(erf_with::<Downward>(-x), -least_normal);
}
