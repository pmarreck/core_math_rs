//! The inputs each function is compared on: CORE-MATH's worst cases, the
//! special values, and random values from a fixed seed.

use super::Case;
use super::run::{environment, run_oracle};

use std::path::Path;

/// Inputs of each random kind per function: three kinds, 12 million inputs.
const RANDOM_PER_KIND: usize = 4_000_000;

/// splitmix64, so that the inputs are the same on every run.
pub struct Rng(pub u64);

impl Rng {
    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    /// Uniform in [0, 1) with 53 random bits.
    pub fn unit(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }
}

pub const SIGN: u64 = 1 << 63;
pub const MANTISSA: u64 = (1 << 52) - 1;

/// `bits` and its `radius` neighbors on each side, and the same of the
/// negative number.
pub fn around(inputs: &mut Vec<u64>, bits: u64, radius: u64) {
    for delta in 0..=radius {
        for center in [bits & !SIGN, bits | SIGN] {
            inputs.push(center.wrapping_add(delta));
            inputs.push(center.wrapping_sub(delta));
        }
    }
}

/// Whether the special values of one argument of a function of two arguments
/// include this exponent: their product is the special inputs, so only the
/// extremes, the neighborhood of 1 (2^-31 to 2^31) and every 16th exponent
/// between them.
fn thin_exponent(exponent: u64) -> bool {
    !(4..0x7fc).contains(&exponent) || (0x3e0..=0x420).contains(&exponent) || exponent % 16 == 0
}

/// The special values of one argument. With `thin` (for a function of two
/// arguments) only the exponents of `thin_exponent` and the neighbors of each
/// threshold within 2 ulps are kept, so that their product stays small.
fn special_values(case: &Case, exponent_radius: u64, integers: u32, thin: bool) -> Vec<u64> {
    let mut inputs = vec![0, SIGN];
    // Every exponent with the mantissas that sit at the edges of its range.
    for exponent in (0..=0x7ffu64).filter(|&e| !thin || thin_exponent(e)) {
        for mantissa in [
            0,
            1,
            2,
            0x4_0000_0000_0000,
            0x8_0000_0000_0000,
            MANTISSA - 1,
            MANTISSA,
        ] {
            let bits = exponent << 52 | mantissa;
            inputs.push(bits);
            inputs.push(bits | SIGN);
        }
        around(&mut inputs, exponent << 52, exponent_radius);
    }
    // Quiet and signaling NaNs with payloads, both signs.
    for bits in [
        0x7ff0_0000_0000_0001,
        0x7ff4_0000_0000_0000,
        0x7ff8_0000_0000_0000,
        0x7ff8_0000_0000_0001,
        0x7fff_ffff_ffff_ffff,
    ] {
        inputs.push(bits);
        inputs.push(bits | SIGN);
    }
    // The integers and their reciprocals.
    for n in 1..=integers {
        let x = f64::from(n);
        for value in [x, 1.0 / x, x + 0.5, 0.5 - 1.0 / (x + 1.0)] {
            inputs.push(value.to_bits());
            inputs.push((-value).to_bits());
        }
    }
    for &bits in case.thresholds {
        around(&mut inputs, bits, if thin { 2 } else { 64 });
    }
    inputs
}

/// The special inputs: the special values for one argument, or their
/// product (thinned to fewer exponent neighbors) for two.
fn special_inputs(case: &Case) -> Vec<u64> {
    match case.port.arity() {
        1 => {
            let mut inputs = special_values(case, 8, 4096, false);
            (case.extra)(&mut inputs);
            inputs
        }
        _ => {
            let mut values = special_values(case, 0, 40, true);
            values.sort_unstable();
            values.dedup();
            let mut inputs = Vec::with_capacity(2 * values.len() * values.len());
            for &x in &values {
                for &y in &values {
                    inputs.push(x);
                    inputs.push(y);
                }
            }
            (case.extra)(&mut inputs);
            inputs
        }
    }
}

fn name_seed(name: &str) -> u64 {
    name.bytes().fold(0xcbf2_9ce4_8422_2325, |h, byte| {
        (h ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3)
    })
}

