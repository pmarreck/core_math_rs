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
