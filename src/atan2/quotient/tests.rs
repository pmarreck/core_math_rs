//! `quotient` in each rounding mode against exact integer division, which
//! shares nothing with it.

use super::quotient;
use crate::atan2::exact::{Rng, normalized, round_integer};
use crate::rounding::{Downward, Nearest, Rounding, TowardZero, Upward};

/// The exact quotient `y / x` of two finite nonzero doubles, rounded.
fn reference<R: Rounding>(y: f64, x: f64) -> f64 {
    let ((my, ey), (mx, ex)) = (normalized(y), normalized(x));
    // my 2^70 / mx is between 2^69 and 2^71: more than 55 bits, so that one
    // more bit, set when the division leaves a remainder, stands for
    // everything below.
    let numerator = u128::from(my) << 70;
    let (q, rest) = (numerator / u128::from(mx), numerator % u128::from(mx));
    let m = q << 1 | u128::from(rest != 0);
    round_integer::<R>(
        m,
        ey - ex - 70 - 1,
        y.is_sign_negative() != x.is_sign_negative(),
    )
}

fn check<R: Rounding>(y: f64, x: f64, cases: &mut usize) {
    if y == 0.0 || x == 0.0 {
        return;
    }
    let want = reference::<R>(y, x);
    let got = quotient::<R>(y, x);
    assert!(
        got.to_bits() == want.to_bits(),
        "{:?}: {y:e} ({:#018x}) / {x:e} ({:#018x}) is {got:e} ({:#018x}), exact rounding {want:e} ({:#018x})",
        R::MODE,
        y.to_bits(),
        x.to_bits(),
        got.to_bits(),
        want.to_bits()
    );
    *cases += 1;
}

fn check_every_mode(y: f64, x: f64, cases: &mut usize) {
    check::<Nearest>(y, x, cases);
    check::<Upward>(y, x, cases);
    check::<Downward>(y, x, cases);
    check::<TowardZero>(y, x, cases);
}

/// A random finite nonzero double of exponent field in `fields`.
fn random(rng: &mut Rng, fields: (u64, u64)) -> f64 {
    let field = fields.0 + rng.next() % (fields.1 - fields.0 + 1);
    let sign = rng.next() & 1 << 63;
    f64::from_bits(sign | field << 52 | rng.next() & ((1 << 52) - 1))
}

#[test]
fn quotients_are_rounded_exactly_in_every_mode() {
    let mut rng = Rng(0x7175_6f74_6965_6e74);
    let mut cases = 0;
    // Normal quotients, and quotients of operands from the whole range:
    // overflow, subnormal results and underflow to zero among them.
    for _ in 0..300_000 {
        let y = random(&mut rng, (1, 2046));
        let x = random(&mut rng, (1, 2046));
        check_every_mode(y, x, &mut cases);
    }
    // Operands of a similar size, where the quotient is about 1.
    for _ in 0..300_000 {
        let y = random(&mut rng, (1000, 1046));
        let x = random(&mut rng, (1000, 1046));
        check_every_mode(y, x, &mut cases);
    }
    // Subnormal operands, and results next to the subnormal range.
    for _ in 0..300_000 {
        let y = random(&mut rng, (0, 60));
        let x = random(&mut rng, (0, 2046));
        check_every_mode(y, x, &mut cases);
        let y = random(&mut rng, (0, 2046));
        let x = random(&mut rng, (0, 60));
        check_every_mode(y, x, &mut cases);
        // y/x near 2^-1074 and 2^-1022
        let x = random(&mut rng, (1000, 1046));
        let y = f64::from_bits(rng.next() % 4000);
        check_every_mode(y, x, &mut cases);
        check_every_mode(-y, x, &mut cases);
    }
    // Exact quotients (a factor with few bits), and their neighbors.
    for _ in 0..300_000 {
        let x = f64::from_bits(
            (1 + rng.next() % 2046) << 52 | (rng.next() >> 38) << 26 | (rng.next() >> 61),
        );
        let t = f64::from_bits(
            (1 + rng.next() % 2046) << 52 | (rng.next() >> 38) << 26 | (rng.next() >> 61),
        );
        let y = x * t;
        if y.is_finite() && y != 0.0 {
            check_every_mode(y, x, &mut cases);
            check_every_mode(f64::from_bits(y.to_bits() + 1), x, &mut cases);
            check_every_mode(f64::from_bits(y.to_bits() - 1), x, &mut cases);
        }
    }
    // Ties of the subnormal range: y a multiple of the least subnormal over a
    // power of two, with the quotient on a half of it.
    for k in 1..=64u64 {
        for e in -3..=3i32 {
            let x = libm::ldexp(1.0, e + 1);
            for m in [1u64, 3, 5, 7, 0x1f_ffff_ffff_ffff] {
                let y = f64::from_bits(m * k % (1 << 52));
                if y != 0.0 {
                    check_every_mode(y, x, &mut cases);
                    check_every_mode(-y, x, &mut cases);
                    check_every_mode(y, -x, &mut cases);
                }
            }
        }
    }
    // The operands of the zero, infinite and NaN cases: the same in every mode.
    let specials = [
        0.0,
        -0.0,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::from_bits(0x7ff8_0000_0000_0001),
        1.0,
        -3.0,
        f64::MAX,
        f64::from_bits(1),
    ];
    for &y in &specials {
        for &x in &specials {
            let nearest = y / x;
            for got in [
                quotient::<Nearest>(y, x),
                quotient::<Upward>(y, x),
                quotient::<Downward>(y, x),
                quotient::<TowardZero>(y, x),
            ] {
                if nearest.is_nan() {
                    assert!(got.is_nan(), "{y:e} / {x:e}");
                } else if y.is_finite() && x.is_finite() && y != 0.0 && x != 0.0 {
                    // a finite quotient: checked below
                } else {
                    assert_eq!(got.to_bits(), nearest.to_bits(), "{y:e} / {x:e}");
                }
            }
        }
    }
    for &y in &specials {
        for &x in &specials {
            if y.is_finite() && x.is_finite() && y != 0.0 && x != 0.0 {
                check_every_mode(y, x, &mut cases);
            }
        }
    }
    println!(
        "atan2 quotient: {} quotients rounded exactly in each of four modes",
        cases / 4
    );
}
