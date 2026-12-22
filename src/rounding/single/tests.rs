//! The conversions and float operations against an independent computation in
//! integers, rounding the exact value by comparing the discarded bits.

use super::*;
use crate::rounding::tests::Rng;
use crate::rounding::{Downward, Nearest, TowardZero, Upward};

fn modes() -> [RoundingMode; 4] {
    [
        RoundingMode::Nearest,
        RoundingMode::Upward,
        RoundingMode::Downward,
        RoundingMode::TowardZero,
    ]
}

/// The exact value `m * 2^e` (`m` nonzero, signed) rounded to a float in the
/// mode, by integer arithmetic: the quantum of the result is 2^q with q the
/// larger of the value's exponent minus 23 and -149.
fn reference(m: i128, e: i32, mode: RoundingMode) -> f32 {
    let negative = m < 0;
    let magnitude = m.unsigned_abs();
    let top = 127 - magnitude.leading_zeros() as i32 + e; // 2^top <= |value| < 2^(top+1)
    let q = (top - 23).max(-149);
    let shift = q - e;
    let (mut n, remainder, half) = if shift <= 0 {
        (magnitude << -shift, 0u128, 1u128)
    } else if shift >= 127 {
        (0, magnitude, u128::MAX)
    } else {
        (
            magnitude >> shift,
            magnitude & ((1u128 << shift) - 1),
            1u128 << (shift - 1),
        )
    };
    let up = match mode {
        RoundingMode::Nearest => remainder > half || (remainder == half && n & 1 == 1),
        RoundingMode::Upward => !negative && remainder != 0,
        RoundingMode::Downward => negative && remainder != 0,
        RoundingMode::TowardZero => false,
    };
    n += u128::from(up);
    // n * 2^q: n <= 2^24, so the product is exact in a double.
    let value = n as f64 * f64::from_bits(((q + 1023) as u64) << 52);
    let signed = if negative { -value } else { value };
    if value > f64::from(f32::MAX) {
        // Overflow: the infinity or the largest float, as the mode says.
        let infinity = match mode {
            RoundingMode::Nearest => true,
            RoundingMode::Upward => !negative,
            RoundingMode::Downward => negative,
            RoundingMode::TowardZero => false,
        };
        return match (infinity, negative) {
            (true, false) => f32::INFINITY,
            (true, true) => f32::NEG_INFINITY,
            (false, false) => f32::MAX,
            (false, true) => -f32::MAX,
        };
    }
    signed as f32
}

/// `to_f32` in the mode named at run time.
fn convert(mode: RoundingMode, d: f64) -> f32 {
    match mode {
        RoundingMode::Nearest => to_f32::<Nearest>(d),
        RoundingMode::Upward => to_f32::<Upward>(d),
        RoundingMode::Downward => to_f32::<Downward>(d),
        RoundingMode::TowardZero => to_f32::<TowardZero>(d),
    }
}

/// `(m, e)` with `d = m * 2^e` exactly, for a finite nonzero double.
fn split(d: f64) -> (i128, i32) {
    let bits = d.to_bits();
    let exponent = ((bits >> 52) & 0x7ff) as i32;
    let fraction = (bits & ((1 << 52) - 1)) as i128;
    let (m, e) = if exponent == 0 {
        (fraction, -1074)
    } else {
        (fraction | (1 << 52), exponent - 1075)
    };
    // Without the trailing zeros, so that a float's significand has 24 bits.
    let zeros = m.trailing_zeros();
    let (m, e) = (m >> zeros, e + zeros as i32);
    (if d < 0.0 { -m } else { m }, e)
}

fn same(a: f32, b: f32) -> bool {
    a.to_bits() == b.to_bits()
}

