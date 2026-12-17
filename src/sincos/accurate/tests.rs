use super::sincos_large_accurate;
use crate::rounding::RoundingMode;
use crate::{Downward, Nearest, Rounding, TowardZero, Upward, cos, sin_with, sincos_with};

/// The four arguments of `exceptions` are decided by the fast path, so
/// `sincos` never sends them here and the oracle comparison cannot see
/// `exceptions`; this path alone must round their cosines as `sincos_with`
/// does (which the oracle holds to the C), in every mode.
fn exceptions_in<R: Rounding>() {
    for bits in [
        0x3e88000000000009u64,
        0x3e98000000000024,
        0x3ea8000000000090,
        0x3eb20000000000f3,
    ] {
        for x in [f64::from_bits(bits), -f64::from_bits(bits)] {
            assert_eq!(
                sincos_large_accurate::<R>(x, false, true).1.to_bits(),
                sincos_with::<R>(x).1.to_bits(),
                "the accurate path rounds the cosine of {x:e} wrongly"
            );
        }
    }
}

#[test]
fn exceptions_are_rounded_correctly() {
    exceptions_in::<Nearest>();
    exceptions_in::<Upward>();
    exceptions_in::<Downward>();
    exceptions_in::<TowardZero>();
}

/// The pair is the sine and the cosine of the port's own `sin_with` and
/// `cos` (which has no other mode than nearest), bit for bit: on every range of the function
/// (tiny, small, moderate, large, huge, special values) and on pseudo-random
/// bit patterns.
fn pair_matches_in<R: Rounding>() {
    let mut state = 0x434f_5245_4d41_5448u64;
    let mut next = || {
        state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    };
    let fixed = [
        0u64,
        1,
        0x3e3f_ffff_ffff_ffff,
        0x3e40_0000_0000_0000,
        0x3ef0_0000_0000_0000,
        0x41df_ffff_ffff_ffff,
        0x41e0_0000_0000_0000,
        0x7fef_ffff_ffff_ffff,
        0x7ff0_0000_0000_0000,
        0x7ff4_0000_0000_0000,
        0x7ff8_0000_0000_0000,
    ];
    let random = (0..300_000).map(|i| {
        let bits = next();
        // Concentrate on the exponents where the paths change.
        if i % 2 == 0 {
            (bits & !(0x7ffu64 << 52)) | ((0x3e0 + (next() % 0x60)) << 52)
        } else {
            bits
        }
    });
    for bits in fixed.into_iter().chain(random) {
        for x in [f64::from_bits(bits), -f64::from_bits(bits)] {
            let (s, c) = sincos_with::<R>(x);
            let want_s = sin_with::<R>(x);
            // The cosine of the port has no rounding modes: only nearest compares.
            let want_c = if R::MODE == RoundingMode::Nearest {
                cos(x)
            } else {
                c
            };
            let same = |a: f64, b: f64| a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan());
            assert!(
                same(s, want_s) && same(c, want_c),
                "sincos of {x:e} ({:#018x}) is ({s:e}, {c:e}), sin and cos give ({want_s:e}, {want_c:e})",
                x.to_bits()
            );
        }
    }
}

#[test]
fn pair_is_sin_and_cos_in_every_mode() {
    pair_matches_in::<Nearest>();
    pair_matches_in::<Upward>();
    pair_matches_in::<Downward>();
    pair_matches_in::<TowardZero>();
}
