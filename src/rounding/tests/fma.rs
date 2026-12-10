//! The emulated fused multiply-add (round_fma) and the sum rounded to odd it
//! relies on, against the exact value as integers.

use super::*;

fn check_fma<R: Rounding>(a: f64, b: f64, c: f64) {
    let ((ma, qa), (mb, qb), (mc, qc)) = (split(a), split(b), split(c));
    let (mp, qp) = (ma * mb, qa + qb);
    let q = qp.min(qc);
    if !fits(&[(mp, qp), (mc, qc)], q) {
        return;
    }
    let m = (mp << (qp - q)) + (mc << (qc - q));
    if m == 0 {
        return;
    }
    let want = reference(m, q, R::MODE);
    let got = round_fma::<R>(a, b, c);
    assert!(
        got.to_bits() == want.to_bits(),
        "{:?} fma {} * {} + {} wrongly rounded: got {}, want {}",
        R::MODE,
        bits_of(a),
        bits_of(b),
        bits_of(c),
        bits_of(got),
        bits_of(want)
    );
}

#[test]
fn fused_multiply_adds_round_as_the_exact_value_does() {
    let mut rng = Rng(0x464d_4121);
    for _ in 0..300_000 {
        let a = random_double(&mut rng, 0, 100);
        let b = random_double(&mut rng, 0, 100);
        // The addend near the product, above and below, and near it in value
        // (cancellation), so that the sum is often inexact in the low bits.
        let product = a * b;
        let near =
            f64::from_bits((product.to_bits() & !((1 << 52) - 1)) | (rng.next() & ((1 << 52) - 1)));
        for c in [
            near,
            -near,
            product * f64::from_bits(0x3ff0_0000_0000_0001),
            -product * f64::from_bits(0x3ff0_0000_0000_0001),
            -f64::from_bits(product.to_bits() + (rng.next() & 0xffff)),
            random_double(&mut rng, 0, 100),
        ] {
            in_every_mode!(check_fma, a, b, c);
        }
    }
}

#[test]
fn a_fused_multiply_add_with_a_zero_operand() {
    for mode_result in [
        round_fma::<Upward>(0.0, 3.0, -0.0).to_bits(),
        round_fma::<Nearest>(0.0, 3.0, -0.0).to_bits(),
        round_fma::<TowardZero>(0.0, 3.0, -0.0).to_bits(),
    ] {
        assert_eq!(mode_result, 0.0f64.to_bits());
    }
    assert_eq!(
        round_fma::<Downward>(0.0, 3.0, -0.0).to_bits(),
        (-0.0f64).to_bits()
    );
    assert_eq!(round_fma::<Upward>(2.0, 3.0, 0.0), 6.0);
    assert_eq!(round_fma::<Upward>(0.0, 3.0, 5.0), 5.0);
    // An exact cancellation.
    assert_eq!(
        round_fma::<Upward>(2.0, 3.0, -6.0).to_bits(),
        0.0f64.to_bits()
    );
    assert_eq!(
        round_fma::<Downward>(2.0, 3.0, -6.0).to_bits(),
        (-0.0f64).to_bits()
    );
}

/// Rounding to odd: the exact sum if there is one, else the neighbor of it, of
/// the two around it, that has an odd last bit.
#[test]
fn a_sum_rounded_to_odd_is_the_odd_neighbor() {
    let mut rng = Rng(0x4f44_4421);
    for step in 0..400_000 {
        let a = random_double(&mut rng, 0, 40);
        // Mostly far apart, so that the sum is inexact; sometimes close.
        let b = random_double(&mut rng, if step % 4 == 0 { 0 } else { -60 }, 40);
        let ((ma, qa), (mb, qb)) = (split(a), split(b));
        let q = qa.min(qb);
        if !fits(&[(ma, qa), (mb, qb)], q) {
            continue;
        }
        let m = (ma << (qa - q)) + (mb << (qb - q));
        if m == 0 {
            continue;
        }
        let (down, up) = (
            reference(m, q, RoundingMode::Downward),
            reference(m, q, RoundingMode::Upward),
        );
        let got = sum_to_odd(a, b);
        if down == up {
            assert_eq!(got, down, "{} + {} is exact", bits_of(a), bits_of(b));
        } else {
            assert!(
                got == down || got == up,
                "{} + {} wrongly rounded to odd: {}",
                bits_of(a),
                bits_of(b),
                bits_of(got)
            );
            assert!(
                got.to_bits() & 1 == 1,
                "{} + {} wrongly rounded to odd: {} is even",
                bits_of(a),
                bits_of(b),
                bits_of(got)
            );
        }
    }
}

