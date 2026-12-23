//! The concrete values that tie the lemmas of tests/proofs to the code.
//!
//! A lemma of tests/proofs restates a fast path of the crate in SMT-LIB.
//! Each line of a vector file gives a rounding mode, the bits of the fast
//! path's two arguments, and the values the Rust code computes from them
//! (whether the path is taken, its result, and for cbrt the C's test on it).
//! The tests here hold the files to the code; the proof check of ./test
//! (tests/proofs/vectors.sh) holds the same lines to the lemmas' definitions, so a
//! lemma that does not say what the code computes fails one of the two.
//! `write_vectors` (ignored) prints fresh files. The families of the scaled
//! rounding test (round_pair_scaled, round_pair_scaled_fast, and sinpi's
//! scaled_test) are in [`scaled`].

use crate::rounding::RoundingMode;

mod decide;
mod divide;
mod exp2;
mod roots;
mod round2;
mod scaled;
mod step;
mod sums;

fn values(family: &str, mode: RoundingMode, args: &[u64]) -> String {
    roots::values(family, mode, args)
        .or_else(|| sums::values(family, mode, args))
        .or_else(|| scaled::values(family, mode, args))
        .or_else(|| exp2::values(family, mode, args))
        .or_else(|| round2::values(family, mode, args))
        .or_else(|| decide::values(family, mode, args))
        .unwrap_or_else(|| {
            panic!(
                "no vectors for {family} in {mode:?} with {} arguments",
                args.len()
            )
        })
}

fn mode_of(name: &str) -> RoundingMode {
    match name {
        "upward" => RoundingMode::Upward,
        "downward" => RoundingMode::Downward,
        "towardzero" => RoundingMode::TowardZero,
        _ => panic!("unknown mode {name}"),
    }
}

/// Every line of a vector file is what the code computes; returns how many
/// lines take the path (their first value `NAME=true`) and how many do not. A
/// line is the mode, the arguments' bits (the words without `=`) and the
/// values.
fn check(family: &str, text: &str) -> (usize, usize) {
    let (mut fast, mut slow) = (0, 0);
    for line in text
        .lines()
        .filter(|line| !line.starts_with('#') && !line.is_empty())
    {
        let words: Vec<&str> = line.split(' ').collect();
        let n = 1 + words[1..].iter().position(|w| w.contains('=')).unwrap();
        let args: Vec<u64> = words[1..n]
            .iter()
            .map(|w| u64::from_str_radix(w, 16).unwrap())
            .collect();
        let stated = words[n..].join(" ");
        let computed = step::values(family, words[0], &args)
            .unwrap_or_else(|| values(family, mode_of(words[0]), &args));
        assert_eq!(
            stated, computed,
            "{family} vector {line}: the code computes {computed}"
        );
        if words[n].ends_with("=true") {
            fast += 1;
        } else {
            slow += 1;
        }
    }
    (fast, slow)
}

/// splitmix64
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

/// An offset of `scale` times a power of two from 2^-1 to 2^-60, either sign.
fn offset(rng: &mut Rng, scale: f64) -> f64 {
    let magnitude = scale * f64::from_bits((1022 - rng.next() % 60) << 52);
    if rng.next() & 1 == 0 {
        magnitude
    } else {
        -magnitude
    }
}

/// Prints fresh vector files (run with --ignored --nocapture, then split by
/// the family prefix): arguments on both sides of each condition of the fast
/// paths, and sums near the grid of doubles, where a wrong transcription of
/// the rounding would show.
#[test]
#[ignore]
fn write_vectors() {
    let modes = ["upward", "downward", "towardzero"];
    roots::write(&modes);
    sums::write(&modes);
    scaled::write(&modes);
    exp2::write(&modes);
    divide::write(&modes);
    decide::write(&modes);
}
