//! The fused multiply-add rounded once, in integer arithmetic: the exact
//! value of `a * b + c` as an integer times a power of two, rounded in the
//! mode. It is [`round_fma`](super::round_fma)'s path for the operands its
//! emulation in floating point does not cover (a product below 2^-969 or
//! near the overflow threshold, an addend near it); it is written to be
//! exact and plain enough to check, not fast.
//!
//! The core is generic over the format, so that its tests can check every
//! triple of a small format against the exact value rounded by brute force;
//! the binary64 operation is the same code with binary64's constants.

use super::{Rounding, RoundingMode, overflow};

/// A binary floating-point format: `precision` bits of significand (the
/// leading one included), `min_q` the exponent of the least subnormal (every
/// finite value is an integer `m < 2^precision` times `2^q`, `q >= min_q`),
/// `max_top` the exponent of the leading bit of the largest finite value,
/// and `window` the width of the integer in which the sum is formed (at most
/// 128, and at least `2 precision + 4`).
pub(crate) struct Format {
    pub(crate) precision: u32,
    pub(crate) min_q: i32,
    pub(crate) max_top: i32,
    pub(crate) window: u32,
}

pub(crate) const BINARY64: Format = Format {
    precision: 53,
    min_q: -1074,
    max_top: 1023,
    window: 128,
};

/// A finite value `(-1)^negative m 2^q`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Value {
    pub(crate) negative: bool,
    pub(crate) m: u128,
    pub(crate) q: i32,
}

/// The rounded result: a finite value (a zero when `m` is 0, of the sign
/// given), or an overflow of the sign given, which the mode makes the
/// infinity or the largest finite value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Rounded {
    Finite(Value),
    Overflow(bool),
}

/// `m` shifted left so that its leading bit is bit `top`, with the exponent
/// moved to keep the value: `m` is nonzero and at most `top + 1` bits long.
fn normalize(m: u128, q: i32, top: u32) -> (u128, i32) {
    let shift = top + 1 - (128 - m.leading_zeros());
    (m << shift, q - shift as i32)
}

/// `m / 2^d` rounded to odd at the last bit: the bits shifted out, if any is
/// set, set the last bit. An integer `x` with its last bit clear, plus or
/// minus this, is `x` plus or minus `m / 2^d` rounded to odd as well.
fn shift_right_to_odd(m: u128, d: u32) -> u128 {
    if d == 0 {
        m
    } else if d >= 128 {
        u128::from(m != 0)
    } else {
        (m >> d) | u128::from(m & ((1 << d) - 1) != 0)
    }
}

/// `a * b + c` rounded once in `mode`, for nonzero `a`, `b` and `c` with
/// significands below `2^precision`.
///
/// The product is exact in 2 `precision` bits. Both terms are shifted to put
/// their leading bit at bit `window - 3`, which leaves the product at least
/// one clear last bit (at least `window - 2 - 2 precision` of them) and two
/// bits above for the sum. The term of the lower exponent is shifted right
/// by the difference, rounded to odd at the last bit. When that drops set
/// bits the difference exceeds the clear last bits of the other term, so the
/// sum or difference is at least `2^(window - 4)` and keeps at least
/// `window - 4 - precision >= precision` bits below the ones the result
/// keeps; the sum of an integer with a clear last bit and a value rounded to
/// odd is that sum rounded to odd, and a value rounded to odd at two or more
/// bits below the last bit of a format rounds in every mode as the exact
/// value does. When nothing is dropped the sum is exact, and an exact zero
/// is +0, or -0 downward.
pub(crate) fn fma_core(f: &Format, mode: RoundingMode, a: Value, b: Value, c: Value) -> Rounded {
    let top = f.window - 3;
    let (p, qp) = normalize(a.m * b.m, a.q + b.q, top);
    let (cm, qc) = normalize(c.m, c.q, top);
    let p_negative = a.negative != b.negative;
    // x is the term of the higher exponent; y is shifted to x's.
    let ((x, x_negative, q), (y, y_negative, qy)) = if qp >= qc {
        ((p, p_negative, qp), (cm, c.negative, qc))
    } else {
        ((cm, c.negative, qc), (p, p_negative, qp))
    };
    let y = shift_right_to_odd(y, (q - qy) as u32);
    let (sum, negative) = if x_negative == y_negative {
        (x + y, x_negative)
    } else if x >= y {
        (x - y, x_negative)
    } else {
        (y - x, y_negative)
    };
    if sum == 0 {
        let negative = mode == RoundingMode::Downward;
        return Rounded::Finite(Value {
            negative,
            m: 0,
            q: f.min_q,
        });
    }
    round(f, mode, negative, sum, q)
}

/// `(-1)^negative sum 2^q` rounded in `mode` to the format.
fn round(f: &Format, mode: RoundingMode, negative: bool, sum: u128, q: i32) -> Rounded {
    let length = (128 - sum.leading_zeros()) as i32;
    let leading = q + length - 1;
    // the exponent of the last bit kept, and the number of bits dropped
    let mut last = (leading - (f.precision as i32 - 1)).max(f.min_q);
    let drop = last - q;
    let (mut m, rest, half) = if drop <= 0 {
        (sum << -drop, 0, 1)
    } else if drop >= 128 {
        (0, sum, u128::MAX)
    } else {
        let half = 1u128 << (drop - 1);
        (sum >> drop, sum & ((half << 1) - 1), half)
    };
    let up = match mode {
        RoundingMode::Nearest => rest > half || (rest == half && m & 1 == 1),
        RoundingMode::Upward => rest != 0 && !negative,
        RoundingMode::Downward => rest != 0 && negative,
        RoundingMode::TowardZero => false,
    };
    m += u128::from(up);
    if m == 1 << f.precision {
        m >>= 1;
        last += 1;
    }
    if m != 0 && last + (128 - m.leading_zeros()) as i32 - 1 > f.max_top {
        return Rounded::Overflow(negative);
    }
    Rounded::Finite(Value {
        negative,
        m,
        q: last,
    })
}

/// A finite double as a [`Value`].
fn value(x: f64) -> Value {
    let bits = x.to_bits();
    let field = (bits >> 52) & 0x7ff;
    let fraction = u128::from(bits & ((1 << 52) - 1));
    let (m, q) = if field == 0 {
        (fraction, -1074)
    } else {
        (fraction | 1 << 52, field as i32 - 1075)
    };
    Value {
        negative: bits >> 63 == 1,
        m,
        q,
    }
}

/// A [`Value`] of binary64's range and precision as a double.
fn double(v: Value) -> f64 {
    let sign = u64::from(v.negative) << 63;
    let m = v.m as u64;
    let bits = if m >= 1 << 52 {
        ((v.q + 1075) as u64) << 52 | (m - (1 << 52))
    } else {
        m
    };
    f64::from_bits(sign | bits)
}

/// `a * b + c` rounded once in the mode, for finite nonzero doubles.
#[cold]
#[inline(never)]
pub(crate) fn exact_fma<R: Rounding>(a: f64, b: f64, c: f64) -> f64 {
    match fma_core(&BINARY64, R::MODE, value(a), value(b), value(c)) {
        Rounded::Finite(v) => double(v),
        Rounded::Overflow(negative) => overflow::<R>(negative),
    }
}

#[cfg(test)]
mod tests;
