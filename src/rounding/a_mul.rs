//! CORE-MATH's `a_mul` as the C runs it under `fesetround`: the product and
//! its remainder, each rounded in the mode. (The other error-free
//! transformations are in `dd.rs`.)

use super::{Rounding, round_fma, round_product};

/// The C's `a_mul(a, b)`: `hi = a * b` and `lo = fma(a, b, -hi)`, each
/// rounded in the mode. The remainder of a product rounded in any mode is a
/// double (for a product of at least 2^-969), so `lo` is exact and `hi + lo`
/// is `a * b`. With [`Nearest`](super::Nearest) it is the plain pair.
#[inline(always)]
pub(crate) fn a_mul_in<R: Rounding>(a: f64, b: f64) -> (f64, f64) {
    let hi = round_product::<R>(a, b);
    (hi, round_fma::<R>(a, b, -hi))
}

#[cfg(test)]
mod tests {
    use super::super::tests::{Rng, bits_of, reference, split};
    use super::super::{Downward, Nearest, RoundingMode, TowardZero, Upward};
    use super::*;

    /// A double of magnitude 2^-40 to 2^40, either sign.
    fn operand(rng: &mut Rng) -> f64 {
        let bits = (0x3ff - 40 + rng.next() % 81) << 52 | rng.next() & ((1 << 52) - 1);
        f64::from_bits(bits | (rng.next() & 1) << 63)
    }

    /// `hi` is the exact product rounded in the mode and `lo` is exactly what
    /// remains (`hi + lo` is the product), in every mode.
    fn a_mul_is_exact<R: Rounding>(seed: u64) {
        let mut rng = Rng(seed);
        for _ in 0..100_000 {
            let (a, b) = (operand(&mut rng), operand(&mut rng));
            let ((ma, qa), (mb, qb)) = (split(a), split(b));
            let product = ma * mb;
            let want = reference(product, qa + qb, R::MODE);
            let (hi, lo) = a_mul_in::<R>(a, b);
            assert_eq!(
                hi.to_bits(),
                want.to_bits(),
                "{} * {}",
                bits_of(a),
                bits_of(b)
            );
            // The remainder as integers: the product minus `hi`, both at 2^(qa + qb).
            let (mh, qh) = split(hi);
            let remainder = product - (mh << (qh - (qa + qb)));
            if remainder == 0 {
                assert_eq!(lo, 0.0, "{} * {}", bits_of(a), bits_of(b));
            } else {
                let (ml, ql) = split(lo);
                let expected = reference(remainder, qa + qb, RoundingMode::Nearest);
                assert_eq!(
                    lo.to_bits(),
                    expected.to_bits(),
                    "{} * {}",
                    bits_of(a),
                    bits_of(b)
                );
                assert_eq!(
                    ml << (ql - (qa + qb)),
                    remainder,
                    "{} * {}",
                    bits_of(a),
                    bits_of(b)
                );
            }
        }
    }

    #[test]
    fn a_mul_gives_the_product_and_its_remainder_in_every_mode() {
        a_mul_is_exact::<Nearest>(1);
        a_mul_is_exact::<Upward>(2);
        a_mul_is_exact::<Downward>(3);
        a_mul_is_exact::<TowardZero>(4);
    }
}
