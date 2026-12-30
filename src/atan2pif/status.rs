//! The exception flags of `atan2pif`, computed from its own logic.
//!
//! The C raises them in the hardware status word as a side effect of the
//! arithmetic it runs; none of that can be read back from Rust (see
//! `crate::status`). Each flag is decided here from what the function knows,
//! and the oracle compares the result with the C's flags under `fesetround` of
//! each of the four modes, on every input of the rounding-mode comparison.

use super::atan2pif_with;
use crate::rounding::{Rounding, RoundingMode};
use crate::status::Status;

/// `atan2pif(y, x)` in the rounding mode `R` and the exception flags it
/// raises: the result is bit for bit that of [`atan2pif_with`], and the flags
/// are those that CORE-MATH's `cr_atan2pif` raises under `fesetround` of the
/// mode (read there with `fetestexcept`), with underflow after rounding as the
/// type [`Status`] documents (for binary32: below 2^-126).
///
/// - A NaN argument gives a NaN: invalid for a signaling NaN (quiet bit
///   clear) in either argument, silent for a quiet one.
/// - The results that are multiples of 1/4 (a zero or an infinity argument,
///   `|y| = |x|`) are exact floats and raise nothing. Every other result is
///   the arctangent of a ratio of floats over pi, which is not a float:
///   inexact, in every mode.
/// - Underflow, with inexact, when the result rounded with an unbounded
///   exponent range is below 2^-126. For `x > 0` and tiny `t = |y/x|`, the
///   relative difference between `t/pi` and `atan(t)/pi` is less than
///   `t^2/3` relative to `t/pi`. A result below 2^-126 is tiny, and
///   one that is 2^-126 is tiny where `|y|/|x| < pi T` for the threshold `T` of
///   the mode and the sign of the result (`0x1.ffffffp-127` to nearest,
///   `0x1.fffffep-127` away from zero, 2^-126 toward zero), compared exactly
///   with pi to 126 bits (the two are never that close).
pub fn atan2pif_status<R: Rounding>(y: f32, x: f32) -> (f32, Status) {
    let result = atan2pif_with::<R>(y, x);
    (result, flags::<R>(y, x, result))
}

/// The flags of `atan2pif(y, x)` given its rounded result.
fn flags<R: Rounding>(y: f32, x: f32, result: f32) -> Status {
    let (uy, ux) = (y.to_bits(), x.to_bits());
    let (ay, ax) = (uy & (!0u32 >> 1), ux & (!0u32 >> 1));
    let signaling = |bits: u32| bits > 0x7f80_0000 && bits & (1 << 22) == 0;
    if signaling(ay) || signaling(ax) {
        return Status::INVALID;
    }
    if ay > 0x7f80_0000 || ax > 0x7f80_0000 {
        return Status::NONE;
    }
    if ay == 0 || ax == 0 || ax == ay || ay == 0x7f80_0000 || ax == 0x7f80_0000 {
        return Status::NONE;
    }
    let mut status = Status::INEXACT;
    let magnitude = result.to_bits() & (!0u32 >> 1);
    if magnitude < 0x0080_0000 || (magnitude == 0x0080_0000 && below_threshold::<R>(y, x)) {
        status |= Status::UNDERFLOW;
    }
    status
}

/// A float as `m * 2^e` with `m` an integer of at most 24 bits (the float is finite, not zero).
fn parts(bits: u32) -> (u64, i32) {
    let field = ((bits >> 23) & 0xff) as i32;
    let fraction = u64::from(bits & 0x7f_ffff);
    if field == 0 {
        (fraction, -149)
    } else {
        (fraction | 1 << 23, field - 150)
    }
}

/// pi as a fixed-point number with 126 fraction bits (the hexadecimal digits of pi, truncated).
const PI126: u128 = (3 << 126) + (0x243F_6A88_85A3_08D3_1319_8A2E_0370_7344 >> 2);

/// The 256-bit product `a * b` as (high, low) 128-bit words.
fn wide_product(a: u128, b: u64) -> (u128, u128) {
    let (low, high) = (a & u128::from(u64::MAX), a >> 64);
    let (p0, p1) = (low * u128::from(b), high * u128::from(b));
    let (sum, carry) = p0.overflowing_add(p1 << 64);
    // Overflow of the low word contributes one unit at bit 128.
    ((p1 >> 64) + u128::from(carry), sum)
}

