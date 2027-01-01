//! The helpers against an independent computation: the exact sum or product
//! as integers, rounded by comparing the discarded bits.

use super::*;

/// splitmix64.
pub(crate) struct Rng(pub(crate) u64);

impl Rng {
    pub(crate) fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
}

/// A finite double as `(m, q)` with `x = m * 2^q`, `m` odd (or zero), signed.
pub(crate) fn split(x: f64) -> (i128, i32) {
    let bits = x.to_bits();
    let exponent = ((bits >> 52) & 0x7ff) as i32;
    assert!(exponent != 0x7ff, "not finite");
    let fraction = (bits & ((1 << 52) - 1)) as i128;
    let (m, q) = if exponent == 0 {
        (fraction, -1074)
    } else {
        (fraction | (1 << 52), exponent - 1075)
    };
    let shift = if m == 0 { 0 } else { m.trailing_zeros() };
    let m = m >> shift;
    (if x.is_sign_negative() { -m } else { m }, q + shift as i32)
}

/// `m * 2^q` rounded in the mode (nonzero `m`; the result a finite double,
/// normal or subnormal: the bits below the least subnormal, 2^-1074, are
/// dropped too).
pub(crate) fn reference(m: i128, q: i32, mode: RoundingMode) -> f64 {
    assert!(m != 0);
    let negative = m < 0;
    let magnitude = m.unsigned_abs();
    let length = 128 - magnitude.leading_zeros();
    let (mut mantissa, mut exponent) = (magnitude, q);
    let drop = (length as i32 - 53).max(-1074 - q).max(0) as u32;
    if drop > 0 {
        mantissa = magnitude.checked_shr(drop).unwrap_or(0);
        exponent += drop as i32;
        let rest = if drop >= 128 {
            magnitude
        } else {
            magnitude & ((1u128 << drop) - 1)
        };
        // the rest against half a unit of the kept part, 2^(drop - 1)
        let (above_half, at_half) = if drop > 128 {
            (false, false)
        } else {
            let half = 1u128 << (drop - 1);
            (rest > half, rest == half)
        };
        let away = match mode {
            RoundingMode::Nearest => above_half || (at_half && mantissa & 1 == 1),
            RoundingMode::Upward => rest != 0 && !negative,
            RoundingMode::Downward => rest != 0 && negative,
            RoundingMode::TowardZero => false,
        };
        mantissa += u128::from(away);
    }
    let value = libm::ldexp(mantissa as f64, exponent);
    if negative { -value } else { value }
}

pub(crate) fn bits_of(x: f64) -> String {
    format!("{x:e} ({:#018x})", x.to_bits())
}

/// Whether the terms `m * 2^q`, aligned to the exponent `q0`, and their sum
/// fit in an `i128`.
pub(crate) fn fits(terms: &[(i128, i32)], q0: i32) -> bool {
    terms
        .iter()
        .all(|&(m, q)| 128 - m.unsigned_abs().leading_zeros() as i32 + (q - q0) < 125)
}

fn check_sum<R: Rounding>(a: f64, b: f64) {
    let ((ma, qa), (mb, qb)) = (split(a), split(b));
    let q = qa.min(qb);
    if !fits(&[(ma, qa), (mb, qb)], q) {
        return;
    }
    let m = (ma << (qa - q)) + (mb << (qb - q));
    if m == 0 {
        return;
    }
    let want = reference(m, q, R::MODE);
    let got = round_sum::<R>(a, b);
    assert!(
        got.to_bits() == want.to_bits(),
        "{:?} sum {} + {} wrongly rounded: got {}, want {}",
        R::MODE,
        bits_of(a),
        bits_of(b),
        bits_of(got),
        bits_of(want)
    );
}

fn check_product<R: Rounding>(a: f64, b: f64) {
    let ((ma, qa), (mb, qb)) = (split(a), split(b));
    let want = reference(ma * mb, qa + qb, R::MODE);
    let got = round_product::<R>(a, b);
    assert!(
        got.to_bits() == want.to_bits(),
        "{:?} product {} * {} wrongly rounded: got {}, want {}",
        R::MODE,
        bits_of(a),
        bits_of(b),
        bits_of(got),
        bits_of(want)
    );
}

/// A random normal double with an exponent within `spread` of `center`.
fn random_double(rng: &mut Rng, center: i64, spread: i64) -> f64 {
    let exponent = center + (rng.next() % (2 * spread as u64 + 1)) as i64 - spread;
    let bits = rng.next() & ((1 << 63) | ((1 << 52) - 1));
    f64::from_bits(bits & !(0x7ff << 52) | ((exponent + 1023) as u64) << 52)
}