/// Doubles near the places where the conversion changes character: the float
/// range's ends, the subnormal range, the ties and the neighbors of floats.
fn edge_doubles() -> Vec<f64> {
    let mut edges = vec![0.0, 1.0, 1.5, f64::from(f32::MAX), 3.4028235677973366e38];
    let bases = [
        f64::from(f32::MAX),
        f64::from(f32::MIN_POSITIVE),
        f64::from(f32::from_bits(1)),
        f64::from(f32::from_bits(2)),
        f64::from(f32::from_bits(0x0000_0003)),
        f64::from(f32::from_bits(0x007f_ffff)),
        1.0,
        16777217.0,
        2.0,
    ];
    for base in bases {
        // The float, its neighbors in the double grid, and the midpoints
        // with the floats next to it.
        let float = base as f32;
        let (below, above) = (next_down32(float), next_up32(float));
        let candidates = [
            f64::from(float),
            f64::from(below),
            f64::from(above),
            (f64::from(float) + f64::from(above)) / 2.0,
            (f64::from(float) + f64::from(below)) / 2.0,
        ];
        for c in candidates {
            for delta in -2i64..=2 {
                edges.push(f64::from_bits((c.to_bits() as i64 + delta) as u64));
            }
        }
    }
    // Below half the least subnormal and around it, and the overflow end.
    let least = f64::from_bits(0x36a0_0000_0000_0000); // 2^-149
    for scale in [0.25, 0.5, 0.75, 1.0, 1.25, 1.5, 2.0, 2.5] {
        edges.push(least * scale);
        edges.push(least * scale * (1.0 + f64::EPSILON));
    }
    edges.extend([f64::MIN_POSITIVE, 5e-324, 1e300, 1e-300, f64::MAX]);
    edges
}

#[test]
fn a_double_converts_to_a_float_as_the_integer_reference_rounds_it() {
    let mut count = 0usize;
    let mut check = |d: f64| {
        if d == 0.0 || !d.is_finite() {
            return;
        }
        let (m, e) = split(d);
        for mode in modes() {
            for sign in [1.0, -1.0] {
                let value = sign * d;
                let (m, e) = (if sign < 0.0 { -m } else { m }, e);
                let want = reference(m, e, mode);
                let got = convert(mode, value);
                assert!(
                    same(got, want),
                    "{mode:?}: {value:e} ({:#018x}) converts to {got:e}, not {want:e}",
                    value.to_bits()
                );
                count += 1;
            }
        }
    };
    for d in edge_doubles() {
        check(d);
    }
    let mut rng = Rng(0x4633_3200_c0de);
    for _ in 0..400_000 {
        let r = rng.next();
        // Every exponent of the double range, and then the float's range and
        // the subnormal range, which random bits hit rarely.
        check(f64::from_bits(r));
        let e = 897 + r % 252; // 2^-126 ... 2^127 with a margin
        check(f64::from_bits(e << 52 | (rng.next() & ((1 << 52) - 1))));
        let sub = 860 + r % 40; // 2^-163 ... 2^-124: the subnormal range and below it
        check(f64::from_bits(sub << 52 | (rng.next() & ((1 << 52) - 1))));
        // A value with 25 significant bits: a tie or near-tie of floats.
        let float = f32::from_bits(((rng.next() as u32) >> 1) & 0x7f7f_ffff);
        let tie = (f64::from(float) + f64::from(next_up32(float))) / 2.0;
        check(tie);
        check(f64::from_bits(tie.to_bits() + 1));
        check(f64::from_bits(tie.to_bits() - 1));
    }
    assert!(count > 4_000_000, "only {count} conversions were compared");
}

#[test]
fn infinities_zeros_and_nan_convert_as_they_are() {
    for mode in modes() {
        assert!(same(convert(mode, f64::INFINITY), f32::INFINITY));
        assert!(same(convert(mode, f64::NEG_INFINITY), f32::NEG_INFINITY));
        assert!(same(convert(mode, 0.0), 0.0));
        assert!(same(convert(mode, -0.0), -0.0));
        assert!(convert(mode, f64::NAN).is_nan());
    }
}

