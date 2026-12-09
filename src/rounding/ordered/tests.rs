//! The two sums against `round_sum`, the sum in the mode from TwoSum's exact
//! error, which the tests of the rounding module hold against the exact sum.

use super::super::tests::Rng;
use super::super::{Downward, Nearest, Rounding, TowardZero, Upward, round_sum};
use super::{below_half_gap, round_sum_biased, round_sum_ordered};

/// The distance of the exact `a + b` to the nearest double: the error of the
/// sum to nearest, which TwoSum gives exactly.
fn distance_to_grid(a: f64, b: f64) -> f64 {
    let s = a + b;
    let z = s - a;
    ((a - (s - z)) + (b - z)).abs()
}

/// The gap between doubles in the binade of a normal `a`.
fn gap(a: f64) -> f64 {
    f64::from_bits(a.abs().to_bits() & (0x7ff << 52)) * f64::from_bits(0x3cb0_0000_0000_0000)
}

/// A double in the middle of a binade (away from its ends by 2^-30 of it),
/// of either sign, and a `b` that puts the sum near the grid or anywhere: a
/// few gaps plus an offset of any scale from zero to a gap, or up to 2^20 gaps.
fn input(rng: &mut Rng) -> (f64, f64) {
    let exponent = 1023 - 400 + (rng.next() % 800);
    let fraction = (1 << 22) + rng.next() % ((1 << 52) - (1 << 23));
    let sign = rng.next() & 1;
    let a = f64::from_bits(sign << 63 | exponent << 52 | fraction);
    let g = gap(a);
    let b = match rng.next() % 4 {
        // a whole number of gaps: the sum is a double
        0 => (rng.next() % 9) as f64 * g - 4.0 * g,
        // a few gaps, off by an offset from 2^-120 of a gap to a gap
        1 => {
            let offset = g
                * f64::from_bits((1023 - (rng.next() % 120)) << 52)
                * if rng.next() & 1 == 0 { 1.0 } else { -1.0 };
            (rng.next() % 9) as f64 * g - 4.0 * g + offset
        }
        // half a gap off, the ties of round-to-nearest
        2 => (rng.next() % 9) as f64 * g - 4.0 * g + 0.5 * g,
        // anywhere within 2^20 gaps
        _ => {
            let fraction = rng.next() >> 12;
            let b = f64::from_bits((1023 + (rng.next() % 20)) << 52 | fraction) * g;
            if rng.next() & 1 == 0 { b } else { -b }
        }
    };
    (a, b)
}

fn check_biased<R: Rounding>(a: f64, b: f64) -> bool {
    let result = round_sum_biased::<R>(a, b, below_half_gap(a));
    let wanted = round_sum::<R>(a, b);
    if result.to_bits() == wanted.to_bits() {
        return true;
    }
    let slack = f64::from_bits(0x3ca0_0000_0000_0000) * (b.abs() + gap(a));
    assert!(
        distance_to_grid(a, b) <= slack,
        "{:?}: {a:e} + {b:e} is {result:e}, not {wanted:e}, with the sum {:e} from a double (slack {slack:e})",
        R::MODE,
        distance_to_grid(a, b)
    );
    false
}

#[test]
fn the_biased_sum_is_the_mode_s_except_within_its_slack_of_a_double() {
    let mut rng = Rng(0x0b1a_5ed5_0000_0001);
    let mut missed = [0u32; 3];
    for _ in 0..2_000_000 {
        let (a, b) = input(&mut rng);
        missed[0] += u32::from(!check_biased::<Upward>(a, b));
        missed[1] += u32::from(!check_biased::<Downward>(a, b));
        missed[2] += u32::from(!check_biased::<TowardZero>(a, b));
        assert_eq!(
            round_sum_biased::<Nearest>(a, b, below_half_gap(a)).to_bits(),
            (a + b).to_bits()
        );
    }
    // The inputs put a quarter of the sums on the grid and another quarter
    // near it, so some fall in the slack (the result then is the neighbor);
    // most of the misses are the sums on the grid whose `b + bias` rounds.
    println!(
        "biased-sum misses within the slack: upward {} downward {} toward-zero {}",
        missed[0], missed[1], missed[2]
    );
}

#[test]
fn the_biased_sum_far_from_the_grid_is_the_mode_s() {
    // An exact sum a quarter of a gap from the grid, outside the slack, in
    // every binade of the contract: the result is the mode's.
    fn far<R: Rounding>(a: f64, b: f64) {
        let result = round_sum_biased::<R>(a, b, below_half_gap(a));
        assert_eq!(
            result.to_bits(),
            round_sum::<R>(a, b).to_bits(),
            "{:?}: {a:e} + {b:e}",
            R::MODE
        );
    }
    for exponent in 55..2046u64 {
        let a = f64::from_bits(exponent << 52 | 0x8_0000_0000_0123);
        let g = gap(a);
        for b in [
            0.25 * g,
            -0.25 * g,
            2.75 * g,
            -2.75 * g,
            0.75 * g,
            -0.75 * g,
        ] {
            for a in [a, -a] {
                far::<Upward>(a, b);
                far::<Downward>(a, b);
                far::<TowardZero>(a, b);
            }
        }
    }
}

#[test]
fn the_biased_sum_of_a_double_and_zero_is_the_double() {
    // b = 0: b + bias is the bias exactly, below half a gap.
    for bits in [
        0x3ff0_0000_0000_0001u64,
        0x3fff_ffff_ffff_fffe,
        0x4000_0000_0000_0123,
        0x0370_0000_0000_0001,
    ] {
        for a in [f64::from_bits(bits), -f64::from_bits(bits)] {
            let beta = below_half_gap(a);
            assert_eq!(round_sum_biased::<Upward>(a, 0.0, beta), a);
            assert_eq!(round_sum_biased::<Downward>(a, 0.0, beta), a);
            assert_eq!(round_sum_biased::<TowardZero>(a, 0.0, beta), a);
        }
    }
}

#[test]
fn below_half_gap_is_just_below_half_the_gap() {
    for bits in [
        0x3ff0_0000_0000_0000u64,
        0x3ff8_0000_0000_0000,
        0x7fef_ffff_ffff_ffff,
        0x0370_0000_0000_0000,
        0xbff4_0000_0000_0000,
    ] {
        let a = f64::from_bits(bits);
        let half = gap(a) * 0.5;
        let beta = below_half_gap(a);
        assert!(
            beta < half && beta.next_up() == half,
            "{a:e}: {beta:e} against {half:e}"
        );
    }
}

#[test]
fn the_ordered_sum_is_the_mode_s() {
    let mut rng = Rng(0x0b1a_5ed5_0000_0002);
    for _ in 0..1_000_000 {
        let (a, b) = input(&mut rng);
        if a.abs() < b.abs() {
            continue;
        }
        assert_eq!(
            round_sum_ordered::<Upward>(a, b).to_bits(),
            round_sum::<Upward>(a, b).to_bits()
        );
        assert_eq!(
            round_sum_ordered::<Downward>(a, b).to_bits(),
            round_sum::<Downward>(a, b).to_bits()
        );
        assert_eq!(
            round_sum_ordered::<TowardZero>(a, b).to_bits(),
            round_sum::<TowardZero>(a, b).to_bits()
        );
        assert_eq!(
            round_sum_ordered::<Nearest>(a, b).to_bits(),
            (a + b).to_bits()
        );
    }
}