/// Pairs that sit on the edges: powers of two and their neighbors, ties (half
/// an ulp), exact cancellation and near cancellation.
fn edge_pairs(rng: &mut Rng) -> Vec<(f64, f64)> {
    let mut pairs = Vec::new();
    for e in [-1000i64, -600, -30, -1, 0, 1, 30, 600, 1000] {
        let power = f64::from_bits(((e + 1023) as u64) << 52);
        let ulp = f64::from_bits(((e - 52 + 1023).max(1) as u64) << 52);
        let below = f64::from_bits(power.to_bits() - 1);
        let above = f64::from_bits(power.to_bits() + 1);
        for a in [power, below, above, -power, -below, -above] {
            for b in [
                ulp * 0.5,
                ulp * 0.25,
                ulp * 0.75,
                ulp,
                ulp * 1.5,
                ulp * 2.0,
                power * f64::from_bits(0x3ca0_0000_0000_0000),
                -ulp * 0.5,
                -ulp * 0.25,
                -ulp,
                -ulp * 0.75,
                -power * f64::from_bits(0x3ca0_0000_0000_0000),
                -a,
                a,
                a * 0.5,
                -a * 0.5,
            ] {
                pairs.push((a, b));
                pairs.push((b, a));
            }
        }
    }
    // Near cancellation: the neighbors of the other operand, any exponent.
    for _ in 0..20_000 {
        let a = random_double(rng, 0, 400);
        for step in [1u64, 2, 3, 1 << 20] {
            for b in [
                f64::from_bits(a.to_bits() + step),
                f64::from_bits(a.to_bits() - step),
            ] {
                pairs.push((a, -b));
            }
        }
    }
    pairs
}

macro_rules! in_every_mode {
    ($check:ident, $($argument:expr),+) => {
        $check::<Nearest>($($argument),+);
        $check::<Upward>($($argument),+);
        $check::<Downward>($($argument),+);
        $check::<TowardZero>($($argument),+);
    };
}

#[test]
fn sums_round_as_the_exact_sum_does() {
    let mut rng = Rng(0x5355_4d53);
    for (a, b) in edge_pairs(&mut rng) {
        in_every_mode!(check_sum, a, b);
    }
    for _ in 0..400_000 {
        let a = random_double(&mut rng, 0, 500);
        let b = random_double(&mut rng, 0, 500);
        in_every_mode!(check_sum, a, b);
        // Close exponents, where the sum is mostly inexact in the low bits.
        let c = random_double(&mut rng, 0, 3);
        in_every_mode!(
            check_sum,
            a,
            c * f64::from_bits(a.to_bits() & (0x7ff << 52))
        );
    }
}

#[test]
fn products_round_as_the_exact_product_does() {
    let mut rng = Rng(0x5052_4f44);
    for _ in 0..400_000 {
        let a = random_double(&mut rng, 0, 300);
        let b = random_double(&mut rng, 0, 300);
        in_every_mode!(check_product, a, b);
    }
    // Products with few bits are exact; products with all bits set are not.
    let all_ones = f64::from_bits(0x3fff_ffff_ffff_ffff);
    let one_and_ulp = f64::from_bits(0x3ff0_0000_0000_0001);
    for a in [1.0, 3.0, 1.5, all_ones, one_and_ulp] {
        for b in [1.0, 3.0, all_ones, one_and_ulp, 0.1875] {
            in_every_mode!(check_product, a, b);
            in_every_mode!(check_product, -a, b);
        }
    }
}

/// round_product on a pair that may have a zero operand: an exact zero keeps
/// the IEEE 754 sign of the product in every mode.
fn check_any_product<R: Rounding>(a: f64, b: f64) {
    if a == 0.0 || b == 0.0 {
        let got = round_product::<R>(a, b);
        assert_eq!(
            got.to_bits(),
            (a * b).to_bits(),
            "{:?} product {} * {}",
            R::MODE,
            bits_of(a),
            bits_of(b)
        );
    } else {
        check_product::<R>(a, b);
    }
}