#[test]
fn a_float_product_sum_and_fused_product_are_rounded_once_in_the_mode() {
    let mut rng = Rng(0x006d_756c_3332);
    let pick = |rng: &mut Rng| -> f32 {
        let r = rng.next();
        // Floats of every exponent, and some close to each other in size, so
        // that sums cancel and products land in the subnormal range.
        match r % 4 {
            0 => f32::from_bits((r >> 8) as u32),
            1 => f32::from_bits((r >> 8) as u32 & 0x807f_ffff),
            2 => f32::from_bits(
                (0x3f80_0000 + (r >> 40) as u32 % 0x0200_0000) | ((r >> 8) as u32 & 0x8000_0000),
            ),
            _ => f32::from_bits(((r >> 8) as u32 & 0x80ff_ffff) | 0x0400_0000),
        }
    };
    let mut checked = 0usize;
    for _ in 0..300_000 {
        let (a, b, c) = (pick(&mut rng), pick(&mut rng), pick(&mut rng));
        if !(a.is_finite() && b.is_finite() && c.is_finite()) {
            continue;
        }
        // The exact product a*b, and the exact sums, as integers.
        let product = |mode: RoundingMode| -> Option<f32> {
            if a == 0.0 || b == 0.0 {
                return None;
            }
            let (m1, e1) = split(f64::from(a));
            let (m2, e2) = split(f64::from(b));
            Some(reference(m1 * m2, e1 + e2, mode))
        };
        for mode in modes() {
            if let Some(want) = product(mode) {
                let got = match mode {
                    RoundingMode::Nearest => mul32::<Nearest>(a, b),
                    RoundingMode::Upward => mul32::<Upward>(a, b),
                    RoundingMode::Downward => mul32::<Downward>(a, b),
                    RoundingMode::TowardZero => mul32::<TowardZero>(a, b),
                };
                assert!(
                    same(got, want),
                    "{mode:?}: {a:e} * {b:e} is {got:e}, not {want:e}"
                );
                checked += 1;
            }
            // a + c exactly: align to the smaller exponent.
            if a != 0.0 && c != 0.0 {
                let (m1, e1) = split(f64::from(a));
                let (m2, e2) = split(f64::from(c));
                let e = e1.min(e2);
                // Exponents far apart overflow the integers: those pairs are the
                // fused product's `ep - e < 100` below as well.
                let close = e1 - e < 100 && e2 - e < 100;
                let total = if close {
                    (m1 << (e1 - e) as u32) + (m2 << (e2 - e) as u32)
                } else {
                    0
                };
                if total != 0 {
                    let want = reference(total, e, mode);
                    let got = match mode {
                        RoundingMode::Nearest => add32::<Nearest>(a, c),
                        RoundingMode::Upward => add32::<Upward>(a, c),
                        RoundingMode::Downward => add32::<Downward>(a, c),
                        RoundingMode::TowardZero => add32::<TowardZero>(a, c),
                    };
                    assert!(
                        same(got, want),
                        "{mode:?}: {a:e} + {c:e} is {got:e}, not {want:e}"
                    );
                    checked += 1;
                }
            }
            // a*b + c exactly.
            if a != 0.0 && b != 0.0 && c != 0.0 {
                let (m1, e1) = split(f64::from(a));
                let (m2, e2) = split(f64::from(b));
                let (m3, e3) = split(f64::from(c));
                let (mp, ep) = (m1 * m2, e1 + e2);
                let e = ep.min(e3);
                if ep - e < 75 && e3 - e < 75 {
                    let total = (mp << (ep - e) as u32) + (m3 << (e3 - e) as u32);
                    if total != 0 {
                        let want = reference(total, e, mode);
                        let got = match mode {
                            RoundingMode::Nearest => fma32::<Nearest>(a, b, c),
                            RoundingMode::Upward => fma32::<Upward>(a, b, c),
                            RoundingMode::Downward => fma32::<Downward>(a, b, c),
                            RoundingMode::TowardZero => fma32::<TowardZero>(a, b, c),
                        };
                        assert!(
                            same(got, want),
                            "{mode:?}: fma({a:e}, {b:e}, {c:e}) is {got:e}, not {want:e}"
                        );
                        checked += 1;
                    }
                }
            }
        }
    }
    assert!(
        checked > 1_000_000,
        "only {checked} operations were compared"
    );
}

