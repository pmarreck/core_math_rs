//! The staged accurate path (round-to-nearest double-double, rounded by the
//! sign of its tail) against the C's accurate path emulated operation by
//! operation, which it must equal wherever it answers.

use super::*;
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

/// Checks `x` in the mode and says whether the staged path answered.
fn check<R: Rounding>(x: f64) -> bool {
    match staged::<R>(x) {
        Some(r) => {
            let want = emulated_in::<R>(x);
            assert!(
                r.to_bits() == want.to_bits(),
                "{:?}: x {:#018x}: staged {:#018x}, emulated {:#018x}",
                R::MODE,
                x.to_bits(),
                r.to_bits(),
                want.to_bits()
            );
            true
        }
        None => false,
    }
}

fn check_all(x: f64) -> usize {
    usize::from(check::<Upward>(x))
        + usize::from(check::<Downward>(x))
        + usize::from(check::<TowardZero>(x))
}

#[test]
fn the_staged_path_equals_the_emulation_wherever_it_answers() {
    let mut rng = Rng(0x5eed);
    let (mut total, mut answered) = (0usize, 0usize);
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
        total += 3;
        answered += check_all(x);
    }
    assert!(
        answered * 1000 > total * 999,
        "answered {answered} of {total}"
    );
}

#[test]
fn the_cases_of_the_database_and_their_neighbors() {
    // The database's arguments are those where exp(x) is within 2^-104 of a
    // double or a midpoint; the staged path must leave the first kind to the
    // emulation and agree on the second.
    let mut near_double = 0;
    for entry in DB {
        for step in -40i64..=40 {
            let x = f64::from_bits(entry[0].to_bits().wrapping_add_signed(step));
            if check_all(x) < 3 {
                near_double += 1;
            }
        }
    }
    assert!(near_double > 0, "no argument was left to the emulation");
}

/// At scale, in release: `cargo test --release -- --ignored staged_at_scale
/// --nocapture`. Also reports the largest difference between the
/// double-doubles of round-to-nearest and of the emulated modes, which are
/// two evaluations of the same value, relative to it.
#[test]
#[ignore]
fn staged_at_scale() {
    let mut rng = Rng(0xfeed);
    let (mut total, mut answered, mut worst) = (0u64, 0u64, 0.0f64);
    for i in 0..20_000_000u64 {
        let x = if i % 2 == 0 {
            -10.0 + 20.0 * rng.unit()
        } else {
            -708.0 + 1417.0 * rng.unit()
        };
        total += 3;
        answered += check_all(x) as u64;
        let (nh, nl, _) = double_double::<Nearest>(x);
        let (uh, ul, _) = double_double::<Upward>(x);
        worst = worst.max((((nh - uh) + (nl - ul)) / nh).abs());
    }
    println!(
        "answered {answered} of {total}; worst relative difference of the double-doubles 2^{:.1}",
        worst.log2()
    );
    assert!(answered * 1000 > total * 999);
}