/// `(high, low) << n` for a 256-bit number known to fit after the shift (`n < 256`).
fn shift_left((high, low): (u128, u128), n: u32) -> (u128, u128) {
    match n {
        0 => (high, low),
        1..=127 => (high << n | low >> (128 - n), low << n),
        _ => (low << (n - 128), 0),
    }
}

/// Whether `my * 2^ey < pi * mt * mx * 2^(et + ex)`, exactly up to the 126 bits of pi.
fn less_than_pi_times(my: u64, ey: i32, mt: u64, et: i32, mx: u64, ex: i32) -> bool {
    // Multiplied by 2^126: my * 2^k < PI126 * q, q = mt * mx (at most 49 bits).
    let q = mt * mx;
    let k = ey - et - ex + 126;
    let right = wide_product(PI126, q);
    // PI126 < 2^128 and q < 2^49, so the product is below 2^177.
    // For binary32, ey >= -149 and ex <= 104. The only negative k
    // possible is -1, when et = -126 and mt = 1. That shift fits too.
    if k >= 0 {
        if k > 200 {
            return false;
        }
        shift_left((0, u128::from(my)), k as u32) < right
    } else if -k > 80 {
        // The right side shifted by more than 80 is above 2^206, far above `my`.
        true
    } else {
        (0, u128::from(my)) < shift_left(right, (-k) as u32)
    }
}

/// Whether the result, of magnitude about `|y|/(pi |x|)` and rounded to 2^-126, is below the least
/// value that rounds to 2^-126 in the mode: `|y|/|x| < pi T` for the threshold `T` of the mode and
/// the sign of the result. For `x < 0` or `|y| >= |x|` the result is not tiny.
fn below_threshold<R: Rounding>(y: f32, x: f32) -> bool {
    if x < 0.0 || y.abs() >= x.abs() {
        return false;
    }
    let negative = y.is_sign_negative();
    // The threshold for the magnitude as mt * 2^et: 0x1.ffffffp-127, 0x1.fffffep-127 or 2^-126.
    let (mt, et) = match (R::MODE, negative) {
        (RoundingMode::Nearest, _) => ((1 << 25) - 1, -151),
        (RoundingMode::Upward, false) | (RoundingMode::Downward, true) => ((1 << 24) - 1, -150),
        _ => (1, -126),
    };
    let (my, ey) = parts(y.to_bits() & (!0u32 >> 1));
    let (mx, ex) = parts(x.to_bits());
    less_than_pi_times(my, ey, mt, et, mx, ex)
}

#[cfg(test)]
mod tests {
    use super::{less_than_pi_times, wide_product};

    #[test]
    fn the_wide_product_is_exact() {
        let a = (3u128 << 126) + 12345;
        let (high, low) = wide_product(a, u64::MAX);
        // a * (2^64 - 1) = a * 2^64 - a.
        let (shifted_high, shifted_low) = (a >> 64, a << 64);
        let (expected_low, borrow) = shifted_low.overflowing_sub(a);
        assert_eq!(
            (high, low),
            (shifted_high - u128::from(borrow), expected_low)
        );
        assert_eq!(wide_product(5, 7), (0, 35));
        // Three times the upper limb is 2^65 - 2. The lower limb
        // contributes another two at bit 64, carrying into bit 128.
        let a = 0xaaaa_aaaa_aaaa_aaaa_ffff_ffff_ffff_ffff;
        assert_eq!(wide_product(a, 3), (2, (1u128 << 64) - 3));
    }

    #[test]
    fn a_ratio_is_compared_with_pi_exactly() {
        // 22/7 and 355/113 are above pi, 3 and 314/100 below it.
        assert!(!less_than_pi_times(22, 0, 7, 0, 1, 0));
        assert!(!less_than_pi_times(355, 0, 113, 0, 1, 0));
        assert!(less_than_pi_times(3, 0, 1, 0, 1, 0));
        assert!(less_than_pi_times(314, 0, 100, 0, 1, 0));
        assert!(!less_than_pi_times(315, 0, 100, 0, 1, 0));
        // The exponents scale both sides.
        assert!(less_than_pi_times(3, 10, 1, 4, 1, 6));
        assert!(!less_than_pi_times(4, 10, 1, 4, 1, 6));
        assert!(less_than_pi_times(1, -400, 1, 0, 1, 0));
        assert!(!less_than_pi_times(1, 400, 1, 0, 1, 0));
    }
}
