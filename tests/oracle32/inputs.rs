//! The inputs each binary32 function is compared on: the special values and
//! random values from a fixed seed, as tests/oracle/inputs.rs has them for
//! binary64. CORE-MATH has no worst-case file for the univariate binary32
//! functions (its binary32 worst cases are those of the functions of two
//! arguments), and the exhaustive campaign (tools/exhaustive32) compares
//! every input outside `./test`.

use super::Case;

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
fn special_inputs(case: &Case) -> Vec<u32> {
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

fn name_seed(name: &str) -> u64 {
    name.bytes().fold(0xcbf2_9ce4_8422_2325, |h, byte| {
        (h ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3)
    })
}

fn random_inputs(case: &Case) -> Vec<u32> {
    let mut rng = Rng(0x434f_5245_4d41_5448 ^ name_seed(case.name));
    let mut inputs = Vec::with_capacity(3 * RANDOM_PER_KIND);
    let sign = |rng: &mut Rng| {
        if case.positive {
            0
        } else {
            (rng.next_u64() as u32) & SIGN
        }
    };
    // Uniform bit patterns: every exponent equally likely.
    for _ in 0..RANDOM_PER_KIND {
        let bits = (rng.next_u64() >> 16) as u32;
        inputs.push(if case.positive { bits & !SIGN } else { bits });
    }
    // Uniform exponents of the range that matters, random mantissas.
    let (low, high) = case.exponents;
    for _ in 0..RANDOM_PER_KIND {
        let exponent = low + (rng.next_u64() as u32) % (high - low + 1);
        inputs.push(sign(&mut rng) | exponent << 23 | ((rng.next_u64() >> 16) as u32 & MANTISSA));
    }
    // Uniform values of an interval.
    let (low, high) = case.interval;
    for _ in 0..RANDOM_PER_KIND {
        inputs.push(((f64::from(low) + f64::from(high - low) * rng.unit()) as f32).to_bits());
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

/// The first `take` inputs of each of the three kinds, in order.
fn prefixes(random: &[u32], kind: usize, take: usize) -> Vec<u32> {
    assert_eq!(random.len(), 3 * kind, "three random kinds");
    random
        .chunks(kind)
        .flat_map(|inputs| &inputs[..take])
        .copied()
        .collect()
}

#[test]
fn a_controls_random_inputs_are_the_full_sets_first_of_each_kind() {
    let random: Vec<u32> = (0..30).collect();
    assert_eq!(prefixes(&random, 10, 2), [0, 1, 10, 11, 20, 21]);
    assert_eq!(prefixes(&random, 10, 10), random);
    assert_eq!(prefixes(&random, 10, 0), Vec::<u32>::new());
}

/// All the inputs of a function, as bit patterns, with the number of each kind.
pub struct Inputs {
    pub all: Vec<u32>,
    pub special: usize,
    pub random: usize,
}

impl Inputs {
    pub fn build(case: &Case) -> Inputs {
        let special = special_inputs(case);
        let mut random = random_inputs(case);
        match control_random() {
            Some(n) => random = prefixes(&random, RANDOM_PER_KIND, n.min(RANDOM_PER_KIND)),
            None => assert!(
                random.len() >= 10_000_000,
                "the random inputs are too few: {}",
                random.len()
            ),
        }
        let mut all = special.clone();
        all.extend(&random);
        Inputs {
            all,
            special: special.len(),
            random: random.len(),
        }
    }
}
