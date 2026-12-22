//! Compare the public directed result, including the fast path, with the
//! operation-by-operation emulation of the accurate path.

use super::*;
use crate::exp_with;
use crate::rounding::{Downward, TowardZero, Upward};

/// splitmix64.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }
}

fn check<R: Rounding>(x: f64) {
    let result = exp_with::<R>(x);
    let expected = emulated_in::<R>(x);
    assert_eq!(
        result.to_bits(),
        expected.to_bits(),
        "{:?} at x={:#018x}",
        R::MODE,
        x.to_bits()
    );
}

fn check_all(x: f64) {
    check::<Upward>(x);
    check::<Downward>(x);
    check::<TowardZero>(x);
}

#[test]
fn directed_results_match_the_accurate_path() {
    let mut rng = Rng(0x5eed);
    let mut checked = 0;
    for i in 0..300_000 {
        // The arguments of the benchmark, the fast path's whole range, and
        // the neighborhood of 0 where exp(x) is within a few ulps of 1.
        let x = match i % 3 {
            0 => -10.0 + 20.0 * rng.unit(),
            1 => -708.0 + 1417.0 * rng.unit(),
            _ => (rng.unit() - 0.5) * 1e-3,
        };
        if x.abs() <= f64::from_bits(0x3c90_0000_0000_0000) {
            continue;
        }
        check_all(x);
        checked += 1;
    }
    assert_eq!(checked, 300_000);
}

#[test]
fn the_cases_of_the_database_and_their_neighbors() {
    let mut checked = 0;
    for entry in DB {
        for step in -40i64..=40 {
            let x = f64::from_bits(entry[0].to_bits().wrapping_add_signed(step));
            check_all(x);
            checked += 1;
        }
    }
    assert_eq!(checked, 1_701);
}

/// Check 20 million draws in each directed mode in the release build.
#[test]
#[ignore]
fn directed_at_scale() {
    let mut rng = Rng(0xfeed);
    let (mut checked, mut worst) = (0, 0.0f64);
    for i in 0..20_000_000u64 {
        let x = if i % 2 == 0 {
            -10.0 + 20.0 * rng.unit()
        } else {
            -708.0 + 1417.0 * rng.unit()
        };
        check_all(x);
        checked += 1;
        let (nh, nl, _) = double_double::<Nearest>(x);
        let (uh, ul, _) = double_double::<Upward>(x);
        worst = worst.max((((nh - uh) + (nl - ul)) / nh).abs());
    }
    println!(
        "checked {checked} inputs; worst relative difference of the double-doubles 2^{:.1}",
        worst.log2()
    );
    assert!(checked >= 19_000_000);
}
