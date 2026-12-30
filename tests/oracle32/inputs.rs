//! The inputs each binary32 function is compared on: the special values and
//! random values from a fixed seed, as tests/oracle/inputs.rs has them for
//! binary64. CORE-MATH has no worst-case file for the univariate binary32
//! functions (its binary32 worst cases are those of the functions of two
//! arguments), and the exhaustive campaign (tools/exhaustive32) compares
//! every input outside `./test`.
//!
//! The inputs are a flat list of words: one for each call of a function of one
//! argument, two (the arguments in the C's order) for a function of two. A
//! function of two arguments has, besides its special and random pairs,
//! CORE-MATH's worst cases (`NAME.wc`), which the oracle parses.

use super::run::{environment, run_oracle_file};
use super::{Case, Range};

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

pub const SIGN: u32 = 1 << 31;
pub const MANTISSA: u32 = (1 << 23) - 1;

/// `bits` and its `radius` neighbors on each side, and the same of the
/// negative number.
pub fn around(inputs: &mut Vec<u32>, bits: u32, radius: u32) {
    for delta in 0..=radius {
        for center in [bits & !SIGN, bits | SIGN] {
            inputs.push(center.wrapping_add(delta));
            inputs.push(center.wrapping_sub(delta));
        }
    }
}

/// The special values: every exponent with the mantissas at the edges of its
/// range and its neighbors, quiet and signaling NaNs with payloads, the
/// integers and their reciprocals, and each place where the C changes branch or
/// where the results change character (the case's thresholds).
fn special_singles(case: &Case) -> Vec<u32> {
    let mut inputs = vec![0, SIGN];
    for exponent in 0..=0xffu32 {
        for mantissa in [0, 1, 2, 0x20_0000, 0x40_0000, MANTISSA - 1, MANTISSA] {
            let bits = exponent << 23 | mantissa;
            inputs.push(bits);
            inputs.push(bits | SIGN);
        }
        around(&mut inputs, exponent << 23, 8);
    }
    // Quiet and signaling NaNs with payloads, both signs.
    for bits in [
        0x7f80_0001,
        0x7fa0_0000,
        0x7fc0_0000,
        0x7fc0_0001,
        0x7fff_ffff,
    ] {
        inputs.push(bits);
        inputs.push(bits | SIGN);
    }
    // The integers and their reciprocals.
    for n in 1..=4096u32 {
        let x = n as f32;
        for value in [x, 1.0 / x, x + 0.5, 0.5 - 1.0 / (x + 1.0)] {
            inputs.push(value.to_bits());
            inputs.push((-value).to_bits());
        }
    }
    for &bits in case.thresholds {
        around(&mut inputs, bits, 64);
    }
    (case.extra)(&mut inputs);
    inputs
}

/// The core values every pair of special inputs is built from: zeros, infinities, NaNs of
/// both kinds and signs, the small integers and halves, powers of two, the extremes of the
/// normal and subnormal ranges, and the neighbors of one.
pub fn core_values() -> Vec<u32> {
    let mut core = vec![
        0,
        SIGN,
        0x7f80_0000,
        0xff80_0000,
        0x7fc0_0000,
        0xffc0_0000,
        0x7fc0_0001,
        0x7f80_0001,
        0xff80_0001,
        0x7fa0_0000,
        0xffa0_0000,
        0x7fff_ffff,
        0x7f7f_ffff,
        0xff7f_ffff,
        0x0080_0000,
        0x8080_0000,
        0x007f_ffff,
        0x807f_ffff,
        1,
        0x8000_0001,
    ];
    for x in [
        1.0f32, 2.0, 0.5, 3.0, 4.0, 0.25, 10.0, 0.1, 1.5, 100.0, 0.75, 1e-3, 7.0, 5.0, 1e10, 1e-10,
        16.0, 128.0, 0.9, 1.1,
    ] {
        core.push(x.to_bits());
        core.push((-x).to_bits());
    }
    for exponent in (1..=0xfeu32).step_by(9) {
        core.push(exponent << 23);
        core.push(exponent << 23 | SIGN);
    }
    for delta in 1..=2u32 {
        for base in [0x3f80_0000u32, 0xbf80_0000] {
            core.push(base + delta);
            core.push(base - delta);
        }
    }
    core.sort_unstable();
    core.dedup();
    core
}

/// The special pairs: the core values with each other, the edges of every exponent and the
/// case's thresholds each against the core values (in both places), and the case's own pairs.
fn special_pairs(case: &Case) -> Vec<u32> {
    let core = core_values();
    let mut singles = Vec::new();
    for exponent in 0..=0xffu32 {
        for mantissa in [0, 1, 0x40_0000, MANTISSA - 1, MANTISSA] {
            let bits = exponent << 23 | mantissa;
            singles.push(bits);
            singles.push(bits | SIGN);
        }
    }
    for &bits in case.thresholds {
        around(&mut singles, bits, 3);
    }
    let mut inputs = Vec::new();
    for &x in &core {
        for &y in &core {
            inputs.extend([x, y]);
        }
    }
    for &x in &singles {
        for &y in core.iter().step_by(2) {
            inputs.extend([x, y, y, x]);
        }
    }
    (case.extra)(&mut inputs);
    inputs
}

fn special_inputs(case: &Case) -> Vec<u32> {
    match case.port.arity() {
        1 => special_singles(case),
        _ => special_pairs(case),
    }
}

