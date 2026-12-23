//! The vectors of the branch-free step's lemmas (step_f64.smt2 and
//! step_f32.smt2, one lemma each for every mode, so the lines are of the mode
//! `any`): a line is the bits of `s` and the conditions (bit 0 `up`, bit 1
//! `down`), and the bits of the result, a float's as the double it widens to.
//! The tests hold the files to the code and count what kinds of input they
//! hold; `write_step_vectors` (ignored) prints fresh files.

use super::{Rng, check};
use crate::rounding::{step, step32};

const STEP_F64: &str = include_str!("../../tests/proofs/vectors/step_f64.txt");
const STEP_F32: &str = include_str!("../../tests/proofs/vectors/step_f32.txt");

/// A result as a vector line writes it: its bits, or `nan` (SMT-LIB has one
/// NaN, and no claim is about a NaN's bits).
fn written(x: f64) -> String {
    if x.is_nan() {
        "result=nan".to_string()
    } else {
        format!("result={:016x}", x.to_bits())
    }
}

/// What the code computes for a line of one of these families, or None for
/// another family.
pub(super) fn values(family: &str, mode: &str, args: &[u64]) -> Option<String> {
    match (family, mode, args) {
        ("step_f64", "any", &[sb, cb]) => {
            Some(written(step(f64::from_bits(sb), cb & 1 == 1, cb & 2 == 2)))
        }
        ("step_f32", "any", &[sb, cb]) => Some(written(f64::from(step32(
            f32::from_bits(sb as u32),
            cb & 1 == 1,
            cb & 2 == 2,
        )))),
        ("step_f64" | "step_f32", _, _) => {
            panic!("{family}: no mode {mode} with {} arguments", args.len())
        }
        _ => None,
    }
}

/// The arguments of a family's lines, with the number of lines of each condition pair.
fn lines(text: &str) -> (usize, [usize; 4]) {
    let mut pairs = [0; 4];
    let mut total = 0;
    for line in text
        .lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty())
    {
        let words: Vec<&str> = line.split(' ').collect();
        pairs[usize::from_str_radix(words[2], 16).unwrap()] += 1;
        total += 1;
    }
    (total, pairs)
}

#[test]
fn the_step_vectors_are_what_the_code_computes() {
    for (family, text) in [("step_f64", STEP_F64), ("step_f32", STEP_F32)] {
        check(family, text);
        let (total, pairs) = lines(text);
        // every pair of conditions, the NaN results and the zeros' steps among the lines
        assert!(
            total >= 400 && pairs.iter().all(|&n| n >= 100),
            "{family} vectors: {total} lines, by condition pair {pairs:?}"
        );
        assert!(
            text.matches("result=nan").count() >= 8,
            "{family}: NaN results"
        );
    }
}

/// The arguments of the double vectors: the edges, and a spread.
fn doubles() -> Vec<u64> {
    let mut rng = Rng(0x7374_6570_5f66_3634);
    let mut bits = vec![
        0,
        1,
        2,
        0x000f_ffff_ffff_ffff,
        0x0010_0000_0000_0000,
        0x3fef_ffff_ffff_ffff,
        0x3ff0_0000_0000_0000,
        0x3ff0_0000_0000_0001,
        0x7fef_ffff_ffff_ffff,
        0x7ff0_0000_0000_0000,
        0x7ff0_0000_0000_0001,
        0x7ff8_0000_0000_0000,
    ];
    for _ in 0..14 {
        bits.push(rng.next());
        bits.push(rng.next() >> 12 | 0x3ff0_0000_0000_0000);
        bits.push(rng.next() & 0x000f_ffff_ffff_ffff);
    }
    bits.into_iter().flat_map(|b| [b, b | 1 << 63]).collect()
}

/// The arguments of the float vectors.
fn floats() -> Vec<u32> {
    let mut rng = Rng(0x7374_6570_5f66_3332);
    let mut bits = vec![
        0,
        1,
        2,
        0x007f_ffff,
        0x0080_0000,
        0x3f7f_ffff,
        0x3f80_0000,
        0x3f80_0001,
        0x7f7f_ffff,
        0x7f80_0000,
        0x7f80_0001,
        0x7fc0_0000,
    ];
    for _ in 0..14 {
        bits.push(rng.next() as u32);
        bits.push((rng.next() as u32) >> 9 | 0x3f80_0000);
        bits.push(rng.next() as u32 & 0x007f_ffff);
    }
    bits.into_iter().flat_map(|b| [b, b | 1 << 31]).collect()
}

/// Prints fresh files (run with --ignored --nocapture, then split by the
/// family prefix, which every line has, the files' first lines too).
#[test]
#[ignore]
fn write_step_vectors() {
    println!(
        "step_f64 # step (src/rounding/step.rs): any S_BITS CONDITIONS VALUES (conditions: bit 0 up, bit 1 down), from proof_vectors::step::write_step_vectors; see src/proof_vectors/step.rs"
    );
    for sb in doubles() {
        for cb in 0..4 {
            let values = values("step_f64", "any", &[sb, cb]).unwrap();
            println!("step_f64 any {sb:016x} {cb:x} {values}");
        }
    }
    println!(
        "step_f32 # step32 (src/rounding/step.rs): any S_BITS CONDITIONS VALUES (conditions: bit 0 up, bit 1 down), from proof_vectors::step::write_step_vectors; see src/proof_vectors/step.rs"
    );
    for sb in floats() {
        for cb in 0..4 {
            let values = values("step_f32", "any", &[u64::from(sb), cb]).unwrap();
            println!("step_f32 any {sb:08x} {cb:x} {values}");
        }
    }
}