/// Products below 2^-969 in magnitude, down to those that underflow to zero,
/// and subnormal operands: the error of such a product can need bits below
/// the least subnormal, which round_product must handle (it is right for
/// every pair of doubles, not only for products its callers promise).
#[test]
fn small_products_round_as_the_exact_product_does() {
    let mut rng = Rng(0x534d_414c_4c50);
    for _ in 0..400_000 {
        let a = random_double(&mut rng, -480, 120);
        let b = random_double(&mut rng, -540, 120);
        in_every_mode!(check_any_product, a, b);
    }
    for _ in 0..100_000 {
        let subnormal = f64::from_bits(rng.next() % (1 << 52) + 1);
        let a = random_double(&mut rng, 40, 60);
        let subnormal = if rng.next() & 1 == 0 {
            subnormal
        } else {
            -subnormal
        };
        in_every_mode!(check_any_product, a, subnormal);
        in_every_mode!(check_any_product, subnormal, a);
    }
    for zero in [0.0, -0.0] {
        for other in [
            f64::MAX,
            -f64::MAX,
            1.0,
            -3.0,
            f64::from_bits(1),
            -f64::MIN_POSITIVE,
        ] {
            in_every_mode!(check_any_product, zero, other);
            in_every_mode!(check_any_product, other, zero);
        }
    }
}

#[test]
fn a_product_that_overflows_is_the_overflow_result() {
    let big = f64::from_bits(0x5ff0_0000_0000_0000); // 2^512
    let (u, d, z, n) = (
        round_product::<Upward>(big, big),
        round_product::<Downward>(big, big),
        round_product::<TowardZero>(big, big),
        round_product::<Nearest>(big, big),
    );
    assert_eq!(
        (u, d, z, n),
        (f64::INFINITY, f64::MAX, f64::MAX, f64::INFINITY)
    );
    let (u, d, z, n) = (
        round_product::<Upward>(-big, big),
        round_product::<Downward>(-big, big),
        round_product::<TowardZero>(-big, big),
        round_product::<Nearest>(-big, big),
    );
    assert_eq!(
        (u, d, z, n),
        (-f64::MAX, f64::NEG_INFINITY, -f64::MAX, f64::NEG_INFINITY)
    );
}

#[test]
fn the_sum_of_one_and_a_tiny_number() {
    let tiny = f64::from_bits(0x3c90_0000_0000_0000); // 2^-54
    let up = f64::from_bits(1.0f64.to_bits() + 1);
    let down = f64::from_bits(1.0f64.to_bits() - 1);
    assert_eq!(round_sum::<Nearest>(1.0, tiny), 1.0);
    assert_eq!(round_sum::<Upward>(1.0, tiny), up);
    assert_eq!(round_sum::<Downward>(1.0, tiny), 1.0);
    assert_eq!(round_sum::<TowardZero>(1.0, tiny), 1.0);
    assert_eq!(round_sum::<Nearest>(1.0, -tiny), 1.0);
    assert_eq!(round_sum::<Upward>(1.0, -tiny), 1.0);
    assert_eq!(round_sum::<Downward>(1.0, -tiny), down);
    assert_eq!(round_sum::<TowardZero>(1.0, -tiny), down);
    // The same below a power of two, where the gap below is half the gap above.
    assert_eq!(
        round_sum::<Downward>(down, -tiny * 0.25),
        f64::from_bits(down.to_bits() - 1)
    );
    assert_eq!(round_sum::<Upward>(down, tiny * 0.25), 1.0);
    // A subnormal tiny operand.
    assert_eq!(round_sum::<Upward>(1.0, LEAST_SUBNORMAL), up);
    assert_eq!(round_sum::<Downward>(1.0, -LEAST_SUBNORMAL), down);
}

#[test]
fn the_sign_of_an_exact_zero_sum() {
    for (a, b, nearest_up_zero, downward) in [
        (0.0, 0.0, 0.0f64, 0.0f64),
        (-0.0, -0.0, -0.0, -0.0),
        (0.0, -0.0, 0.0, -0.0),
        (-0.0, 0.0, 0.0, -0.0),
        (1.5, -1.5, 0.0, -0.0),
        (-1.5, 1.5, 0.0, -0.0),
    ] {
        for got in [
            round_sum::<Nearest>(a, b),
            round_sum::<Upward>(a, b),
            round_sum::<TowardZero>(a, b),
        ] {
            assert_eq!(got.to_bits(), nearest_up_zero.to_bits(), "{a} + {b}");
        }
        assert_eq!(
            round_sum::<Downward>(a, b).to_bits(),
            downward.to_bits(),
            "{a} + {b}"
        );
    }
}