fn name_seed(name: &str) -> u64 {
    name.bytes().fold(0xcbf2_9ce4_8422_2325, |h, byte| {
        (h ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3)
    })
}

/// One random argument of kind `kind` (0: uniform bit patterns, 1: random mantissas with
/// exponents spread over the range that matters, 2: uniform values of an interval).
fn random_argument(rng: &mut Rng, kind: usize, range: &Range) -> u32 {
    let sign = |rng: &mut Rng| {
        if range.positive {
            0
        } else {
            (rng.next_u64() as u32) & SIGN
        }
    };
    match kind {
        // Uniform bit patterns: every exponent equally likely.
        0 => {
            let bits = (rng.next_u64() >> 16) as u32;
            if range.positive { bits & !SIGN } else { bits }
        }
        // Uniform exponents of the range that matters, random mantissas.
        1 => {
            let (low, high) = range.exponents;
            let exponent = low + (rng.next_u64() as u32) % (high - low + 1);
            sign(rng) | exponent << 23 | ((rng.next_u64() >> 16) as u32 & MANTISSA)
        }
        // Uniform values of an interval.
        _ => {
            let (low, high) = range.interval;
            ((f64::from(low) + f64::from(high - low) * rng.unit()) as f32).to_bits()
        }
    }
}

fn random_inputs(case: &Case) -> Vec<u32> {
    let mut rng = Rng(0x434f_5245_4d41_5448 ^ name_seed(case.name));
    let arity = case.port.arity();
    let mut inputs = Vec::with_capacity(3 * RANDOM_PER_KIND * arity);
    for kind in 0..3 {
        for _ in 0..RANDOM_PER_KIND {
            for range in &case.ranges[..arity] {
                inputs.push(random_argument(&mut rng, kind, range));
            }
            if let (1, 2, Some(spread)) = (kind, arity, case.spread) {
                // The second exponent near the first one.
                let n = inputs.len();
                let first = i64::from(inputs[n - 2] >> 23 & 0xff);
                let offset =
                    (rng.next_u64() % (2 * u64::from(spread) + 1)) as i64 - i64::from(spread);
                let exponent = (first + offset).clamp(0, 0xfe) as u32;
                inputs[n - 1] = inputs[n - 1] & (SIGN | MANTISSA) | exponent << 23;
            }
        }
    }
    inputs
}

/// The number of random inputs of each kind a control of tests/core-math
/// compares on (CORE_MATH_CONTROL_RANDOM, which only its `control` sets), or
/// none outside a control. A wrong result on a subset of the inputs is one in
/// the full sweep too (each input is compared on its own), so the subset loses
/// no evidence, and a mutation it misses fails the control loudly.
fn control_random() -> Option<usize> {
    let value = std::env::var("CORE_MATH_CONTROL_RANDOM").ok()?;
    Some(
        value
            .parse()
            .unwrap_or_else(|_| panic!("CORE_MATH_CONTROL_RANDOM is not a count: {value}")),
    )
}

/// The first `take` inputs of each of the three kinds, in order; an input is `arity` words.
fn prefixes(random: &[u32], kind: usize, take: usize, arity: usize) -> Vec<u32> {
    assert_eq!(random.len(), 3 * kind * arity, "three random kinds");
    random
        .chunks(kind * arity)
        .flat_map(|inputs| &inputs[..take * arity])
        .copied()
        .collect()
}

#[test]
fn a_controls_random_inputs_are_the_full_sets_first_of_each_kind() {
    let random: Vec<u32> = (0..30).collect();
    assert_eq!(prefixes(&random, 10, 2, 1), [0, 1, 10, 11, 20, 21]);
    assert_eq!(prefixes(&random, 10, 10, 1), random);
    assert_eq!(prefixes(&random, 10, 0, 1), Vec::<u32>::new());
    // Two words for each input: the first two inputs of each kind of five.
    assert_eq!(
        prefixes(&random, 5, 2, 2),
        [0, 1, 2, 3, 10, 11, 12, 13, 20, 21, 22, 23]
    );
}

/// All the inputs of a function, as bit patterns (`arity` words each, flat), with the number of
/// inputs of each kind.
pub struct Inputs {
    pub all: Vec<u32>,
    pub arity: usize,
    pub worst: usize,
    pub special: usize,
    pub random: usize,
}

impl Inputs {
    pub fn build(case: &Case) -> Inputs {
        let arity = case.port.arity();
        let worst = match case.worst_cases {
            Some(file) => {
                let path = environment("CORE_MATH_WORST_CASES32").join(file);
                run_oracle_file(&environment("CORE_MATH_ORACLE32"), &["parse2"], &path)
            }
            None => Vec::new(),
        };
        let special = special_inputs(case);
        let mut random = random_inputs(case);
        match control_random() {
            Some(n) => random = prefixes(&random, RANDOM_PER_KIND, n.min(RANDOM_PER_KIND), arity),
            None => assert!(
                random.len() / arity >= 10_000_000,
                "the random inputs are too few: {}",
                random.len() / arity
            ),
        }
        let mut all = worst.clone();
        all.extend(&special);
        all.extend(&random);
        Inputs {
            all,
            arity,
            worst: worst.len() / arity,
            special: special.len() / arity,
            random: random.len() / arity,
        }
    }
}
