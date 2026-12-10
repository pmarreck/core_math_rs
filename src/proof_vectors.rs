//! The concrete values that tie the lemmas of tests/proofs to the code.
//!
//! A lemma of tests/proofs restates a fast path of the crate in SMT-LIB.
//! Each line of a vector file gives a rounding mode, the bits of the fast
//! path's two arguments, and the values the Rust code computes from them
//! (whether the path is taken, its result, and for cbrt the C's test on it).
//! The tests here hold the files to the code; the proof check of ./test
//! (tests/proofs/vectors.sh) holds the same lines to the lemmas' definitions, so a
//! lemma that does not say what the code computes fails one of the two.
//! `write_vectors` (ignored) prints fresh files.

use crate::rounding::{Downward, Rounding, RoundingMode, TowardZero, Upward};

const RSQRT: &str = include_str!("../tests/proofs/vectors/rsqrt_biased.txt");
const CBRT: &str = include_str!("../tests/proofs/vectors/cbrt_biased.txt");
const ROUND_SUM: &str = include_str!("../tests/proofs/vectors/round_sum.txt");
const ROUND_PRODUCT: &str = include_str!("../tests/proofs/vectors/round_product.txt");

/// The values rsqrt's fast path computes, as a vector line ends.
fn rsqrt_values<R: Rounding>(rb: u64, db: u64) -> String {
    match crate::rsqrt::fast_sum::<R>(f64::from_bits(rb), f64::from_bits(db)).0 {
        Some(result) => format!("fast=true biased={:016x}", result.to_bits()),
        None => "fast=false".to_string(),
    }
}

/// The values cbrt's fast path computes, and the C's test on its result.
fn cbrt_values<R: Rounding>(yb: u64, db: u64) -> String {
    let (y, dy) = (f64::from_bits(yb), f64::from_bits(db));
    match crate::cbrt::fast_sum::<R>(y, dy) {
        // OFF[rm] is 0 in the directed modes
        Some(y1) => {
            let second = crate::cbrt::first_test(y, y1, dy, 0.0).1;
            format!("fast=true y1={:016x} second={second}", y1.to_bits())
        }
        None => "fast=false".to_string(),
    }
}

/// What round_sum computes. A NaN is written `nan`: its bits are not part of
/// any claim (LLVM does not fix them, and SMT-LIB has one NaN).
fn round_sum_values<R: Rounding>(ab: u64, bb: u64) -> String {
    let sum = crate::rounding::round_sum::<R>(f64::from_bits(ab), f64::from_bits(bb));
    if sum.is_nan() {
        "result=nan".to_string()
    } else {
        format!("result={:016x}", sum.to_bits())
    }
}

/// What round_product computes, a NaN written `nan` (as for round_sum).
fn round_product_values<R: Rounding>(ab: u64, bb: u64) -> String {
    let product = crate::rounding::round_product::<R>(f64::from_bits(ab), f64::from_bits(bb));
    if product.is_nan() {
        "result=nan".to_string()
    } else {
        format!("result={:016x}", product.to_bits())
    }
}

