//! `dint_tod` in each rounding mode against exact integer rounding, which
//! shares nothing with it.

use super::*;
use crate::rounding::{Downward, Nearest, TowardZero, Upward, overflow};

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

/// The value `(hi/2^64 + lo/2^128) 2^ex` (hi has its top bit set) rounded to a
/// double in the mode, from its 128-bit integer: the 53 upper bits are kept
/// and the rest rounds. Nothing here is the C's arithmetic. Only results of
/// the normal range are covered (ex from -1021): for a subnormal one the C
/// rounds twice (its `subnormalize_dint` at the 53-bit position, then the
/// final product at 2^-1074), which is not the exact rounding this reference
/// computes; no result of `tan` is subnormal (|tan(x)| is at least 2^-27 where
/// the accurate path runs), so that branch is a literal translation of the
/// C that no test reaches.
fn reference<R: Rounding>(hi: u64, lo: u64, ex: i64, negative: bool) -> f64 {
    let m = u128::from(hi) << 64 | u128::from(lo);
    // The number of low bits that do not fit (the value is in [2^(ex-1), 2^ex)).
    let k = 75;
    let (q, rem) = (m >> k, m & ((1u128 << k) - 1));
    let half = 1u128 << (k - 1);
    let round_up = match R::MODE {
        RoundingMode::Nearest => rem > half || (rem == half && q & 1 == 1),
        RoundingMode::Upward => rem != 0 && !negative,
        RoundingMode::Downward => rem != 0 && negative,
        RoundingMode::TowardZero => false,
    };
    let q = q + u128::from(round_up);
    let sign = u64::from(negative) << 63;
    // q has 53 bits, or 2^53 after a carry.
    let (q, ex) = if q == 1 << 53 {
        (1u128 << 52, ex + 1)
    } else {
        (q, ex)
    };
    if ex > 1024 {
        return overflow::<R>(negative);
    }
    let field = (ex - 1 + 1023) as u64;
    f64::from_bits(sign | field << 52 | (q as u64 & ((1 << 52) - 1)))
}

fn dint_tod_is_exact_rounding<R: Rounding>(seed: u64) {
    let mut rng = Rng(seed);
    let mut cases = 0;
    for _ in 0..400_000 {
        let ex = match rng.next() % 4 {
            // Normal results, over the range of the doubles.
            0 | 1 => -1021 + (rng.next() % 2046) as i64,
            // The least normal binades.
            2 => -1021 + (rng.next() % 4) as i64,
            // The largest binade, where the carry overflows.
            _ => 1024,
        };
        let hi = rng.next() | 1 << 63;
        // The low bits that decide: exactly half, just above or below it, zero, all ones.
        let lo = match rng.next() % 6 {
            0 => 0,
            1 => u64::MAX,
            2 => 1,
            _ => rng.next(),
        };
        let hi = match rng.next() % 6 {
            // Round bit and the bits below it as the tie or its neighbors, and the carry.
            0 => (hi & !0x7ff) | 0x400,
            1 => hi | 0x7ff,
            2 => hi & !0x7ff,
            _ => hi,
        };
        // The exact tie, half of the time.
        let (hi, lo) = if rng.next() % 2 == 0 {
            let m = (u128::from(hi) << 64 | u128::from(lo)) & !((1u128 << 75) - 1) | 1u128 << 74;
            ((m >> 64) as u64, m as u64)
        } else {
            (hi, lo)
        };
        let negative = rng.next() & 1 == 1;
        let a = d(hi, lo, ex, u64::from(negative));
        assert_eq!(
            dint_tod::<R>(&a).to_bits(),
            reference::<R>(hi, lo, ex, negative).to_bits(),
            "hi {hi:#x} lo {lo:#x} ex {ex} negative {negative}"
        );
        cases += 1;
    }
    assert_eq!(cases, 400_000);
}

#[test]
fn dint_tod_rounds_to_nearest_as_the_integers_do() {
    dint_tod_is_exact_rounding::<Nearest>(1);
}

#[test]
fn dint_tod_rounds_upward_as_the_integers_do() {
    dint_tod_is_exact_rounding::<Upward>(2);
}

#[test]
fn dint_tod_rounds_downward_as_the_integers_do() {
    dint_tod_is_exact_rounding::<Downward>(3);
}

#[test]
fn dint_tod_rounds_toward_zero_as_the_integers_do() {
    dint_tod_is_exact_rounding::<TowardZero>(4);
}