#[test]
fn a_sum_that_overflows_is_the_overflow_result() {
    let max = f64::MAX;
    let half_ulp = f64::from_bits(0x7c90_0000_0000_0000); // 2^970
    let quarter_ulp = half_ulp * 0.5;
    // MAX + half an ulp is the tie that rounds to infinity to nearest.
    assert_eq!(round_sum::<Nearest>(max, half_ulp), f64::INFINITY);
    assert_eq!(round_sum::<Upward>(max, half_ulp), f64::INFINITY);
    assert_eq!(round_sum::<Downward>(max, half_ulp), max);
    assert_eq!(round_sum::<TowardZero>(max, half_ulp), max);
    assert_eq!(round_sum::<Nearest>(max, quarter_ulp), max);
    assert_eq!(round_sum::<Upward>(max, quarter_ulp), f64::INFINITY);
    assert_eq!(round_sum::<Downward>(max, quarter_ulp), max);
    assert_eq!(round_sum::<Upward>(-max, -half_ulp), -max);
    assert_eq!(round_sum::<Downward>(-max, -half_ulp), f64::NEG_INFINITY);
    assert_eq!(round_sum::<Downward>(-max, -quarter_ulp), f64::NEG_INFINITY);
    assert_eq!(round_sum::<TowardZero>(-max, -quarter_ulp), -max);
    // A sum that overflows by far.
    assert_eq!(round_sum::<Upward>(max, max), f64::INFINITY);
    assert_eq!(round_sum::<Downward>(max, max), max);
    assert_eq!(round_sum::<Downward>(-max, -max), f64::NEG_INFINITY);
    assert_eq!(round_sum::<Upward>(-max, -max), -max);
    // Infinities and NaN pass through.
    for mode_sum in [
        round_sum::<Nearest>(f64::INFINITY, 1.0),
        round_sum::<Upward>(f64::INFINITY, 1.0),
        round_sum::<Downward>(f64::INFINITY, 1.0),
        round_sum::<TowardZero>(f64::INFINITY, 1.0),
    ] {
        assert_eq!(mode_sum, f64::INFINITY);
    }
    assert!(round_sum::<Downward>(f64::INFINITY, f64::NEG_INFINITY).is_nan());
    assert!(round_sum::<Upward>(f64::NAN, 1.0).is_nan());
}

/// Operands of opposite signs, one near the largest double and the other
/// large: TwoSum's intermediate `s - a` overflows on them, so its error is
/// not a number. The first three pairs are the SMT solver's counterexamples to
/// the TwoSum version (one per directed mode), with the sum in that mode as the
/// C computes it under `fesetround`; the random pairs are checked against the
/// exact sum.
#[test]
fn sums_near_the_largest_double_round_as_the_exact_sum_does() {
    for (mode, a, b, want) in [
        (
            RoundingMode::Upward,
            0x7fa0_b666_348b_2898,
            0xffef_ffff_ffff_ffff,
            0xffee_f499_9cb7_4d75,
        ),
        (
            RoundingMode::Downward,
            0xfed4_9295_4f1b_0000,
            0x7fef_ffff_ffff_ffff,
            0x7fef_fff5_b6b5_5871,
        ),
        (
            RoundingMode::TowardZero,
            0xfdff_ffff_c000_0000,
            0x7fef_ffff_ffff_ffff,
            0x7fef_ffff_ffbf_ffff,
        ),
    ] {
        let (a, b) = (f64::from_bits(a), f64::from_bits(b));
        let got = match mode {
            RoundingMode::Upward => round_sum::<Upward>(a, b),
            RoundingMode::Downward => round_sum::<Downward>(a, b),
            _ => round_sum::<TowardZero>(a, b),
        };
        assert_eq!(
            got.to_bits(),
            want,
            "{mode:?}: {} + {}",
            bits_of(a),
            bits_of(b)
        );
        in_every_mode!(check_sum, a, b);
        in_every_mode!(check_sum, b, a);
    }
    let mut rng = Rng(0x4d41_5853_554d);
    for _ in 0..200_000 {
        let a = random_double(&mut rng, 1021, 2);
        let b = random_double(&mut rng, 1018, 5);
        let b = if a.is_sign_negative() == b.is_sign_negative() {
            -b
        } else {
            b
        };
        in_every_mode!(check_sum, a, b);
        in_every_mode!(check_sum, b, a);
    }
}

