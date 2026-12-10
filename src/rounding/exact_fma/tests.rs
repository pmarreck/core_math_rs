//! The integer fused multiply-add: every triple of small formats against
//! the exact value rounded by brute force (the nearest representable values
//! found in a sorted list of all of them), and binary64 against the
//! hardware's fused multiply-add to nearest and the exact value as an
//! integer in the directed modes.

use super::super::tests::{Rng, bits_of, fits, reference, split};
use super::super::{Downward, Nearest, Rounding, TowardZero, Upward};
use super::*;

const MODES: [RoundingMode; 4] = [
    RoundingMode::Nearest,
    RoundingMode::Upward,
    RoundingMode::Downward,
    RoundingMode::TowardZero,
];

/// Every positive finite value of the format: the subnormals (at `min_q`)
/// and, for each exponent, the normal significands.
fn positive_values(f: &Format) -> Vec<Value> {
    let normal = 1u128 << (f.precision - 1);
    let mut values: Vec<Value> = (1..normal)
        .map(|m| Value {
            negative: false,
            m,
            q: f.min_q,
        })
        .collect();
    for q in f.min_q..=f.max_top - (f.precision as i32 - 1) {
        values.extend((normal..normal << 1).map(|m| Value {
            negative: false,
            m,
            q,
        }));
    }
    values
}

/// A value as an integer, in units of `2^(2 min_q)` (every product and sum
/// of the format is one).
fn scaled(f: &Format, v: Value) -> i128 {
    let magnitude = (v.m as i128) << (v.q - 2 * f.min_q);
    if v.negative { -magnitude } else { magnitude }
}

/// The exact nonzero `x` rounded in `mode` by brute force: the representable
/// values just below and just above its magnitude in the sorted list, with
/// the one past the largest standing for overflow.
fn brute(f: &Format, sorted: &[(i128, Value)], mode: RoundingMode, x: i128) -> Rounded {
    let negative = x < 0;
    let magnitude = x.abs();
    let zero = Value {
        negative,
        m: 0,
        q: f.min_q,
    };
    let at = sorted.partition_point(|&(s, _)| s < magnitude);
    if at < sorted.len() && sorted[at].0 == magnitude {
        let v = sorted[at].1;
        return Rounded::Finite(Value { negative, ..v });
    }
    let below = if at == 0 { (0, zero) } else { sorted[at - 1] };
    let above = sorted.get(at).copied();
    let away = |above: Option<(i128, Value)>| match above {
        Some((_, v)) => Rounded::Finite(Value { negative, ..v }),
        None => Rounded::Overflow(negative),
    };
    let toward = Rounded::Finite(Value {
        negative,
        ..below.1
    });
    match mode {
        RoundingMode::TowardZero => toward,
        RoundingMode::Upward if negative => toward,
        RoundingMode::Downward if !negative => toward,
        RoundingMode::Upward | RoundingMode::Downward => away(above),
        RoundingMode::Nearest => {
            // past the largest, the next value would be 2^(max_top + 1)
            let next = above.map_or(1i128 << (f.max_top + 1 - 2 * f.min_q), |(s, _)| s);
            let (down, up) = (magnitude - below.0, next - magnitude);
            let even_below = below.1.m & 1 == 0;
            if down < up || (down == up && even_below) {
                toward
            } else {
                away(above)
            }
        }
    }
}

/// A result as IEEE 754 gives it: its sign (a zero's included) and its
/// magnitude in units of `2^(2 min_q)`, or `None` for an infinity. An
/// overflow is the infinity of its sign when the mode rounds toward that
/// infinity (and to nearest), and otherwise the largest finite value.
fn ieee(f: &Format, mode: RoundingMode, r: Rounded) -> (bool, Option<i128>) {
    match r {
        Rounded::Finite(v) => (v.negative, Some(scaled(f, v).abs())),
        Rounded::Overflow(negative) => {
            let infinite = match mode {
                RoundingMode::Nearest => true,
                RoundingMode::Upward => !negative,
                RoundingMode::Downward => negative,
                RoundingMode::TowardZero => false,
            };
            let shift = f.max_top + 1 - f.precision as i32 - 2 * f.min_q;
            let largest = ((1i128 << f.precision) - 1) << shift;
            (negative, if infinite { None } else { Some(largest) })
        }
    }
}

/// Every triple of nonzero values of the format, in every mode.
fn every_triple(f: &Format) {
    let positive = positive_values(f);
    let mut sorted: Vec<(i128, Value)> = positive.iter().map(|&v| (scaled(f, v), v)).collect();
    sorted.sort_by_key(|&(s, _)| s);
    let all: Vec<Value> = positive
        .iter()
        .flat_map(|&v| {
            [
                v,
                Value {
                    negative: true,
                    ..v
                },
            ]
        })
        .collect();
    let mut checked = 0u64;
    for &a in &all {
        for &b in &all {
            for &c in &all {
                let p = {
                    let m = ((a.m * b.m) as i128) << (a.q + b.q - 2 * f.min_q);
                    if a.negative != b.negative { -m } else { m }
                };
                let exact = p + scaled(f, c);
                for mode in MODES {
                    let got = fma_core(f, mode, a, b, c);
                    let want = if exact == 0 {
                        let negative = mode == RoundingMode::Downward;
                        Rounded::Finite(Value {
                            negative,
                            m: 0,
                            q: f.min_q,
                        })
                    } else {
                        brute(f, &sorted, mode, exact)
                    };
                    assert!(
                        ieee(f, mode, got) == ieee(f, mode, want),
                        "{mode:?}: {a:?} * {b:?} + {c:?} = {exact} units: got {got:?}, want {want:?}"
                    );
                    checked += 1;
                }
            }
        }
    }
    assert_eq!(checked, 4 * (all.len() as u64).pow(3));
}

