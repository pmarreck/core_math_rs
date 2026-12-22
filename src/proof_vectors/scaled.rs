//! The vector families of the scaled rounding test: `round_pair_scaled`
//! (src/rounding/scaled.rs) and sinpi's `scaled_test`, its form with each end
//! of the interval a fused multiply-add (src/sinpi/mod.rs).
//!
//! A line is the mode, the bits of `fh`, `fl` and `eps`, and whether the test
//! gives a result (`some` for round_pair_scaled, `gives` for scaled_test: the
//! names of the lemmas' definitions) and, when it does, the result's bits
//! (`ub`). The lemmas of tests/proofs state the same two sums and the same
//! conditions; the proof check holds each line to their definitions, and the
//! tests here hold each line to the code.

use super::{Rng, check, mode_of, offset};
use crate::rounding::scaled_fast::{FAST_EXP_SPAN, FAST_FL_BOUND, FAST_MIN_EPS, FAST_MIN_EXP};
use crate::rounding::{
    Downward, Rounding, RoundingMode, TowardZero, Upward, round_pair_scaled, round_pair_scaled_fast,
};
use crate::sinpi::scaled_test;

const ROUND_PAIR_SCALED: &str = include_str!("../../tests/proofs/vectors/round_pair_scaled.txt");
const ROUND_PAIR_SCALED_FAST: &str =
    include_str!("../../tests/proofs/vectors/round_pair_scaled_fast.txt");
const SCALED_TEST: &str = include_str!("../../tests/proofs/vectors/scaled_test.txt");

/// The check's least `eps` in units in the last place of `|fl|` + the half gap
/// (src/rounding/scaled.rs, `ULPS`).
const UNITS: f64 = 4.0;

fn line_of(term: &str, result: Option<f64>) -> String {
    match result {
        Some(r) => format!("{term}=true ub={:016x}", r.to_bits()),
        None => format!("{term}=false"),
    }
}

fn values_in<R: Rounding>(family: &str, fh: f64, fl: f64, eps: f64) -> Option<String> {
    match family {
        "round_pair_scaled" => Some(line_of("some", round_pair_scaled::<R>(fh, fl, eps))),
        "round_pair_scaled_fast" => Some(line_of("some", round_pair_scaled_fast::<R>(fh, fl, eps))),
        "scaled_test" => Some(line_of("gives", scaled_test::<R>(fh, fl, eps))),
        _ => None,
    }
}

/// What a family computes on `args` (`fh`, `fl`, `eps` as bits), the values
/// that end a vector line; `None` for another family.
pub(super) fn values(family: &str, mode: RoundingMode, args: &[u64]) -> Option<String> {
    let &[fh, fl, eps] = args else {
        return None;
    };
    let (fh, fl, eps) = (f64::from_bits(fh), f64::from_bits(fl), f64::from_bits(eps));
    match mode {
        RoundingMode::Upward => values_in::<Upward>(family, fh, fl, eps),
        RoundingMode::Downward => values_in::<Downward>(family, fh, fl, eps),
        RoundingMode::TowardZero => values_in::<TowardZero>(family, fh, fl, eps),
        RoundingMode::Nearest => None,
    }
}

