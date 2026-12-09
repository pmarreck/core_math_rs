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

/// Whether the staged path applies to `x`: the normal range, not an argument
/// the accurate path is never called for (the tiny ones, the integers 0 to
/// 22) and not one the staged path leaves to the emulation by design (the
/// arguments for which `jt` is 0: |x| below about 3.7e-5).
fn applies(x: f64) -> bool {
    x.to_bits() < NORMAL
        && x.abs() > 4e-5
        && !(x == x.trunc() && (0.0..=22.0).contains(&x))
        && x.abs() < 309.0
}

#[test]
fn the_staged_path_equals_the_emulation_wherever_it_answers() {
    let mut rng = Rng(0x5eed);
    let (mut total, mut answered) = (0usize, 0usize);
    for i in 0..300_000 {
        // The arguments of the benchmark, the fast path's whole range, the
        // neighborhood of 0 where 10^x is within a few ulps of 1, and the
        // neighborhood of the integers (powers of ten, which are exact up to 22).
        let x = match i % 4 {
            0 => -10.0 + 20.0 * rng.unit(),
            1 => -307.6 + 615.0 * rng.unit(),
            2 => (rng.unit() - 0.5) * 1e-3,
            _ => (rng.next() % 600) as f64 - 300.0 + (rng.unit() - 0.5) * 2e-4,
        };
        if !applies(x) {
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
    // The database's arguments are those where 10^x is within 2^-104 of a
    // double or a midpoint; the staged path must leave the first kind to the
    // emulation and agree on the second.
    let mut near_double = 0;
    for bits in DB {
        for step in -40i64..=40 {
            let x = f64::from_bits(bits.wrapping_add_signed(step));
            if !applies(x) {
                continue;
            }
            if check_all(x) < 3 {
                near_double += 1;
            }
        }
    }
    assert!(near_double > 0, "no argument was left to the emulation");
}

/// At scale, in release: `cargo test --release -- --ignored staged_at_scale
/// --nocapture`: the staged path equals the emulation wherever it answers,
/// on 20 million arguments in each directed mode.
#[test]
#[ignore]
fn staged_at_scale() {
    let mut rng = Rng(0xfeed);
    let (mut total, mut answered) = (0u64, 0u64);
    for i in 0..20_000_000u64 {
        let x = if i % 2 == 0 {
            -10.0 + 20.0 * rng.unit()
        } else {
            -307.6 + 615.0 * rng.unit()
        };
        if !applies(x) {
            continue;
        }
        total += 3;
        answered += check_all(x) as u64;
    }
    println!("answered {answered} of {total}");
    assert!(answered * 1000 > total * 999);
}
