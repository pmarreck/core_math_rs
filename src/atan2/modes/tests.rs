//! `atan2_with` against references that do not share its code: the four
//! results of one pair bracket the angle, MPFR's correctly rounded results in
//! each mode, and the C itself on the inputs it gives up on.

use super::*;
use crate::atan2::exact::Rng;
use crate::atan2::known::tests::{MODES, environment, family_inputs, in_mode, mpfr};
use crate::rounding::Nearest;
use std::io::Write;
use std::process::{Command, Stdio};

/// A random finite nonzero double with an exponent field in `fields`.
fn random(rng: &mut Rng, fields: (u64, u64)) -> f64 {
    let field = fields.0 + rng.next() % (fields.1 - fields.0 + 1);
    let sign = rng.next() & 1 << 63;
    f64::from_bits(sign | field << 52 | rng.next() & ((1 << 52) - 1))
}

/// The double after `v` toward positive infinity, for a finite `v`.
fn up(v: f64) -> f64 {
    if v == 0.0 {
        f64::from_bits(1)
    } else if v > 0.0 {
        f64::from_bits(v.to_bits() + 1)
    } else {
        f64::from_bits(v.to_bits() - 1)
    }
}

/// The pairs both tests use, by kind: operands of any size, similar operands
/// (angles about pi/4), a tiny quotient with a positive `x` (the angle is the
/// quotient or the double next to it) and with a negative one (the angle is
/// next to pi), an exact tiny quotient, and a quotient at the least normal
/// and below it (the underflow of the result). Of each sign.
fn pairs(count: usize, seed: u64) -> Vec<(f64, f64)> {
    let mut rng = Rng(seed);
    let mut pairs = Vec::new();
    for _ in 0..count {
        pairs.push((random(&mut rng, (1, 2046)), random(&mut rng, (1, 2046))));
        pairs.push((random(&mut rng, (900, 1100)), random(&mut rng, (900, 1100))));
        // y/x between 2^-1100 and 2^-30
        let x = random(&mut rng, (1, 2046));
        let y = f64::from_bits(rng.next() & 0x800f_ffff_ffff_ffff | (rng.next() % 1000) << 52);
        pairs.push((y, x));
        let (m, n) = (rng.next() >> 38 | 1 << 26, rng.next() >> 38 | 1 << 26);
        let x = f64::from_bits((1 + rng.next() % 2000) << 52) * (m as f64);
        let t = f64::from_bits((1 + rng.next() % 900) << 52) * (n as f64) * 2f64.powi(-1000);
        let y = x * t;
        if y != 0.0 && x.is_finite() {
            pairs.push((y, x));
            pairs.push((f64::from_bits(y.to_bits() + 1), x));
        }
        // y/x about 2^-1022: y = 2^-1022 x rounded, and its neighbors
        let x = random(&mut rng, (1080, 2040)).abs();
        let y = x * f64::from_bits(0x0010_0000_0000_0000);
        for delta in [-2i64, -1, 0, 1, 2] {
            let b = (y.to_bits() as i64 + delta) as u64;
            pairs.push((f64::from_bits(b), x));
            pairs.push((-f64::from_bits(b), x));
        }
        // the unbounded range's double just below 2^-1022 times x, x a power of two
        let e = 53 + (rng.next() % 900) as i32;
        let x = 2f64.powi(e);
        let y = f64::from_bits(((e as u64) << 52) | ((1 << 52) - 1));
        pairs.push((y, x));
        pairs.push((f64::from_bits(y.to_bits() + 1), x));
    }
    // signs
    let n = pairs.len();
    for k in 0..n {
        let (y, x) = pairs[k];
        pairs.push((-y, x));
        pairs.push((y, -x));
    }
    pairs.retain(|&(y, x)| y.is_finite() && x.is_finite() && y != 0.0 && x != 0.0);
    pairs
}

/// The values of the zeros, the infinities and the small integers, every pair
/// of them (NaNs apart: the NaN rule is checked by the oracle).
fn special_pairs() -> Vec<(f64, f64)> {
    let values = [
        0.0,
        -0.0,
        f64::INFINITY,
        f64::NEG_INFINITY,
        1.0,
        -1.0,
        2.0,
        -3.0,
        f64::MAX,
        -f64::MAX,
        f64::MIN_POSITIVE,
        -f64::MIN_POSITIVE,
        f64::from_bits(1),
        -f64::from_bits(1),
        f64::from_bits(0x000f_ffff_ffff_ffff),
    ];
    let mut pairs = Vec::new();
    for &y in &values {
        for &x in &values {
            pairs.push((y, x));
        }
    }
    pairs
}

/// The four results of a pair are the doubles around the angle: toward zero
/// is downward for a positive result and upward for a negative one, upward is
/// the double after downward (the angle is never a double), and nearest is
/// one of the two. The results that are exactly zero (the zeros) are the
/// exception: every mode gives it.
#[test]
fn the_four_modes_bracket_the_angle() {
    let mut count = 0usize;
    let mut check = |y: f64, x: f64| {
        let (n, u, d, z) = (
            atan2_with::<Nearest>(y, x),
            atan2_with::<Upward>(y, x),
            atan2_with::<Downward>(y, x),
            atan2_with::<TowardZero>(y, x),
        );
        if n.is_nan() {
            for r in [u, d, z] {
                assert!(r.is_nan(), "{y:e} {x:e}");
            }
            return;
        }
        let context =
            format!("atan2({y:e}, {x:e}): nearest {n:e}, up {u:e}, down {d:e}, zero {z:e}");
        if n == 0.0 && d == 0.0 && u == 0.0 {
            // an exact zero, or (a tiny quotient) the angle between zero and
            // the least subnormal, where the directed result away is the least
            // subnormal: upward for a positive one, downward for a negative one.
            assert!(z == 0.0, "{context}");
            return;
        }
        assert!(u > d, "{context}");
        assert!(u == up(d), "{context}");
        assert!(n == u || n == d, "{context}");
        assert!(z == if u > 0.0 && d >= 0.0 { d } else { u }, "{context}");
        count += 1;
    };
    for (y, x) in pairs(20_000, 0x6174_616e_3200_0001) {
        check(y, x);
    }
    for (y, x) in special_pairs() {
        check(y, x);
    }
    println!("atan2 modes bracket: {count} pairs, four modes");
}

