//! The vector families of exp2's rounding step: `exp2_eps` (the C's test
//! `c_test` at exp2's `PAIR_EPS` and at its `EPS`, src/exp2/mod.rs) and
//! `exp2_fast` (round_pair at `PAIR_EPS` against the C's test at `EPS`: the
//! two calls of `exp2_in`).
//!
//! A line is the mode, the bits of `fh` and `fl`, and the values the code
//! computes there: for each call whether it gives a result (the names of the
//! lemmas' definitions: `passes_pair` and `passes_c` for `c_test` at
//! `PAIR_EPS` and `EPS`, `some` for round_pair) and, when it does, the
//! result's bits (`result_pair`, `result_c`, `ub`, `c_lb`). The lemmas of
//! tests/proofs (exp2_eps_*.smt2 and exp2_fast_*.smt2) state the same sums;
//! the proof check holds each line to their definitions, and the tests here
//! hold each line to the code and to the claim the lemmas prove.

use super::{Rng, check, mode_of, offset};
use crate::exp2::{EPS, PAIR_EPS};
use crate::rounding::{Downward, Rounding, RoundingMode, TowardZero, Upward, c_test, round_pair};

const EXP2_EPS: &str = include_str!("../../tests/proofs/vectors/exp2_eps.txt");
const EXP2_FAST: &str = include_str!("../../tests/proofs/vectors/exp2_fast.txt");

fn term(name: &str, result_name: &str, result: Option<f64>) -> String {
    match result {
        Some(r) => format!("{name}=true {result_name}={:016x}", r.to_bits()),
        None => format!("{name}=false"),
    }
}

fn values_in<R: Rounding>(family: &str, fh: f64, fl: f64) -> Option<String> {
    let at_eps = c_test::<R>(fh, fl, EPS);
    match family {
        "exp2_eps" => {
            let at_pair_eps = c_test::<R>(fh, fl, PAIR_EPS);
            Some(format!(
                "{} {}",
                term("passes_pair", "result_pair", at_pair_eps),
                term("passes_c", "result_c", at_eps)
            ))
        }
        "exp2_fast" => Some(format!(
            "{} {}",
            term("some", "ub", round_pair::<R>(fh, fl, PAIR_EPS)),
            term("passes_c", "c_lb", at_eps)
        )),
        _ => None,
    }
}

/// What a family computes on `args` (`fh` and `fl` as bits), the values that
/// end a vector line; `None` for another family.
pub(super) fn values(family: &str, mode: RoundingMode, args: &[u64]) -> Option<String> {
    let &[fh, fl] = args else {
        return None;
    };
    let (fh, fl) = (f64::from_bits(fh), f64::from_bits(fl));
    match mode {
        RoundingMode::Upward => values_in::<Upward>(family, fh, fl),
        RoundingMode::Downward => values_in::<Downward>(family, fh, fl),
        RoundingMode::TowardZero => values_in::<TowardZero>(family, fh, fl),
        RoundingMode::Nearest => None,
    }
}

/// A number in [0, 1).
fn unit(rng: &mut Rng) -> f64 {
    (rng.next() >> 11) as f64 / (1u64 << 53) as f64
}

