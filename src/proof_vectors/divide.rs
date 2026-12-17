//! The vector families of round_div's proof: `round_scaled` (src/rounding/
//! scale.rs) and `round_div` (src/rounding/divide.rs).
//!
//! The arguments are wider than 64 bits, so these families have their own
//! reader. A `round_scaled` line is the mode, the sign (a hexadecimal digit,
//! negative when its low bit is set), `m` (32 digits) and `e` (the i64's
//! bits), then `result=` the double's bits. A `round_div` line is the mode,
//! the bits of `a` and `b`, the quotient `q` and remainder `r` of
//! divide_exactly's division (32 digits each; zero for an operand that is a
//! NaN, an infinity or a zero), then `result` (the code's), `spec` (the
//! lemma's claim) and `ieee` (the division in the mode): all three are the
//! code's result, which the proof check holds to the lemmas' definitions, so
//! that the solvers' own division agrees with the code at every line.

use super::{Rng, mode_of};
use crate::rounding::{
    Downward, Rounding, RoundingMode, TowardZero, Upward, round_div, round_scaled,
};

const ROUND_SCALED: &str = include_str!("../../tests/proofs/vectors/round_scaled.txt");
const ROUND_DIV: &str = include_str!("../../tests/proofs/vectors/round_div.txt");

fn bits_of(x: f64) -> String {
    if x.is_nan() {
        "nan".to_string()
    } else {
        format!("{:016x}", x.to_bits())
    }
}

fn scaled_in<R: Rounding>(nb: u128, m: u128, e: u128) -> String {
    format!(
        "result={}",
        bits_of(round_scaled::<R>(nb & 1 == 1, m, e as u64 as i64).0)
    )
}

/// An operand's significand and exponent, rebuilt here (not the code's).
fn decode(x: f64) -> (u64, i64) {
    let bits = x.to_bits();
    let field = ((bits >> 52) & 0x7ff) as i64;
    let fraction = bits & ((1 << 52) - 1);
    if field == 0 {
        (fraction, -1074)
    } else {
        (fraction | 1 << 52, field - 1075)
    }
}

/// The quotient and remainder of divide_exactly's division, for finite
/// nonzero operands (zero for the others).
pub(super) fn division(a: f64, b: f64) -> (u128, u128) {
    if !a.is_finite() || !b.is_finite() || a == 0.0 || b == 0.0 {
        return (0, 0);
    }
    let (ma, mb) = (decode(a).0, u128::from(decode(b).0));
    let numerator = u128::from(ma << ma.leading_zeros()) << 63;
    (numerator / mb, numerator % mb)
}

fn div_in<R: Rounding>(ab: u128, bb: u128) -> String {
    let r = bits_of(round_div::<R>(
        f64::from_bits(ab as u64),
        f64::from_bits(bb as u64),
    ));
    format!("result={r} spec={r} ieee={r}")
}

fn values_in<R: Rounding>(family: &str, args: &[u128]) -> Option<String> {
    match (family, args) {
        ("round_scaled", &[nb, m, e]) => Some(scaled_in::<R>(nb, m, e)),
        ("round_div", &[ab, bb, _, _]) => Some(div_in::<R>(ab, bb)),
        _ => None,
    }
}

/// What a family computes on `args`; `None` for another family.
fn values(family: &str, mode: RoundingMode, args: &[u128]) -> Option<String> {
    match mode {
        RoundingMode::Upward => values_in::<Upward>(family, args),
        RoundingMode::Downward => values_in::<Downward>(family, args),
        RoundingMode::TowardZero => values_in::<TowardZero>(family, args),
        RoundingMode::Nearest => None,
    }
}

/// Every line of a file is what the code computes: returns the lines' words
/// for the callers' counts.
/// A line of a vector file: its arguments and its stated values.
type Line = (Vec<u128>, String);

fn check(family: &str, text: &str) -> Vec<Line> {
    let mut lines = Vec::new();
    for line in text
        .lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty())
    {
        let words: Vec<&str> = line.split(' ').collect();
        let mode = mode_of(words[0]);
        let n = 1 + words[1..].iter().position(|w| w.contains('=')).unwrap();
        let args: Vec<u128> = words[1..n]
            .iter()
            .map(|w| u128::from_str_radix(w, 16).unwrap())
            .collect();
        let stated = words[n..].join(" ");
        let computed = values(family, mode, &args).unwrap();
        assert_eq!(
            stated, computed,
            "{family} vector {line}: the code computes {computed}"
        );
        lines.push((args, stated));
    }
    lines
}

/// Cases of round_scaled: values of every length of `m`, with the rounding
/// position's bits at a tie, just below and just above it, all ones and all
/// zeros; the top bit's exponent in the normal range, at both ends of the
/// subnormal range and around overflow; the extremes of the stated range.
fn scaled_cases() -> Vec<(bool, u128, i64)> {
    let mut rng = Rng(0x7363_616c_6564_7631);
    let mut cases = Vec::new();
    for i in 0..420 {
        let msb = (rng.next() % 128) as i64;
        let top = match i % 9 {
            0 => 1022 + (rng.next() % 3) as i64,
            1 => -1022 - (rng.next() % 80) as i64,
            2 => -1023 + (rng.next() % 3) as i64,
            _ => (rng.next() % 2000) as i64 - 1000,
        };
        let e = (top - msb).clamp(-2300, 2200);
        let top = msb + e;
        let random = (u128::from(rng.next()) << 64 | u128::from(rng.next())) & ((1u128 << msb) - 1);
        let mut m = (1u128 << msb) | random;
        let unit = (top - 52).max(-1074) - e; // the position of the rounding unit
        if (1..=msb).contains(&unit) {
            let mask = (1u128 << unit) - 1;
            let low = match rng.next() % 5 {
                0 => 1u128 << (unit - 1),
                1 => mask >> 1,
                2 => (1u128 << (unit - 1)) | 1,
                3 => mask,
                _ => 0,
            };
            m = (m & !mask) | low;
        }
        cases.push((rng.next() & 1 == 1, m, e));
    }
    for (negative, m, e) in [
        (false, 1, -1074),
        (true, 1, -1075),
        (false, 3, -1075),
        (false, 1, -2300),
        (true, u128::MAX, 2200),
        (false, u128::MAX, -2300),
        (false, (1 << 53) - 1, 971),
        (false, (1 << 54) - 1, 970),
        (true, (1 << 54) - 1, 970),
        (false, 1 << 127, -1150),
        (false, 1 << 127, -1151),
        (false, (1 << 127) | 1, -1151),
    ] {
        cases.push((negative, m, e));
    }
    cases
}

