//! The C's approximation and second iteration, operation by operation.

use super::*;
use crate::cbrt::decode;
use crate::rounding::RoundingMode;
use crate::rounding::{Downward, Nearest, TowardZero, Upward};

/// The digests (FNV-1a style, over the bits of `y1`, `dy` and the result, in order) of the C's
/// `cr_cbrt` under `fesetround` on the 20000 arguments of `generated`, for the four modes (nearest,
/// downward, upward, toward zero): `cbrt-pair-patched digest 20000` of `.evidence/audit-accurate/c-cbrt`,
/// the pinned C with two lines patched to record `y1` and `dy`; and with the second iteration forced on
/// (`cbrt-pair-forced`), which the C's test asks for on about 2^-22 of the arguments.
const C_DIGESTS: [u64; 4] = [
    0x8ee7d3cb50587efc,
    0xa5b38d020b034e65,
    0x051ddcbe50543dc4,
    0x7e088aa25c286c32,
];
const C_DIGESTS_FORCED: [u64; 4] = [
    0xd51ab8fc9a68939a,
    0xe26badf77933873d,
    0xfc10a70e9bd13e35,
    0xdc366f17acdbb523,
];

/// An argument: a random sign, exponent field (a sixteenth of them subnormal) and significand.
fn generated(state: &mut u64) -> f64 {
    let mut next = || {
        *state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = *state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    };
    let (r1, r2) = (next(), next());
    let mut field = 1 + (r1 >> 8) % 2046;
    let mut mantissa = r2 & ((1 << 52) - 1);
    if (r1 >> 4) & 15 == 0 {
        field = 0;
        mantissa = mantissa.max(1);
    }
    f64::from_bits((r1 & 1) << 63 | field << 52 | mantissa)
}

/// The C's index of the mode: 0 nearest, 1 downward, 2 upward, 3 toward zero.
fn index<R: Rounding>() -> usize {
    match R::MODE {
        RoundingMode::Nearest => 0,
        RoundingMode::Downward => 1,
        RoundingMode::Upward => 2,
        RoundingMode::TowardZero => 3,
    }
}

fn digests(always_second: bool) -> [u64; 4] {
    fn digest<R: Rounding>(always_second: bool) -> u64 {
        let fold = |h: u64, v: f64| (h ^ v.to_bits()).wrapping_mul(0x100_0000_01b3);
        let mut state = 0x6362_7274_702d_7061_u64;
        let mut h = 0xcbf2_9ce4_8422_2325_u64;
        for _ in 0..20_000 {
            let x = generated(&mut state);
            let decoded = decode(x, index::<R>()).unwrap();
            let (y1, dy, result) = exact::<R>(&decoded, always_second);
            h = fold(fold(fold(h, y1), dy), result);
        }
        h
    }
    [
        digest::<Nearest>(always_second),
        digest::<Downward>(always_second),
        digest::<Upward>(always_second),
        digest::<TowardZero>(always_second),
    ]
}

/// Every operation of the C in the mode: `y1`, `dy` and the result of the C's own tests (the second
/// iteration where the first one's test asks for it), bit for bit, in every mode.
#[test]
fn the_digest_of_the_c_s_computation_in_every_mode_is_the_c_s() {
    assert_eq!(digests(false), C_DIGESTS);
}

/// The same with the second iteration forced on, which it is on a few arguments in a million only.
#[test]
fn the_digest_of_the_second_iteration_in_every_mode_is_the_c_s() {
    assert_eq!(digests(true), C_DIGESTS_FORCED);
}

/// The result of `exact` is `cbrt_with`'s: the fast path and the emulation are the same function of
/// the argument (the fast path's results, where the emulation is not what ran, agree with it).
#[test]
fn the_exact_result_is_the_functions() {
    fn check<R: Rounding>() {
        let mut state = 0x6362_7274_702d_7061_u64;
        for _ in 0..20_000 {
            let x = generated(&mut state);
            let decoded = decode(x, index::<R>()).unwrap();
            let (_, _, result) = exact::<R>(&decoded, false);
            let function = crate::cbrt_with::<R>(x);
            assert_eq!(result.to_bits(), function.to_bits(), "{x:e}");
        }
    }
    check::<Nearest>();
    check::<Downward>();
    check::<Upward>();
    check::<TowardZero>();
}