/// The pairs of both families. `fh` is in the middle of [1, 2) that round_pair
/// takes, near either end of it, in the binades about it, or of any exponent
/// (either sign). `fl` is a few gaps of `fh` from `fh`'s grid, plus an offset
/// `d` of the size of the two bounds: where the interval `fl` +- eps meets a
/// double of the grid, the C's test fails at an eps and passes at a smaller
/// one, so `d` is taken below `EPS`, between `EPS` and `PAIR_EPS` (where the
/// two disagree), around `PAIR_EPS`, above it, and at random; then the special
/// values and the ends of the range.
fn pairs() -> Vec<(f64, f64)> {
    let mut rng = Rng(0x6578_7032_5f65_7073);
    let margin = f64::from_bits(0x3f40_0000_0000_0000);
    let ends = [(1.0 + margin).to_bits(), (2.0 - margin).to_bits()];
    let mut pairs: Vec<(f64, f64)> = Vec::new();
    for _ in 0..400 {
        let sign = if rng.next() % 4 == 0 { 1u64 << 63 } else { 0 };
        let fh = match rng.next() % 8 {
            0 => f64::from_bits(ends[(rng.next() % 2) as usize] - 2 + rng.next() % 5),
            1 | 2 => f64::from_bits(sign | (1015 + rng.next() % 17) << 52 | rng.next() >> 12),
            3 => f64::from_bits(sign | (1 + rng.next() % 2046) << 52 | rng.next() >> 12),
            _ => f64::from_bits(sign | 0x3ff0_0000_0000_0000 | rng.next() >> 12),
        };
        let field = fh.to_bits() >> 52 & 0x7ff;
        let gap = f64::from_bits(field.saturating_sub(52).max(1) << 52);
        let near = ((rng.next() % 7) as f64 - 3.0) * gap;
        let side = if rng.next() & 1 == 0 { 1.0 } else { -1.0 };
        let d = match rng.next() % 9 {
            0 => 0.0,
            1 => side * EPS * (0.5 + unit(&mut rng)),
            2..=4 => side * EPS * (0.995 + 0.12 * unit(&mut rng)),
            5 => side * PAIR_EPS * (0.995 + 0.01 * unit(&mut rng)),
            6 => side * PAIR_EPS * (1.5 + 2.5 * unit(&mut rng)),
            7 => offset(&mut rng, gap * 0.25),
            _ => side * EPS * (0.99 + 0.02 * unit(&mut rng)),
        };
        pairs.push((fh, near + d));
    }
    // inside round_pair's range (positive fh in [1, 2)), where it can give a result: fl off the
    // grid by more than its widened interval, or anywhere
    for _ in 0..200 {
        let fh = f64::from_bits(0x3ff0_0000_0000_0000 | rng.next() >> 12);
        let gap = f64::from_bits(0x3cb0_0000_0000_0000);
        let near = ((rng.next() % 7) as f64 - 3.0) * gap;
        let side = if rng.next() & 1 == 0 { 1.0 } else { -1.0 };
        let d = match rng.next() % 3 {
            0 => side * PAIR_EPS * (1.3 + 3.0 * unit(&mut rng)),
            1 => offset(&mut rng, gap * 0.25),
            _ => offset(&mut rng, 1e-3),
        };
        pairs.push((fh, near + d));
    }
    let b = f64::from_bits;
    pairs.extend([
        (f64::NAN, 0.0),
        (1.5, f64::NAN),
        (f64::INFINITY, 0.0),
        (f64::NEG_INFINITY, 1e-18),
        (1.5, f64::INFINITY),
        (1.5, f64::NEG_INFINITY),
        (0.0, 0.0),
        (-0.0, 0.0),
        (0.0, -0.0),
        (-0.0, -0.0),
        (b(1), 0.0),
        (0.0, -b(1)),
        (f64::MAX, b(0x7c90_0000_0000_0000)),
        (-f64::MAX, -b(0x7c90_0000_0000_0000)),
        (f64::MAX, -b(0x7c90_0000_0000_0000)),
        (f64::MIN_POSITIVE, EPS),
        (1.5, EPS),
        (1.5, -EPS),
        (1.5, PAIR_EPS),
        (1.5, -PAIR_EPS),
    ]);
    pairs
}

/// Prints the lines of both families (`write_vectors` in the parent).
pub(super) fn write(modes: &[&str]) {
    for (fh, fl) in pairs() {
        for family in ["exp2_eps", "exp2_fast"] {
            for mode in modes {
                let (hb, lb) = (fh.to_bits(), fl.to_bits());
                let values = values(family, mode_of(mode), &[hb, lb]).unwrap();
                println!("{family} {mode} {hb:016x} {lb:016x} {values}");
            }
        }
    }
}

/// The words of a line's values, by name.
fn named<'a>(line: &'a str, name: &str) -> Option<&'a str> {
    line.split(' ')
        .find_map(|word| word.strip_prefix(name)?.strip_prefix('='))
}

#[test]
fn the_exp2_eps_vectors_are_what_the_code_computes() {
    let (passing, failing) = check("exp2_eps", EXP2_EPS);
    assert!(
        passing >= 300 && failing >= 300,
        "exp2_eps vectors: {passing} where the test passes at PAIR_EPS, {failing} where it does not"
    );
    // the lemma's claim at each sampled line, and the lines where EPS settles what PAIR_EPS
    // declines (without them the vectors would not reach the step's distance)
    let mut between = 0;
    for line in EXP2_EPS.lines().filter(|line| !line.starts_with('#')) {
        if named(line, "passes_pair") == Some("true") {
            assert_eq!(named(line, "passes_c"), Some("true"), "{line}");
            assert_eq!(
                named(line, "result_c"),
                named(line, "result_pair"),
                "{line}"
            );
        } else if named(line, "passes_c") == Some("true") {
            between += 1;
        }
    }
    assert!(
        between >= 100,
        "exp2_eps vectors: {between} lines where only EPS passes"
    );
}

#[test]
fn the_exp2_fast_vectors_are_what_the_code_computes() {
    let (some, none) = check("exp2_fast", EXP2_FAST);
    assert!(
        some >= 300 && none >= 300,
        "exp2_fast vectors: {some} with a result from round_pair, {none} without"
    );
    // exp2's claim at each sampled line: where round_pair gives r, the C's test at EPS does
    for line in EXP2_FAST.lines().filter(|line| !line.starts_with('#')) {
        if named(line, "some") == Some("true") {
            assert_eq!(named(line, "passes_c"), Some("true"), "{line}");
            assert_eq!(named(line, "c_lb"), named(line, "ub"), "{line}");
        }
    }
}