/// Inputs outside the conditions `round_fma` left to its callers until
/// 2026-12-10 (a product that neither overflows nor lies below 2^-969 unless
/// it is zero), which SMT queries on that code found, with the C's `fma`
/// under `fesetround` as the expected values: a product that overflows to
/// nearest (it was rounded in the mode before `c` was added); products that
/// round to zero, with a zero `c` of the other sign or the least subnormal
/// (two roundings, the product's and then the sum's); and subnormal products,
/// whose error the emulation needs exact, rounded to zero or short of bits.
#[test]
fn fused_multiply_adds_outside_the_former_contract() {
    let f = f64::from_bits;
    let cases: [(RoundingMode, u64, u64, u64, u64); 6] = [
        (
            RoundingMode::Upward,
            0xdff0000000000000,
            0x5fffdfefd003fffe,
            0x7bf0cfc1cfcfdfc1,
            0xffefffffffffffff,
        ),
        (
            RoundingMode::TowardZero,
            0x0000000000100000,
            0xaeafffffffffffff,
            0x0000000000000000,
            0x8000000000000000,
        ),
        (
            RoundingMode::Downward,
            0x000400c000000000,
            0x3c50000000000000,
            0x8000000000000000,
            0x0000000000000000,
        ),
        (
            RoundingMode::Upward,
            0x0e68000000000001,
            0xae64000000000001,
            0x0000000000000001,
            0x8000000000000000,
        ),
        (
            RoundingMode::Downward,
            0x1ff000000000003b,
            0x9ffdbe2627ffff7f,
            0x00076f8989fffffb,
            0x8000000000000001,
        ),
        (
            RoundingMode::TowardZero,
            0x0000000000200000,
            0xa090000000000001,
            0x0000000000000001,
            0x0000000000000000,
        ),
    ];
    let mut wrong = Vec::new();
    for (mode, a, b, c, want) in cases {
        let got = match mode {
            RoundingMode::Upward => round_fma::<Upward>(f(a), f(b), f(c)),
            RoundingMode::Downward => round_fma::<Downward>(f(a), f(b), f(c)),
            RoundingMode::TowardZero => round_fma::<TowardZero>(f(a), f(b), f(c)),
            RoundingMode::Nearest => unreachable!(),
        };
        if got.to_bits() != want {
            wrong.push(format!(
                "{mode:?} fma {} * {} + {}: got {}, want {}",
                bits_of(f(a)),
                bits_of(f(b)),
                bits_of(f(c)),
                bits_of(got),
                bits_of(f(want))
            ));
        }
    }
    assert!(
        wrong.is_empty(),
        "{} of {} wrong:\n{}",
        wrong.len(),
        cases.len(),
        wrong.join("\n")
    );
}

/// A double of random sign and significand with an exponent within `spread`
/// of `center` (at most 1023), subnormal below -1022.
fn any_double(rng: &mut Rng, center: i64, spread: i64) -> f64 {
    let exponent = (center + (rng.next() % (2 * spread as u64 + 1)) as i64 - spread).min(1023);
    let fraction = rng.next() & ((1 << 52) - 1);
    let x = if exponent < -1022 {
        f64::from_bits(fraction >> (-1022 - exponent).min(53))
    } else {
        f64::from_bits(((exponent + 1023) as u64) << 52 | fraction)
    };
    f64::from_bits(x.to_bits() | rng.next() & (1 << 63))
}

fn agrees_with_the_integer_fma<R: Rounding>(a: f64, b: f64, c: f64) {
    let (got, want) = (
        round_fma::<R>(a, b, c),
        super::super::exact_fma::exact_fma::<R>(a, b, c),
    );
    assert!(
        got.to_bits() == want.to_bits(),
        "{:?} fma {} * {} + {}: got {}, the integer fma {}",
        R::MODE,
        bits_of(a),
        bits_of(b),
        bits_of(c),
        bits_of(got),
        bits_of(want)
    );
}

/// round_fma, on each of its paths, against the integer fused multiply-add
/// (an independent algorithm, checked on every triple of small formats): the
/// emulation's range and its edges, products near the least subnormal and
/// near overflow, addends of every size and addends that cancel the product.
#[test]
fn fused_multiply_adds_agree_with_the_integer_fma() {
    let mut rng = Rng(0x6167_7265_6566_6d61);
    for _ in 0..1_000_000 {
        let (a, b) = match rng.next() % 4 {
            0 => (
                any_double(&mut rng, -537, 40),
                any_double(&mut rng, -537, 40),
            ),
            1 => (any_double(&mut rng, 511, 3), any_double(&mut rng, 511, 3)),
            2 => (any_double(&mut rng, 0, 30), any_double(&mut rng, 0, 30)),
            _ => (any_double(&mut rng, 0, 1100), any_double(&mut rng, 0, 1100)),
        };
        let c = match rng.next() % 4 {
            0 => -(a * b) * any_double(&mut rng, 0, 2).abs(),
            1 => any_double(&mut rng, -1060, 30),
            2 => any_double(&mut rng, 1018, 5),
            _ => any_double(&mut rng, 0, 1100),
        };
        if a == 0.0 || b == 0.0 || c == 0.0 || !c.is_finite() {
            continue;
        }
        in_every_mode!(agrees_with_the_integer_fma, a, b, c);
    }
}