/// Pairs for round_div: the special operands against each other, exact
/// quotients, and finite pairs whose quotients are normal, subnormal,
/// overflowing or underflowing, with subnormal operands among them.
fn div_cases() -> Vec<(f64, f64)> {
    let special = [
        0.0,
        -0.0,
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::from_bits(1),
        -f64::from_bits(1),
        f64::MIN_POSITIVE,
        f64::MAX,
        -f64::MAX,
        1.0,
        -3.0,
    ];
    let mut pairs = Vec::new();
    for &a in &special {
        for &b in &special {
            pairs.push((a, b));
        }
    }
    let mut rng = Rng(0x6469_7669_6465_7231);
    let fraction = |rng: &mut Rng| rng.next() & ((1 << 52) - 1);
    for i in 0..380 {
        let (fa, fb) = match i % 4 {
            0 => (0x3ff - 60 + rng.next() % 121, 0x3ff - 60 + rng.next() % 121),
            1 => (1 + rng.next() % 2046, 1 + rng.next() % 2046),
            2 => (rng.next() % 3, 1 + rng.next() % 2046),
            _ => (1 + rng.next() % 2046, rng.next() % 3),
        };
        let (sa, sb) = ((rng.next() & 1) << 63, (rng.next() & 1) << 63);
        let a = f64::from_bits(sa | fa << 52 | fraction(&mut rng));
        let mut b = f64::from_bits(sb | fb << 52 | fraction(&mut rng));
        if i % 7 == 0 {
            // an exact quotient: a is b times a small integer
            let k = 1 + rng.next() % 9;
            let product = b * k as f64;
            if product.is_finite() {
                pairs.push((product, b));
                continue;
            }
            b = f64::from_bits(sb | 0x3ff << 52);
        }
        pairs.push((a, b));
    }
    pairs
}

/// Prints the lines of both families (`write_vectors` in the parent).
pub(super) fn write(modes: &[&str]) {
    for (negative, m, e) in scaled_cases() {
        for mode in modes {
            let nb = u128::from(negative);
            let line = values("round_scaled", mode_of(mode), &[nb, m, e as u64 as u128]).unwrap();
            println!(
                "round_scaled {mode} {nb:x} {m:032x} {:016x} {line}",
                e as u64
            );
        }
    }
    for (a, b) in div_cases() {
        let (q, r) = division(a, b);
        for mode in modes {
            let (ab, bb) = (a.to_bits(), b.to_bits());
            let line = values(
                "round_div",
                mode_of(mode),
                &[u128::from(ab), u128::from(bb), q, r],
            )
            .unwrap();
            println!("round_div {mode} {ab:016x} {bb:016x} {q:032x} {r:032x} {line}");
        }
    }
}

#[test]
fn the_round_scaled_vectors_are_what_the_code_computes() {
    let lines = check("round_scaled", ROUND_SCALED);
    let count = |f: &dyn Fn(&Line) -> bool| lines.iter().filter(|l| f(l)).count();
    let overflow = count(&|l| {
        l.1.contains("result=7ff0")
            || l.1.contains("result=fff0")
            || l.1.contains("result=7fef")
            || l.1.contains("result=ffef")
    });
    let subnormal = count(&|l| l.1.starts_with("result=000") || l.1.starts_with("result=800"));
    let negative = count(&|l| l.0[0] & 1 == 1);
    assert!(
        lines.len() >= 1200 && overflow >= 30 && subnormal >= 100 && negative >= 400,
        "round_scaled vectors: {} lines, {overflow} overflowing, {subnormal} subnormal, {negative} negative",
        lines.len()
    );
}

#[test]
fn the_round_div_vectors_are_what_the_code_computes() {
    let lines = check("round_div", ROUND_DIV);
    let mut inexact = 0;
    let mut exact = 0;
    let mut special = 0;
    for (args, _) in &lines {
        let (a, b) = (
            f64::from_bits(args[0] as u64),
            f64::from_bits(args[1] as u64),
        );
        // the quotient and remainder stated are the division's
        assert_eq!((args[2], args[3]), division(a, b));
        if a.is_finite() && b.is_finite() && a != 0.0 && b != 0.0 {
            // the defining property, for the lemmas' hypothesis
            let mb = u128::from(decode(b).0);
            let ma = decode(a).0;
            assert_eq!(
                args[2] * mb + args[3],
                u128::from(ma << ma.leading_zeros()) << 63
            );
            assert!(args[3] < mb);
            if args[3] == 0 {
                exact += 1
            } else {
                inexact += 1
            }
        } else {
            special += 1;
        }
    }
    assert!(
        lines.len() >= 1200 && exact >= 60 && inexact >= 600 && special >= 250,
        "round_div vectors: {} lines, {exact} exact, {inexact} inexact, {special} special",
        lines.len()
    );
}