/// The triples of both families: `fh` of either sign in binades from the
/// least the check takes (2^-969, exponent field 54) and below to large; `fl`
/// a few half gaps from a multiple of the gap, there exactly, an `eps` part
/// off it (the ends of the widened interval, 2 `eps` from the grid), or a
/// random size up to 2^-19 of `fh`; `eps` around its least, `UNITS` units in
/// the last place of `|fl|` + the half gap (from a quarter of it to four
/// times it, and a place either side of it), or relative to `fh` as the
/// callers' are; then NaN, infinities, zeros and the inputs SMT found when the
/// conditions were not checked.
fn triples() -> Vec<(f64, f64, f64)> {
    let mut rng = Rng(0x7363_616c_6564_7061);
    let mut triples: Vec<(f64, f64, f64)> = Vec::new();
    for _ in 0..300 {
        let field = match rng.next() % 4 {
            0 => 50 + rng.next() % 8,
            1 => 1000 + rng.next() % 50,
            _ => 1 + rng.next() % 2046,
        };
        let sign = (rng.next() & 1) << 63;
        let fh = f64::from_bits(sign | field << 52 | rng.next() >> 12);
        let gap = f64::from_bits(field.saturating_sub(52).max(1) << 52);
        let near = ((rng.next() % 17) as f64 - 8.0) * 0.5 * gap;
        let size = fh.abs() * f64::from_bits(0x3ec0_0000_0000_0000 | rng.next() >> 12);
        let s = |fl: f64| fl.abs() + gap * 0.5;
        let unit = |fl: f64| {
            f64::from_bits(s(fl).to_bits() & (0x7ff << 52)) * f64::from_bits(0x3cb0_0000_0000_0000)
        };
        let fl_of = |rng: &mut Rng, eps_hint: f64| match rng.next() % 5 {
            0 => near,
            1 => near * (1.0 + f64::from_bits(0x3cb0_0000_0000_0000 | rng.next() >> 12)),
            2 => near + ((rng.next() % 11) as f64 - 5.0) * 0.5 * eps_hint,
            _ => offset(rng, size),
        };
        let fl = fl_of(&mut rng, unit(near) * UNITS);
        let u = unit(fl);
        let eps = match rng.next() % 3 {
            0 => UNITS * u * f64::from_bits(0x3fd0_0000_0000_0000 + ((rng.next() % 5) << 52)),
            1 => {
                let least = UNITS * u;
                f64::from_bits((least.to_bits() as i64 + (rng.next() % 3) as i64 - 1) as u64)
            }
            _ => fh.abs() * f64::from_bits(0x3b90_0000_0000_0000 + ((rng.next() % 16) << 52)),
        };
        triples.push((fh, fl, eps));
    }
    let b = f64::from_bits;
    triples.extend([
        (
            b(0x0000_0000_8000_0000),
            b(0x7cb0_0000_0000_0000),
            b(0xbcb0_0000_6666_6666),
        ),
        (
            b(0xffef_ffff_ffff_ffff),
            b(0x7cb0_0000_0000_0000),
            b(0x8000_0000_0000_0001),
        ),
        (
            b(0x4422_0000_0000_0000),
            b(0x8003_ffff_fffb_f3c0),
            b(0x0000_0000_0110_0c5d),
        ),
        (
            b(0xb998_8004_0800_0015),
            b(0x3680_0000_0000_0007),
            b(0x3368_000c_b9ff_ffff),
        ),
        (1.5, f64::NAN, 1e-18),
        (1.5, 0.0, f64::NAN),
        (f64::NAN, 0.0, 1e-18),
        (f64::INFINITY, 0.0, 1e-18),
        (1.5, f64::INFINITY, 1e-18),
        (1.5, 0.0, f64::INFINITY),
        (0.0, 1e-300, 1e-310),
        (-0.0, 0.0, 1e-18),
    ]);
    triples
}

/// Triples exercising `round_pair_scaled_fast` across its exponent window,
/// `|fl|` bound, `eps` bound, near-grid sums, and rejected edges.
fn fast_triples() -> Vec<(f64, f64, f64)> {
    let mut rng = Rng(0x7363_616c_6564_6661);
    let mut triples: Vec<(f64, f64, f64)> = Vec::new();
    let main_eps = f64::from_bits(0x3bab_6000_0000_0000);
    for _ in 0..340 {
        let field = match rng.next() % 6 {
            0 => u64::from(FAST_MIN_EXP) - 2 + rng.next() % 5,
            1 => u64::from(FAST_MIN_EXP + FAST_EXP_SPAN) - 3 + rng.next() % 5,
            _ => u64::from(FAST_MIN_EXP) + rng.next() % u64::from(FAST_EXP_SPAN),
        };
        let sign = (rng.next() & 1) << 63;
        let fh = f64::from_bits(sign | (field << 52) | (rng.next() >> 12));
        let gap = f64::from_bits(field.saturating_sub(52).max(1) << 52);
        let near = ((rng.next() % 17) as f64 - 8.0) * 0.5 * gap;
        let fl = match rng.next() % 6 {
            0 => near,
            1 => near + ((rng.next() % 11) as f64 - 5.0) * 0.5 * main_eps,
            2 => {
                let sign_fl = if rng.next() & 1 == 0 { 1.0 } else { -1.0 };
                let bits = (FAST_FL_BOUND.to_bits() as i64 + (rng.next() % 5) as i64 - 2) as u64;
                sign_fl * f64::from_bits(bits)
            }
            _ => ((rng.next() >> 11) as f64 / (1u64 << 53) as f64 - 0.5) * (FAST_FL_BOUND * 1.9),
        };
        let eps = match rng.next() % 5 {
            0 | 1 => main_eps,
            2 => {
                let bits = (FAST_MIN_EPS.to_bits() as i64 + (rng.next() % 5) as i64 - 2) as u64;
                f64::from_bits(bits)
            }
            3 => FAST_MIN_EPS * f64::from_bits(0x3ff0_0000_0000_0000 + ((rng.next() % 6) << 52)),
            _ => FAST_MIN_EPS * 0.5,
        };
        triples.push((fh, fl, eps));
    }
    triples.extend([
        (1.0, 1.1e-16, main_eps),
        (-1.0, 0.3e-16, main_eps),
        (f64::from_bits(1.0f64.to_bits() - 1), 3e-16, main_eps),
        (1.5, FAST_FL_BOUND, main_eps),
        (1.5, -FAST_FL_BOUND, main_eps),
        (
            1.5,
            f64::from_bits(FAST_FL_BOUND.to_bits() - 1),
            FAST_MIN_EPS,
        ),
        (1.5, 0.0, f64::from_bits(FAST_MIN_EPS.to_bits() - 1)),
        (1.5, 0.0, -FAST_MIN_EPS),
        (1.5, f64::NAN, main_eps),
        (1.5, 0.0, f64::NAN),
        (f64::NAN, 0.0, main_eps),
        (f64::INFINITY, 0.0, main_eps),
        (1.5, f64::INFINITY, main_eps),
        (1.5, 0.0, f64::INFINITY),
        (0.0, 0.0, main_eps),
        (-0.0, 0.0, main_eps),
    ]);
    triples
}