/// Operands of `fmaf` whose results the random test above never reaches: exact
/// zeros (zero operands and exact cancellations), infinities, NaNs and an
/// overflow. Each line has the bits of `a`, `b` and `c`, then of the result in
/// each mode (nearest, upward, downward, toward zero), `nan` for any NaN (its
/// bits are the NaN rule's business, `crate::nan`). IEEE 754 gives an exact
/// zero sum +0 except downward, where it is -0, and x + x keeps the sign of x;
/// an infinity or a NaN is the same in every mode. The results are those of
/// glibc's `fmaf` under `fesetround`, the software fma and the hardware
/// instruction alike.
const EDGES: &str = "
3f800000 3f800000 bf800000 00000000 00000000 80000000 00000000
bf800000 3f800000 3f800000 00000000 00000000 80000000 00000000
40400000 40a00000 c1700000 00000000 00000000 80000000 00000000
0d800000 27000000 80000001 00000000 00000000 80000000 00000000
00000000 3f800000 00000000 00000000 00000000 00000000 00000000
00000000 3f800000 80000000 00000000 00000000 80000000 00000000
80000000 3f800000 00000000 00000000 00000000 80000000 00000000
80000000 3f800000 80000000 80000000 80000000 80000000 80000000
00000000 bf800000 80000000 80000000 80000000 80000000 80000000
80000000 bf800000 80000000 00000000 00000000 80000000 00000000
00000000 3f800000 40000000 40000000 40000000 40000000 40000000
80000000 40400000 c0000000 c0000000 c0000000 c0000000 c0000000
7f800000 3f800000 00000000 7f800000 7f800000 7f800000 7f800000
7f800000 3f800000 ff000000 7f800000 7f800000 7f800000 7f800000
ff800000 3f800000 3f800000 ff800000 ff800000 ff800000 ff800000
3f800000 3f800000 7f800000 7f800000 7f800000 7f800000 7f800000
3f800000 3f800000 ff800000 ff800000 ff800000 ff800000 ff800000
7f800000 3f800000 ff800000 nan nan nan nan
7f800000 00000000 3f800000 nan nan nan nan
7fc00000 3f800000 3f800000 nan nan nan nan
3f800000 3f800000 7fc00000 nan nan nan nan
7f7fffff 40000000 00000000 7f800000 7f800000 7f7fffff 7f7fffff
ff7fffff 40000000 00000000 ff800000 ff7fffff ff800000 ff7fffff
";

#[test]
fn a_fused_product_of_zeros_infinities_and_nans_is_the_ieee_one_in_every_mode() {
    let bits = |word: &str| u32::from_str_radix(word, 16).expect("hexadecimal bits");
    let mut rows = 0;
    for line in EDGES.lines().filter(|line| !line.is_empty()) {
        let words: Vec<&str> = line.split_whitespace().collect();
        assert_eq!(
            words.len(),
            7,
            "a line of three operands and four results: {line}"
        );
        let (a, b, c) = (
            f32::from_bits(bits(words[0])),
            f32::from_bits(bits(words[1])),
            f32::from_bits(bits(words[2])),
        );
        for (mode, want) in modes().into_iter().zip(&words[3..]) {
            let got = match mode {
                RoundingMode::Nearest => fma32::<Nearest>(a, b, c),
                RoundingMode::Upward => fma32::<Upward>(a, b, c),
                RoundingMode::Downward => fma32::<Downward>(a, b, c),
                RoundingMode::TowardZero => fma32::<TowardZero>(a, b, c),
            };
            let right = if *want == "nan" {
                got.is_nan()
            } else {
                got.to_bits() == bits(want)
            };
            assert!(
                right,
                "{mode:?}: fma({a:e}, {b:e}, {c:e}) is {:#010x}, not {want}",
                got.to_bits()
            );
        }
        rows += 1;
    }
    assert_eq!(rows, 23, "the table has 23 lines of operands");
}
