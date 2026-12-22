//! Compare the public directed result, including the fast path, with the
//! operation-by-operation emulation of the accurate path.

use super::*;
use crate::expm1_with;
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

fn is_small(x: f64) -> bool {
    x.abs() < 0.25
}

fn emulated<R: Rounding>(x: f64) -> f64 {
    if is_small(x) {
        emulated_small::<R>(x)
    } else {
        emulated_large::<R>(x)
    }
}

fn check<R: Rounding>(x: f64) {
    let result = expm1_with::<R>(x);
    let expected = emulated::<R>(x);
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

/// Whether the accurate path is called for `x`: not a tiny argument, and not
/// one of the saturation toward -1.
fn applies(x: f64) -> bool {
    x.abs() >= f64::from_bits(0x3ca0_0000_0000_0000) && x > -37.4 && x < 700.0
}

#[test]
fn directed_results_match_the_accurate_path() {
    let mut rng = Rng(0x5eed);
    let mut checked = 0;
    for i in 0..300_000 {
        // The arguments of the benchmark, the fast path's whole range, the
        // neighborhood of 0 where e^x - 1 is about x.
        let x = match i % 4 {
            0 => -10.0 + 20.0 * rng.unit(),
            1 => -37.4 + 740.0 * rng.unit(),
            2 => (rng.unit() - 0.5) * 0.5,
            _ => (rng.unit() - 0.5) * 1e-3,
        };
        if !applies(x) {
            continue;
        }
        check_all(x);
        checked += 1;
    }
    assert_eq!(checked, 299_736);
}

#[test]
fn the_cases_of_the_database_and_their_neighbors() {
    let mut checked = 0;
    for bits in DB {
        for step in -40i64..=40 {
            let x = f64::from_bits(bits.wrapping_add_signed(step));
            if !applies(x) {
                continue;
            }
            check_all(x);
            checked += 1;
        }
    }
    assert_eq!(checked, 3_078);
}

/// Check 20 million draws in each directed mode in the release build.
#[test]
#[ignore]
fn directed_at_scale() {
    let mut rng = Rng(0xfeed);
    let mut checked = 0;
    for i in 0..20_000_000u64 {
        let x = if i % 2 == 0 {
            -1.0 + 2.0 * rng.unit()
        } else {
            -37.4 + 740.0 * rng.unit()
        };
        if !applies(x) {
            continue;
        }
        check_all(x);
        checked += 1;
    }
    println!("checked {checked} inputs");
    assert!(checked >= 19_000_000);
}