#[test]
fn overflow_and_underflow_by_mode_and_sign() {
    let (inf, max, tiny) = (f64::INFINITY, f64::MAX, LEAST_SUBNORMAL);
    // (nearest, upward, downward, toward zero), for a positive result and a negative one.
    let overflows = [
        (
            overflow::<Nearest>(false),
            overflow::<Upward>(false),
            overflow::<Downward>(false),
            overflow::<TowardZero>(false),
        ),
        (
            overflow::<Nearest>(true),
            overflow::<Upward>(true),
            overflow::<Downward>(true),
            overflow::<TowardZero>(true),
        ),
    ];
    assert_eq!(overflows[0], (inf, inf, max, max));
    assert_eq!(overflows[1], (-inf, -max, -inf, -max));
    let underflows = [
        (
            underflow::<Nearest>(false),
            underflow::<Upward>(false),
            underflow::<Downward>(false),
            underflow::<TowardZero>(false),
        ),
        (
            underflow::<Nearest>(true),
            underflow::<Upward>(true),
            underflow::<Downward>(true),
            underflow::<TowardZero>(true),
        ),
    ];
    let bits = |t: (f64, f64, f64, f64)| [t.0, t.1, t.2, t.3].map(f64::to_bits);
    assert_eq!(bits(underflows[0]), [0.0, tiny, 0.0, 0.0].map(f64::to_bits));
    assert_eq!(
        bits(underflows[1]),
        [-0.0, -0.0, -tiny, -0.0].map(f64::to_bits)
    );
}

#[test]
fn next_up_and_down_cross_every_boundary() {
    assert_eq!(next_up(1.0), f64::from_bits(1.0f64.to_bits() + 1));
    assert_eq!(next_down(1.0), f64::from_bits(1.0f64.to_bits() - 1));
    assert_eq!(next_up(-1.0), f64::from_bits((-1.0f64).to_bits() - 1));
    assert_eq!(next_down(-1.0), f64::from_bits((-1.0f64).to_bits() + 1));
    assert_eq!(next_up(f64::MAX), f64::INFINITY);
    assert_eq!(next_down(-f64::MAX), f64::NEG_INFINITY);
    assert_eq!(next_up(0.0), LEAST_SUBNORMAL);
    assert_eq!(next_up(-0.0), LEAST_SUBNORMAL);
    assert_eq!(next_down(0.0), -LEAST_SUBNORMAL);
    assert_eq!(next_up(-LEAST_SUBNORMAL).to_bits(), (-0.0f64).to_bits());
    assert_eq!(next_down(LEAST_SUBNORMAL).to_bits(), 0.0f64.to_bits());
    // The largest subnormal goes to the least normal.
    assert_eq!(
        next_up(f64::from_bits(0x000f_ffff_ffff_ffff)),
        f64::MIN_POSITIVE
    );
}

mod fma;

/// `a + b` rounded in the mode by the integer reference, `None` where the
/// operands do not fit in an `i128` or the sum is zero (the helpers' unit
/// tests below draw operands that fit).
pub(crate) fn xadd(a: f64, b: f64, mode: RoundingMode) -> Option<f64> {
    let ((ma, qa), (mb, qb)) = (split(a), split(b));
    let q = qa.min(qb);
    if !fits(&[(ma, qa), (mb, qb)], q) {
        return None;
    }
    let m = (ma << (qa - q)) + (mb << (qb - q));
    (m != 0).then(|| reference(m, q, mode))
}

/// `a * b` rounded in the mode by the integer reference (`None` for a zero).
pub(crate) fn xmul(a: f64, b: f64, mode: RoundingMode) -> Option<f64> {
    let ((ma, qa), (mb, qb)) = (split(a), split(b));
    (ma != 0 && mb != 0).then(|| reference(ma * mb, qa + qb, mode))
}

/// `a * b + c` rounded once in the mode by the integer reference (`None`
/// where the operands do not fit or the result is zero).
pub(crate) fn xfma(a: f64, b: f64, c: f64, mode: RoundingMode) -> Option<f64> {
    let ((ma, qa), (mb, qb), (mc, qc)) = (split(a), split(b), split(c));
    let q = (qa + qb).min(qc);
    if ma == 0 || mb == 0 {
        return None;
    }
    let product = ma.checked_mul(mb)?;
    if !fits(&[(product, qa + qb), (mc, qc)], q) {
        return None;
    }
    let m = (product << (qa + qb - q)) + (mc << (qc - q));
    (m != 0).then(|| reference(m, q, mode))
}

/// A double-double operand `(h, l)` as the accurate paths see them: `h` a
/// normal double in [2^-3, 2^3) of either sign, `l` a tail of up to half a
/// unit of `h`'s last place.
pub(crate) fn dd_operand(rng: &mut Rng) -> (f64, f64) {
    let exponent = 0x3fc + rng.next() % 8;
    let h = f64::from_bits(exponent << 52 | rng.next() & ((1 << 52) - 1) | (rng.next() & 1) << 63);
    let l = f64::from_bits(
        (exponent - 54) << 52 | rng.next() & ((1 << 52) - 1) | (rng.next() & 1) << 63,
    );
    (h, l)
}

mod bounds;
pub(crate) use bounds::check_bounds;