/// The nearest mode is the plain function, bit for bit.
#[test]
fn nearest_is_the_plain_function() {
    for (y, x) in pairs(5000, 0x6174_616e_3200_0002) {
        assert_eq!(atan2_with::<Nearest>(y, x).to_bits(), atan2(y, x).to_bits());
    }
}

/// `atan2_with` against MPFR in each mode on many pairs, the zeros and the
/// infinities included.
#[test]
#[ignore = "needs the MPFR program (CORE_MATH_MPFR_ATAN2): tests/core-math/check.sh runs it by name"]
fn atan2_matches_mpfr_in_every_mode() {
    let mut all = pairs(50_000, 0x6174_616e_3200_0003);
    all.extend(special_pairs());
    let bits: Vec<(u64, u64)> = all
        .iter()
        .map(|&(y, x)| (y.to_bits(), x.to_bits()))
        .collect();
    let reference = mpfr(&bits);
    let mut mismatches = Vec::new();
    let mut gave_up = 0usize;
    for (&(y, x), results) in all.iter().zip(&reference) {
        for (n, mode) in MODES.into_iter().enumerate() {
            let want = results[n];
            let got = match in_mode(mode, y, x) {
                Ok(r) => r.to_bits(),
                Err(r) => {
                    gave_up += 1;
                    r.to_bits()
                }
            };
            if got != want {
                mismatches.push(format!(
                    "atan2({y:e}, {x:e}) {mode:?}: {got:#018x}, MPFR {want:#018x}"
                ));
            }
        }
    }
    println!(
        "mpfr-compare atan2 modes inputs={} modes=4 results={} gave_up={gave_up} mismatches={}",
        all.len(),
        4 * all.len(),
        mismatches.len()
    );
    assert!(
        mismatches.is_empty(),
        "{:?}",
        &mismatches[..mismatches.len().min(10)]
    );
}

/// The oracle program's results for the words, in a mode (`evalm`).
fn run_oracle(program: &str, mode: &str, words: &[u64]) -> Vec<u64> {
    let path = std::env::temp_dir().join(format!("atan2-modes-{}-{mode}", std::process::id()));
    let mut child = Command::new(environment(program))
        .args(["evalm", mode, "atan2"])
        .arg(&path)
        .stdin(Stdio::piped())
        // the C prints its requests to report an input, on every give-up
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    let bytes: Vec<u8> = words.iter().flat_map(|word| word.to_ne_bytes()).collect();
    let writer = std::thread::spawn(move || stdin.write_all(&bytes));
    assert!(child.wait().unwrap().success(), "the oracle failed");
    writer.join().unwrap().unwrap();
    let bytes = std::fs::read(&path).unwrap();
    let _ = std::fs::remove_file(&path);
    bytes
        .chunks(8)
        .map(|word| u64::from_ne_bytes(word.try_into().unwrap()))
        .collect()
}

/// On the inputs of upstream's exceptional cases (the families, which hold
/// every input the C is known to give up on) the port gives up exactly where
/// the C does, in each mode, and answers the C's result elsewhere; where it
/// gives up its closest result is the one the C finishes with when its exit
/// is made to return (the continuing oracle).
#[test]
#[ignore = "needs the C oracles (CORE_MATH_ORACLE, CORE_MATH_CONTINUE_ORACLE): tests/core-math/check.sh runs it by name"]
fn the_give_ups_are_the_cs_in_every_mode() {
    const BAILED: u64 = 0x7ff0_dead_0c0d_e001;
    let inputs = family_inputs();
    let words: Vec<u64> = inputs.iter().flat_map(|&(y, x, _)| [y, x]).collect();
    let mut gave_up = [0usize; 4];
    for (n, (name, mode)) in ["nearest", "upward", "downward", "towardzero"]
        .into_iter()
        .zip(MODES)
        .enumerate()
    {
        let c = run_oracle("CORE_MATH_ORACLE", name, &words);
        let finished = run_oracle("CORE_MATH_CONTINUE_ORACLE", name, &words);
        assert_eq!(c.len(), inputs.len());
        for (k, &(y, x, _)) in inputs.iter().enumerate() {
            let port = in_mode(mode, f64::from_bits(y), f64::from_bits(x));
            let context = format!(
                "atan2({y:#018x}, {x:#018x}) {mode:?}: port {port:x?}, C {:#018x}, continuing C {:#018x}",
                c[k], finished[k]
            );
            if c[k] == BAILED {
                gave_up[n] += 1;
                assert_eq!(port.map_err(f64::to_bits), Err(finished[k]), "{context}");
            } else {
                assert_eq!(port.map(f64::to_bits), Ok(c[k]), "{context}");
            }
        }
    }
    println!(
        "atan2 give-ups against the C: inputs={} gave_up={},{},{},{}",
        inputs.len(),
        gave_up[0],
        gave_up[1],
        gave_up[2],
        gave_up[3]
    );
    assert_eq!(gave_up, [32, 164, 164, 164]);
}