fn random_inputs(case: &Case) -> Vec<u64> {
    let stride = case.port.arity();
    let mut rng = Rng(0x434f_5245_4d41_5448 ^ name_seed(case.name));
    let mut inputs = Vec::with_capacity(3 * stride * RANDOM_PER_KIND);
    let sign = |rng: &mut Rng| {
        if case.positive {
            0
        } else {
            rng.next_u64() & SIGN
        }
    };
    // Uniform bit patterns: every exponent equally likely.
    for _ in 0..RANDOM_PER_KIND * stride {
        let bits = rng.next_u64();
        inputs.push(if case.positive { bits & !SIGN } else { bits });
    }
    // Uniform exponents of the range that matters, random mantissas.
    let (low, high) = case.exponents;
    for _ in 0..RANDOM_PER_KIND * stride {
        let exponent = low + rng.next_u64() % (high - low + 1);
        inputs.push(sign(&mut rng) | exponent << 52 | (rng.next_u64() & MANTISSA));
    }
    // Uniform values of an interval.
    let (low, high) = case.interval;
    for _ in 0..RANDOM_PER_KIND * stride {
        inputs.push((low + (high - low) * rng.unit()).to_bits());
    }
    inputs
}

/// The number of random inputs of each kind a control of tests/core-math
/// compares on (CORE_MATH_CONTROL_RANDOM, which only its `control` sets), or
/// none outside a control. A control claims that its test fails on the
/// altered crate; a wrong result on a subset of the inputs is one in the full
/// sweep too (each input is compared on its own), so the subset loses no
/// evidence, and a mutation it misses fails the control loudly.
fn control_random() -> Option<usize> {
    let value = std::env::var("CORE_MATH_CONTROL_RANDOM").ok()?;
    Some(
        value
            .parse()
            .unwrap_or_else(|_| panic!("CORE_MATH_CONTROL_RANDOM is not a count: {value}")),
    )
}

/// The first `n` inputs of each random kind, in order: values the full set
/// holds at the same places within each kind.
fn first_of_each_kind(random: &[u64], stride: usize, n: usize) -> Vec<u64> {
    prefixes(
        random,
        RANDOM_PER_KIND * stride,
        n.min(RANDOM_PER_KIND) * stride,
    )
}

/// The first `take` words of each of the three kinds of `kind` words.
fn prefixes(random: &[u64], kind: usize, take: usize) -> Vec<u64> {
    assert_eq!(random.len(), 3 * kind, "three random kinds");
    random
        .chunks(kind)
        .flat_map(|inputs| &inputs[..take])
        .copied()
        .collect()
}

#[test]
fn a_controls_random_inputs_are_the_full_sets_first_of_each_kind() {
    let random: Vec<u64> = (0..30).collect();
    assert_eq!(prefixes(&random, 10, 2), [0, 1, 10, 11, 20, 21]);
    assert_eq!(prefixes(&random, 10, 10), random);
    assert_eq!(prefixes(&random, 10, 0), Vec::<u64>::new());
}

/// All the inputs of a function, as bit patterns (one per argument), in the
/// order of CORE-MATH's worst cases, the special values and the random ones,
/// with the number of words of each kind.
pub struct Inputs {
    pub all: Vec<u64>,
    pub worst: usize,
    pub special: usize,
    pub random: usize,
}

impl Inputs {
    /// Builds the inputs of `case`. The worst cases are parsed by `oracle`.
    pub fn build(case: &Case, oracle: &Path) -> Inputs {
        let worst_cases = environment("CORE_MATH_WORST_CASES")
            .join(case.name)
            .join(format!("{}.wc", case.name));
        let stride = case.port.arity();
        let wc = run_oracle(
            oracle,
            &[if stride == 1 { "parse" } else { "parse2" }],
            &worst_cases,
        );
        if case.name == "lgamma" {
            assert!(
                wc.contains(&0x3ff0_6200_cb0c_e568),
                "missing CORE-MATH 8ef826f5 witness"
            );
        }
        let special = special_inputs(case);
        let mut random = random_inputs(case);
        match control_random() {
            Some(n) => random = first_of_each_kind(&random, stride, n),
            None => assert!(
                random.len() / stride >= 10_000_000,
                "the random inputs are too few: {}",
                random.len() / stride
            ),
        }
        let mut all = wc.clone();
        all.extend(&special);
        all.extend(&random);
        Inputs {
            all,
            worst: wc.len(),
            special: special.len(),
            random: random.len(),
        }
    }
}