fn values(family: &str, mode: RoundingMode, a: u64, b: u64) -> String {
    match (family, mode) {
        ("round_product", RoundingMode::Upward) => round_product_values::<Upward>(a, b),
        ("round_product", RoundingMode::Downward) => round_product_values::<Downward>(a, b),
        ("round_product", RoundingMode::TowardZero) => round_product_values::<TowardZero>(a, b),
        ("round_sum", RoundingMode::Upward) => round_sum_values::<Upward>(a, b),
        ("round_sum", RoundingMode::Downward) => round_sum_values::<Downward>(a, b),
        ("round_sum", RoundingMode::TowardZero) => round_sum_values::<TowardZero>(a, b),
        ("rsqrt", RoundingMode::Upward) => rsqrt_values::<Upward>(a, b),
        ("rsqrt", RoundingMode::Downward) => rsqrt_values::<Downward>(a, b),
        ("rsqrt", RoundingMode::TowardZero) => rsqrt_values::<TowardZero>(a, b),
        ("cbrt", RoundingMode::Upward) => cbrt_values::<Upward>(a, b),
        ("cbrt", RoundingMode::Downward) => cbrt_values::<Downward>(a, b),
        ("cbrt", RoundingMode::TowardZero) => cbrt_values::<TowardZero>(a, b),
        _ => panic!("no vectors for {family} in {mode:?}"),
    }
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
/// lines take the fast path and how many do not.
fn check(family: &str, text: &str) -> (usize, usize) {
    let (mut fast, mut slow) = (0, 0);
    for line in text
        .lines()
        .filter(|line| !line.starts_with('#') && !line.is_empty())
    {
        let mut fields = line.splitn(4, ' ');
        let mode = mode_of(fields.next().unwrap());
        let a = u64::from_str_radix(fields.next().unwrap(), 16).unwrap();
        let b = u64::from_str_radix(fields.next().unwrap(), 16).unwrap();
        let stated = fields.next().unwrap();
        let computed = values(family, mode, a, b);
        assert_eq!(
            stated, computed,
            "{family} vector {line}: the code computes {computed}"
        );
        if stated.starts_with("fast=true") {
            fast += 1;
        } else {
            slow += 1;
        }
    }
    (fast, slow)
}

#[test]
fn the_rsqrt_vectors_are_what_the_code_computes() {
    let (fast, slow) = check("rsqrt", RSQRT);
    // both sides of the path, in some number, or the lemma's transcription
    // check would miss half of it
    assert!(
        fast >= 300 && slow >= 100,
        "rsqrt vectors: {fast} fast, {slow} not"
    );
}

#[test]
fn the_cbrt_vectors_are_what_the_code_computes() {
    let (fast, slow) = check("cbrt", CBRT);
    assert!(
        fast >= 300 && slow >= 100,
        "cbrt vectors: {fast} fast, {slow} not"
    );
}

#[test]
fn the_round_sum_vectors_are_what_the_code_computes() {
    let (_, lines) = check("round_sum", ROUND_SUM);
    let nan = ROUND_SUM.matches("result=nan").count();
    assert!(
        lines >= 900 && nan >= 30,
        "round_sum vectors: {lines} lines, {nan} of them NaN"
    );
}

#[test]
fn the_round_product_vectors_are_what_the_code_computes() {
    let (_, lines) = check("round_product", ROUND_PRODUCT);
    let nan = ROUND_PRODUCT.matches("result=nan").count();
    let subnormal = ROUND_PRODUCT
        .lines()
        .filter(|line| line.contains("result=000") || line.contains("result=800"))
        .count();
    assert!(
        lines >= 900 && nan >= 30 && subnormal >= 100,
        "round_product vectors: {lines} lines, {nan} NaN, {subnormal} subnormal or zero"
    );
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
    let mut rng = Rng(0x7072_6f6f_6676_6563);
    for _ in 0..300 {
        // r around rsqrt's range [2^-513, 2^538) and beyond its ends, its
        // fraction anywhere or near either end of the binade
        let field = 0x1f0 + rng.next() % (0x628 - 0x1f0);
        let fraction = match rng.next() % 4 {
            0 => rng.next() % 16,
            1 => (1u64 << 52) - 1 - rng.next() % 16,
            _ => rng.next() & ((1u64 << 52) - 1),
        };
        let r = f64::from_bits(field << 52 | fraction);
        let u = f64::from_bits(field.saturating_sub(52) << 52);
        // dr near a multiple of u (where the C's test fires), at a power of
        // two below u, or anywhere within 3.5 u (where the path is taken)
        let dr = match rng.next() % 5 {
            0 => (rng.next() % 11) as f64 * u - 5.0 * u + offset(&mut rng, u),
            1 => offset(&mut rng, u),
            2 => (rng.next() % 9) as f64 * u - 4.0 * u,
            _ => {
                ((rng.next() >> 11) as f64 * f64::from_bits(0x3ca0_0000_0000_0000) * 7.0 - 3.5) * u
            }
        };
        for mode in modes {
            let (rb, db) = (r.to_bits(), dr.to_bits());
            println!(
                "rsqrt {mode} {rb:016x} {db:016x} {}",
                values("rsqrt", mode_of(mode), rb, db)
            );
        }
    }
    for _ in 0..200 {
        // y in [1, 2) of either sign, sometimes near 1 or 2; dy a few gaps
        // from a double, or up to 2^-20
        let fraction = match rng.next() % 4 {
            0 => rng.next() % (1u64 << 33),
            1 => (1u64 << 52) - 1 - rng.next() % (1u64 << 33),
            _ => rng.next() & ((1u64 << 52) - 1),
        };
        let sign = (rng.next() & 1) << 63;
        let y = f64::from_bits(sign | 0x3ff << 52 | fraction);
        let g = f64::from_bits(0x3cb0_0000_0000_0000);
        let dy = match rng.next() % 3 {
            0 => (rng.next() % 9) as f64 * g - 4.0 * g + offset(&mut rng, g),
            1 => offset(&mut rng, f64::from_bits(0x3eb0_0000_0000_0000)),
            _ => (rng.next() % 9) as f64 * g - 4.0 * g,
        };
        for mode in modes {
            let (yb, db) = (y.to_bits(), dy.to_bits());
            println!(
                "cbrt {mode} {yb:016x} {db:016x} {}",
                values("cbrt", mode_of(mode), yb, db)
            );
        }
    }
    // round_sum: the special values against each other (zeros, NaN,
    // infinities, the least and largest doubles), operands of opposite signs
    // near the largest double, near cancellation, and any two doubles
    let special = [
        0.0,
        -0.0,
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::from_bits(1),
        -f64::from_bits(1),
        f64::MIN_POSITIVE,
        -f64::MIN_POSITIVE,
        f64::MAX,
        -f64::MAX,
        1.0,
        -1.0,
    ];
    let mut pairs: Vec<(f64, f64)> = Vec::new();
    for &a in &special {
        for &b in &special {
            pairs.push((a, b));
        }
    }
    let mut rng = Rng(0x726f_756e_6473_756d);
    for _ in 0..60 {
        let a = f64::from_bits((0x7fb + rng.next() % 5) << 52 | rng.next() >> 12);
        let b = f64::from_bits((0x7f0 + rng.next() % 16) << 52 | rng.next() >> 12);
        pairs.push((a, -b));
        pairs.push((-b, a));
    }
    for _ in 0..60 {
        let a = f64::from_bits((rng.next() & !(1u64 << 63)) % (0x7ff << 52));
        let b = f64::from_bits(a.to_bits() + 1 + rng.next() % 4);
        pairs.push((a, -b));
    }
    for _ in 0..71 {
        let (a, b) = (f64::from_bits(rng.next()), f64::from_bits(rng.next()));
        if a.is_finite() && b.is_finite() {
            pairs.push((a, b));
        }
    }
    for (a, b) in pairs {
        for mode in modes {
            let (ab, bb) = (a.to_bits(), b.to_bits());
            println!(
                "round_sum {mode} {ab:016x} {bb:016x} {}",
                values("round_sum", mode_of(mode), ab, bb)
            );
        }
    }
    // round_product: the special values against each other, products that
    // underflow (to zero, to a subnormal, near 2^-969), subnormal operands,
    // products near overflow, and any two doubles
    let mut pairs: Vec<(f64, f64)> = Vec::new();
    for &a in &special {
        for &b in &special {
            pairs.push((a, b));
        }
    }
    let mut rng = Rng(0x0070_726f_6475_6374);
    let sign = |rng: &mut Rng| if rng.next() & 1 == 0 { 1.0 } else { -1.0 };
    for _ in 0..90 {
        // exponents summing to between -1140 and -940
        let ea = 200 + rng.next() % 600;
        let eb = 1106 - ea - rng.next() % 200; // biased: the sum of the exponents is -940 - (0..200)
        let a = sign(&mut rng) * f64::from_bits(ea << 52 | rng.next() >> 12);
        let b = sign(&mut rng) * f64::from_bits(eb << 52 | rng.next() >> 12);
        pairs.push((a, b));
    }
    for _ in 0..40 {
        let subnormal = sign(&mut rng) * f64::from_bits(rng.next() % (1 << 52) + 1);
        let a = sign(&mut rng) * f64::from_bits((1023 + rng.next() % 120) << 52 | rng.next() >> 12);
        pairs.push((subnormal, a));
    }
    for _ in 0..40 {
        // exponents summing to between 1000 and 1030
        let ea = 1023 + 400 + rng.next() % 200;
        let eb = 1023 + 1000 + rng.next() % 30 - (ea - 1023);
        let a = sign(&mut rng) * f64::from_bits(ea << 52 | rng.next() >> 12);
        let b = sign(&mut rng) * f64::from_bits(eb << 52 | rng.next() >> 12);
        pairs.push((a, b));
    }
    for _ in 0..61 {
        let (a, b) = (f64::from_bits(rng.next()), f64::from_bits(rng.next()));
        if a.is_finite() && b.is_finite() {
            pairs.push((a, b));
        }
    }
    for (a, b) in pairs {
        for mode in modes {
            let (ab, bb) = (a.to_bits(), b.to_bits());
            println!(
                "round_product {mode} {ab:016x} {bb:016x} {}",
                values("round_product", mode_of(mode), ab, bb)
            );
        }
    }
}
