//! The special inputs of tgamma and lgamma: the integers and half-integers
//! (where the gamma functions are exact, infinite or undefined, and where the
//! accurate paths of tgamma split the argument), the places the C changes
//! branch, and a spread of arguments in every unit interval of the range
//! where the results are not trivial.

use crate::{Rng, SIGN, around};
use std::path::PathBuf;

/// The value of a C hexadecimal floating constant such as `-0x1.ee9a5ac162dc1p-2`
/// (at most 53 significant bits, so the conversion is exact).
fn hex_float(text: &str) -> f64 {
    let (negative, rest) = match text.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, text),
    };
    let rest = rest.strip_prefix("0x").expect("a hexadecimal constant");
    let (mantissa, exponent) = rest.split_once('p').expect("a binary exponent");
    let (integer, fraction) = mantissa.split_once('.').unwrap_or((mantissa, ""));
    let digits = u64::from_str_radix(&format!("{integer}{fraction}"), 16).unwrap();
    let exponent = exponent.parse::<i32>().unwrap() - 4 * fraction.len() as i32;
    // Two exact steps, so that neither factor leaves the range of a double.
    let half = exponent / 2;
    let value = digits as f64 * 2f64.powi(half) * 2f64.powi(exponent - half);
    if negative { -value } else { value }
}

/// The arguments of the table of exceptions `db[][3]` of CORE-MATH's NAME.c (the
/// first column of each row): the inputs on which the approximation of the accurate
/// path is not enough, read from the pinned C source itself.
fn database_arguments(function: &str) -> Vec<u64> {
    let root =
        PathBuf::from(std::env::var_os("CORE_MATH_WORST_CASES").expect("CORE_MATH_WORST_CASES"));
    let source =
        std::fs::read_to_string(root.join(function).join(format!("{function}.c"))).unwrap();
    let table = source
        .split("db[][3] = {")
        .nth(1)
        .expect("the table db[][3]");
    let table = table.split("};").next().unwrap();
    let mut arguments = Vec::new();
    for line in table
        .lines()
        .filter(|line| !line.trim_start().starts_with("//"))
    {
        let Some(open) = line.find('{') else { continue };
        let Some(first) = line[open + 1..].split(',').next() else {
            continue;
        };
        arguments.push(hex_float(first.trim()).to_bits());
    }
    assert!(arguments.len() > 10, "the table of {function} was not read");
    arguments
}

/// Every integer and half-integer from -200 to 200, each with its neighbors,
/// and 200 random arguments in each unit interval (the accurate paths run on
/// the few that the fast paths cannot decide).
fn integers(inputs: &mut Vec<u64>, seed: u64) {
    for k in -400..=400i32 {
        around(inputs, (f64::from(k) / 2.0).to_bits(), 4);
    }
    let mut rng = Rng(seed);
    for k in -200..=200i32 {
        for _ in 0..200 {
            inputs.push((f64::from(k) + rng.unit()).to_bits());
        }
    }
}

/// tgamma: the places the C changes branch (|x| < 2^-112 and 2^-1024, 1/4, -3,
/// 4, -184 and the overflow threshold, tgamma.c lines 641-800), the neighborhood
/// of each, and the underflow range of the negative arguments.
pub fn tgamma_extra(inputs: &mut Vec<u64>) {
    for bits in database_arguments("tgamma") {
        around(inputs, bits, 3);
    }
    integers(inputs, 0x5447_414d_4d41_0001);
    for bits in [
        0x38f0_0000_0000_0000, // 2^-112
        0x0004_0000_0000_0000, // 2^-1024
        0x0010_0000_0000_0000, // 2^-1022
        0x3fd0_0000_0000_0000, // 1/4
        0x4008_0000_0000_0000, // 3
        0x4010_0000_0000_0000, // 4
        0x4067_0000_0000_0000, // 184
        0x4065_6000_0000_0000, // 171
        0x4065_73fa_e561_f648, // the overflow threshold
    ] {
        around(inputs, bits, 200);
    }
    // Negative arguments between -171 and -184, where the results are
    // subnormal and then underflow.
    let mut rng = Rng(0x5447_414d_4d41_0002);
    for _ in 0..200_000 {
        let x = -(170.0 + 15.0 * rng.unit());
        inputs.push(x.to_bits());
    }
    // Tiny arguments of both signs.
    for _ in 0..50_000 {
        let exponent = rng.next_u64() % 0x40;
        let mantissa = rng.next_u64() & ((1 << 52) - 1);
        let bits = (0x3a0 + exponent) << 52 | mantissa;
        inputs.push(bits);
        inputs.push(bits | SIGN);
    }
}

/// lgamma: the branches of the C (lgamma.c: 2^-75, 1/32, 1/2, the intervals of the
/// piecewise approximation, 8.29541, 2^52 and the overflow limit, as bits of |x|), the
/// arguments of its table of exceptions, the places where lgamma is zero or tiny
/// (1, 2 and the roots at the negative arguments, where the accurate path expands
/// around them), and negative arguments down to -11, where the sign of the gamma
/// function alternates.
pub fn lgamma_extra(inputs: &mut Vec<u64>) {
    for bits in database_arguments("lgamma") {
        around(inputs, bits, 3);
    }
    integers(inputs, 0x4c47_414d_4d41_0001);
    // The bounds `ubrd` of the intervals (lgamma.c lines 761-764), as the high bits of |x|.
    for ubrd in [
        0x1ff_0000u64,
        0x1ff_146c,
        0x1ff_2b7b,
        0x1ff_4532,
        0x1ff_614c,
        0x1ff_8310,
        0x1ff_93f7,
        0x1ff_a880,
        0x1ff_c05e,
        0x1ff_db73,
        0x1ff_f8a5,
        0x200_1147,
        0x200_2703,
        0x200_41ac,
        0x200_622a,
        0x200_84d9,
        0x200_9ce7,
        0x200_ba2c,
        0x200_ddd7,
        0x201_04ba,
    ] {
        around(inputs, ubrd << 37, 200);
    }
    for bits in [
        0x3b40_0000_0000_0000, // 2^-75
        0x3fa0_0000_0000_0000, // 1/32
        0x3fe0_0000_0000_0000, // 1/2
        0x3ff0_0000_0000_0000, // 1
        0x4000_0000_0000_0000, // 2
        0x4330_0000_0000_0000, // 2^52
        0x4630_0000_0000_0000, // 2^100
        0x7f57_54c0_0000_0000, // the change of the large expansion
        0x7f57_54d9_278b_51a6, // the overflow limit
    ] {
        around(inputs, bits, 200);
    }
    // The argument near each root of lgamma between -2.4 and -10.5, in units of the
    // last place (the expansions of the accurate path are centered on them).
    let mut rng = Rng(0x4c47_414d_4d41_0002);
    for _ in 0..300_000 {
        inputs.push((-(0.5 + 10.5 * rng.unit())).to_bits());
    }
    for _ in 0..50_000 {
        let exponent = rng.next_u64() % 0x40;
        let mantissa = rng.next_u64() & ((1 << 52) - 1);
        let bits = (0x3a0 + exponent) << 52 | mantissa;
        inputs.push(bits);
        inputs.push(bits | SIGN);
    }
    // Huge arguments of both signs.
    for _ in 0..20_000 {
        let exponent = 0x7f0 + rng.next_u64() % 0x10;
        let mantissa = rng.next_u64() & ((1 << 52) - 1);
        let bits = exponent << 52 | mantissa;
        inputs.push(bits);
        inputs.push(bits | SIGN);
    }
}
