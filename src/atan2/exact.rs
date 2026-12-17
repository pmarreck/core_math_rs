//! Exact rounding by integers, for the tests of atan2's modes: references that
//! share no code with the functions they check.

use crate::rounding::{Rounding, RoundingMode, overflow};

/// A splitmix64 generator, for fixed pseudo-random inputs.
pub(super) struct Rng(pub(super) u64);

impl Rng {
    pub(super) fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
}

/// A finite nonzero double as `(m, e)` with `|x| = m 2^e` and `m` in
/// [2^52, 2^53), a subnormal one normalized.
pub(super) fn normalized(x: f64) -> (u64, i32) {
    let bits = x.to_bits() & !(1 << 63);
    let (mut m, mut e) = match (bits >> 52) as i32 {
        0 => (bits, -1074),
        field => ((bits & ((1 << 52) - 1)) | 1 << 52, field - 1075),
    };
    while m < 1 << 52 {
        m <<= 1;
        e -= 1;
    }
    (m, e)
}

/// `m 2^q` (`m` nonzero) rounded in the mode `R` to a double with the
/// binary64 exponent range: the mantissa is cut at 53 bits, or at the least
/// subnormal for a result below 2^-1022, and the discarded bits decide. The
/// caller supplies at least two bits below the rounding position, the lowest
/// standing for everything beneath (a sticky bit).
pub(super) fn round_integer<R: Rounding>(m: u128, q: i32, negative: bool) -> f64 {
    let length = 128 - m.leading_zeros() as i32;
    let drop = (length - 53).max(-1074 - q).max(0) as u32;
    let (mut mantissa, mut exponent) = (m, q);
    if drop > 0 {
        mantissa = m.checked_shr(drop).unwrap_or(0);
        exponent += drop as i32;
        let rest = if drop >= 128 {
            m
        } else {
            m & ((1u128 << drop) - 1)
        };
        let (above_half, at_half) = if drop > 128 {
            (false, false)
        } else {
            let half = 1u128 << (drop - 1);
            (rest > half, rest == half)
        };
        let away = match R::MODE {
            RoundingMode::Nearest => above_half || (at_half && mantissa & 1 == 1),
            RoundingMode::Upward => rest != 0 && !negative,
            RoundingMode::Downward => rest != 0 && negative,
            RoundingMode::TowardZero => false,
        };
        mantissa += u128::from(away);
    }
    let bits = 128 - mantissa.leading_zeros() as i32;
    if mantissa != 0 && bits + exponent > 1024 {
        return overflow::<R>(negative);
    }
    let magnitude = libm::ldexp(mantissa as f64, exponent);
    if negative { -magnitude } else { magnitude }
}