#[test]
fn every_triple_of_a_format_of_three_bits_rounds_as_the_exact_value_does() {
    // window 2 precision + 4, the least the core allows
    every_triple(&Format {
        precision: 3,
        min_q: -6,
        max_top: 4,
        window: 10,
    });
}

#[test]
fn every_triple_of_a_format_of_four_bits_rounds_as_the_exact_value_does() {
    every_triple(&Format {
        precision: 4,
        min_q: -7,
        max_top: 4,
        window: 12,
    });
    every_triple(&Format {
        precision: 4,
        min_q: -5,
        max_top: 3,
        window: 17,
    });
}

/// A double of random sign, significand and exponent within `spread` of
/// `center` (at most 1023), subnormal where the exponent is below -1022.
fn random(rng: &mut Rng, center: i64, spread: i64) -> f64 {
    let exponent = (center + (rng.next() % (2 * spread as u64 + 1)) as i64 - spread).min(1023);
    let fraction = rng.next() & ((1 << 52) - 1);
    let sign = rng.next() & (1 << 63);
    let x = if exponent < -1022 {
        f64::from_bits(fraction >> (-1022 - exponent).min(53))
    } else {
        f64::from_bits(((exponent + 1023) as u64) << 52 | fraction)
    };
    f64::from_bits(x.to_bits() | sign)
}

/// Triples around the edges `round_fma`'s other path leaves to this one:
/// products near the least subnormal and near overflow, addends of every
/// size, and addends that cancel the product.
fn random_triple(rng: &mut Rng) -> (f64, f64, f64) {
    let kind = rng.next() % 4;
    let (a, b) = match kind {
        0 => (random(rng, -537, 40), random(rng, -537, 40)),
        1 => (random(rng, -1000, 80), random(rng, -40, 40)),
        2 => (random(rng, 511, 4), random(rng, 511, 4)),
        _ => (random(rng, 0, 1100), random(rng, 0, 1100)),
    };
    let c = match rng.next() % 3 {
        0 => -(a * b) * random(rng, 0, 2).abs(),
        1 => random(rng, -1060, 30),
        _ => random(rng, 0, 1080),
    };
    (a, b, c)
}

#[test]
fn binary64_to_nearest_is_the_hardware_fma() {
    let mut rng = Rng(0x6578_6163_7466_6d61);
    for _ in 0..2_000_000 {
        let (a, b, c) = random_triple(&mut rng);
        if a == 0.0 || b == 0.0 || c == 0.0 || !c.is_finite() {
            continue;
        }
        let want = crate::fma::fma(a, b, c);
        let got = exact_fma::<Nearest>(a, b, c);
        assert!(
            got.to_bits() == want.to_bits(),
            "{} * {} + {}: got {}, want {}",
            bits_of(a),
            bits_of(b),
            bits_of(c),
            bits_of(got),
            bits_of(want)
        );
    }
}

fn check_directed<R: Rounding>(a: f64, b: f64, c: f64) -> bool {
    let ((ma, qa), (mb, qb), (mc, qc)) = (split(a), split(b), split(c));
    let (mp, qp) = (ma * mb, qa + qb);
    let q = qp.min(qc);
    if !fits(&[(mp, qp), (mc, qc)], q) {
        return false;
    }
    let m = (mp << (qp - q)) + (mc << (qc - q));
    if m == 0 {
        return false;
    }
    let want = reference(m, q, R::MODE);
    let got = exact_fma::<R>(a, b, c);
    assert!(
        got.to_bits() == want.to_bits(),
        "{:?}: {} * {} + {}: got {}, want {}",
        R::MODE,
        bits_of(a),
        bits_of(b),
        bits_of(c),
        bits_of(got),
        bits_of(want)
    );
    true
}

#[test]
fn binary64_in_the_directed_modes_rounds_as_the_exact_value_does() {
    let mut rng = Rng(0x6469_7265_6374_6564);
    let mut checked = 0;
    for _ in 0..1_000_000 {
        // exponents close enough for the exact value to fit an i128
        let a = random(&mut rng, -1000, 60);
        let b = random(&mut rng, -40, 20);
        let c = match rng.next() % 2 {
            0 => -(a * b) * random(&mut rng, 0, 1).abs(),
            _ => random(&mut rng, -1050, 25),
        };
        if a == 0.0 || b == 0.0 || c == 0.0 {
            continue;
        }
        if check_directed::<Upward>(a, b, c) {
            checked += 1;
        }
        check_directed::<Downward>(a, b, c);
        check_directed::<TowardZero>(a, b, c);
    }
    assert!(checked > 300_000, "only {checked} triples fit");
}