/// Prints the lines of all scaled families (`write_vectors` in the parent).
pub(super) fn write(modes: &[&str]) {
    for (fh, fl, eps) in triples() {
        for family in ["round_pair_scaled", "scaled_test"] {
            for mode in modes {
                let (hb, lb, eb) = (fh.to_bits(), fl.to_bits(), eps.to_bits());
                let values = values(family, mode_of(mode), &[hb, lb, eb]).unwrap();
                println!("{family} {mode} {hb:016x} {lb:016x} {eb:016x} {values}");
            }
        }
    }
    for (fh, fl, eps) in fast_triples() {
        for mode in modes {
            let (hb, lb, eb) = (fh.to_bits(), fl.to_bits(), eps.to_bits());
            let values = values("round_pair_scaled_fast", mode_of(mode), &[hb, lb, eb]).unwrap();
            println!("round_pair_scaled_fast {mode} {hb:016x} {lb:016x} {eb:016x} {values}");
        }
    }
}

/// The lines of a file whose `eps` is within 1% of the check's least for its
/// `fl` and `fh` (`UNITS` units in the last place of `|fl|` + the half gap):
/// how many take the path and how many do not.
fn at_the_boundary(text: &str) -> (usize, usize) {
    let (mut some, mut none) = (0, 0);
    for line in text.lines().filter(|line| !line.starts_with('#')) {
        let words: Vec<&str> = line.split(' ').collect();
        let bits: Vec<u64> = words[1..4]
            .iter()
            .map(|w| u64::from_str_radix(w, 16).unwrap())
            .collect();
        let (fh, fl, eps) = (
            f64::from_bits(bits[0]),
            f64::from_bits(bits[1]),
            f64::from_bits(bits[2]),
        );
        let half_gap = f64::from_bits((bits[0] & (0x7ff << 52)).wrapping_sub(53 << 52));
        let s = fl.abs() + half_gap;
        let least = UNITS
            * f64::from_bits(s.to_bits() & (0x7ff << 52))
            * f64::from_bits(0x3cb0_0000_0000_0000);
        if fh.is_finite() && fl.is_finite() && (eps / least - 1.0).abs() < 0.01 {
            if words[4].ends_with("=true") {
                some += 1;
            } else {
                none += 1;
            }
        }
    }
    (some, none)
}

fn counts(family: &str, text: &str) {
    let (some, none) = check(family, text);
    assert!(
        some >= 300 && none >= 300,
        "{family} vectors: {some} with a result, {none} without"
    );
    // both sides of the check's boundary: some inputs where eps reaches the
    // least settle (or not, by the sums), and some just below do not
    let (boundary_some, boundary_none) = at_the_boundary(text);
    assert!(
        boundary_some >= 20 && boundary_none >= 20,
        "{family} vectors at the check's boundary: {boundary_some} with a result, {boundary_none} without"
    );
}

#[test]
fn the_round_pair_scaled_vectors_are_what_the_code_computes() {
    counts("round_pair_scaled", ROUND_PAIR_SCALED);
}

#[test]
fn the_round_pair_scaled_fast_vectors_are_what_the_code_computes() {
    let (some, none) = check("round_pair_scaled_fast", ROUND_PAIR_SCALED_FAST);
    assert!(
        some >= 300 && none >= 300,
        "round_pair_scaled_fast vectors: {some} with a result, {none} without"
    );
}

#[test]
fn the_scaled_test_vectors_are_what_the_code_computes() {
    counts("scaled_test", SCALED_TEST);
}
