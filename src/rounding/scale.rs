//! The operations of CORE-MATH's `pow` that the C leaves to the hardware's rounding
//! mode and that reach the subnormal range or its limits: a product that may
//! underflow, a power of two, an integer converted to a double, a square
//! root. The first three use integer significands. The square root uses
//! the sign of the residual of the nearest root. Each returns the result
//! in the requested mode and its flags, including underflow with tininess
//! after rounding.

use super::{Rounding, RoundingMode, overflow, round_sum};
use crate::status::Status;

/// Whether the rounding of a value to a unit, with the part below the unit
/// `rem` (half a unit is `half`), goes to the next multiple of the unit.
#[inline(always)]
fn goes_up<R: Rounding>(negative: bool, odd: bool, rem: u128, half: u128) -> bool {
    match R::MODE {
        RoundingMode::Nearest => rem > half || (rem == half && odd),
        RoundingMode::Upward => !negative && rem != 0,
        RoundingMode::Downward => negative && rem != 0,
        RoundingMode::TowardZero => false,
    }
}

/// `m * 2^e` in units of 2^`l`, rounded in the mode: the quotient and whether
/// it is inexact. For `l` at most `e + 127` and a result below 2^54.
#[inline(always)]
fn to_unit<R: Rounding>(negative: bool, m: u128, e: i64, l: i64) -> (u64, bool) {
    let shift = l - e;
    if shift <= 0 {
        return ((m << (-shift)) as u64, false);
    }
    let (mut q, rem, half) = if shift >= 129 {
        (0, m, u128::MAX)
    } else if shift == 128 {
        (0, m, 1u128 << 127)
    } else {
        (
            (m >> shift) as u64,
            m & ((1u128 << shift) - 1),
            1u128 << (shift - 1),
        )
    };
    q += u64::from(goes_up::<R>(negative, q & 1 == 1, rem, half));
    (q, rem != 0)
}

/// `m * 2^e` for a nonzero `m`, rounded in the mode to a double with the
/// result and flags of the hardware's operation that produces it (the
/// negative of the value for `negative`).
pub(crate) fn round_scaled<R: Rounding>(negative: bool, m: u128, e: i64) -> (f64, Status) {
    debug_assert!(m != 0);
    let top = 127 - i64::from(m.leading_zeros()) + e; // 2^top <= value < 2^(top+1)
    let l = (top - 52).max(-1074);
    let (mut q, inexact) = to_unit::<R>(negative, m, e, l);
    let mut l = l;
    if q == 1 << 53 {
        q = 1 << 52;
        l += 1;
    }
    let field = if q >= 1 << 52 { l + 52 + 1023 } else { 0 };
    let mut flags = Status::NONE;
    if field >= 2047 {
        return (overflow::<R>(negative), Status::OVERFLOW | Status::INEXACT);
    }
    if inexact {
        flags |= Status::INEXACT;
        // Tininess after rounding: the value rounded to 53 bits with an
        // unbounded exponent range is below 2^-1022.
        if top < -1022 {
            let (q53, _) = to_unit::<R>(negative, m, e, top - 52);
            let top53 = if q53 == 1 << 53 { top + 1 } else { top };
            if top53 < -1022 {
                flags |= Status::UNDERFLOW;
            }
        }
    }
    let magnitude = if field == 0 {
        q
    } else {
        (field as u64) << 52 | (q - (1 << 52))
    };
    let sign = u64::from(negative) << 63;
    (f64::from_bits(sign | magnitude), flags)
}

/// The significand and the exponent of its least bit of a finite nonzero
/// double: `|x| = m * 2^e`.
#[inline(always)]
fn parts(x: f64) -> (u128, i64) {
    let bits = x.to_bits();
    let field = ((bits >> 52) & 0x7ff) as i64;
    let mantissa = bits & ((1 << 52) - 1);
    if field == 0 {
        (u128::from(mantissa), -1074)
    } else {
        (u128::from(mantissa | 1 << 52), field - 1075)
    }
}

/// `x * 2^e` for a finite nonzero double, rounded in the mode: the C's
/// `pow2`, whose two products round once, since the first is exact.
pub(crate) fn scale_pow2<R: Rounding>(x: f64, e: i64) -> (f64, Status) {
    let (m, exponent) = parts(x);
    round_scaled::<R>(x.is_sign_negative(), m, exponent + e)
}

/// `x * x` for a finite nonzero double, rounded in the mode.
pub(crate) fn square<R: Rounding>(x: f64) -> (f64, Status) {
    let (m, exponent) = parts(x);
    round_scaled::<R>(false, m * m, 2 * exponent)
}

/// The C's `(double) v`, for an integer of at most 63 bits, in the mode.
pub(crate) fn int_to_f64<R: Rounding>(v: i64) -> (f64, Status) {
    if v == 0 {
        return (0.0, Status::NONE);
    }
    round_scaled::<R>(v < 0, u128::from(v.unsigned_abs()), 0)
}

/// `sqrt(x)` for a positive finite double, rounded in the mode, with its
/// inexact flag.
///
/// The square root to nearest `s` has the residual `s*s - x`, exact with a
/// fused multiply-add once `x` is scaled to where its square root's square
/// cannot underflow; its sign says on which side of `s` the exact root is,
/// and a sum with a tiny number of that sign moves `s` as the mode says.
pub(crate) fn sqrt<R: Rounding>(x: f64) -> (f64, Status) {
    let s = x.sqrt();
    if R::MODE == RoundingMode::Nearest {
        let (scaled, root) = scaled_pair(x, s);
        return (s, residual_flag(scaled, root));
    }
    let (scaled, root) = scaled_pair(x, s);
    let residual = crate::fma::fma(root, root, -scaled);
    if residual == 0.0 {
        return (s, Status::NONE);
    }
    // 2^-1000 is far below half a unit in the last place of any square root.
    let tiny = f64::from_bits(0x0170_0000_0000_0000).copysign(-residual);
    (round_sum::<R>(s, tiny), Status::INEXACT)
}

/// `x` and its square root `s` scaled by 2^600 and 2^300 when `x` is small.
#[inline(always)]
fn scaled_pair(x: f64, s: f64) -> (f64, f64) {
    if x < f64::from_bits(0x1a70_0000_0000_0000) {
        // x < 2^-600: scaling by 2^600 is exact, and so is that of s by 2^300.
        (
            x * f64::from_bits(0x6570_0000_0000_0000),
            s * f64::from_bits(0x52b0_0000_0000_0000),
        )
    } else {
        (x, s)
    }
}

/// Inexact when the square of the root is not `x`.
#[inline(always)]
fn residual_flag(scaled: f64, root: f64) -> Status {
    if crate::fma::fma(root, root, -scaled) == 0.0 {
        Status::NONE
    } else {
        Status::INEXACT
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rounding::{Downward, Nearest, TowardZero, Upward};

    /// A positive value `m * 2^e` normalized to a 126-bit significand, so
    /// that two values compare by exponent, then significand.
    fn normalized(m: u128, e: i64) -> (i64, u128) {
        let shift = m.leading_zeros() as i64 - 2;
        (e - shift, m << shift)
    }

    /// The exact comparison of two positive values `m * 2^e`.
    fn compare(a: (u128, i64), b: (u128, i64)) -> core::cmp::Ordering {
        normalized(a.0, a.1).cmp(&normalized(b.0, b.1))
    }

    /// A positive finite double as `(m, e)`.
    fn exact(x: f64) -> (u128, i64) {
        let (m, e) = parts(x);
        (m, e)
    }

    /// The double before and the double after a positive finite one.
    fn neighbors(x: f64) -> (f64, f64) {
        (
            f64::from_bits(x.to_bits().saturating_sub(1)),
            f64::from_bits(x.to_bits() + 1),
        )
    }

    /// The defining property of the rounding of the positive value `v` to
    /// `f` in a mode (and its sign), and the inexact flag.
    fn check<R: Rounding>(v: (u128, i64), negative: bool, f: f64, flags: Status, what: &str) {
        let magnitude = f.abs();
        // Round toward the infinity of the sign is away from zero.
        let up = match R::MODE {
            RoundingMode::Upward => !negative,
            RoundingMode::Downward => negative,
            _ => false,
        };
        let down = match R::MODE {
            RoundingMode::Upward => negative,
            RoundingMode::Downward => !negative,
            RoundingMode::TowardZero => true,
            RoundingMode::Nearest => false,
        };
        assert_eq!(f.is_sign_negative(), negative, "{what}: the sign");
        let (before, after) = neighbors(magnitude);
        let value_is_f = magnitude != 0.0 && compare(v, exact(magnitude)).is_eq();
        assert_eq!(
            flags.contains(Status::INEXACT),
            !value_is_f,
            "{what}: inexact"
        );
        if value_is_f {
            return;
        }
        let below = magnitude == 0.0 || compare(exact(magnitude), v).is_lt();
        if up {
            assert!(!below, "{what}: rounded up to a value below");
            assert!(
                before == 0.0 || compare(exact(before), v).is_lt(),
                "{what}: not the least upper double"
            );
        } else if down {
            assert!(below, "{what}: rounded down to a value above");
            assert!(
                compare(exact(after), v).is_gt(),
                "{what}: not the greatest lower double"
            );
        } else {
            // Nearest: no other double is nearer.
            let distance = |g: f64| -> (u128, i64) {
                let (gm, ge) = if g == 0.0 { (0, -1074) } else { exact(g) };
                let e = ge.min(v.1);
                let (a, b) = (gm << (ge - e), v.0 << (v.1 - e));
                (a.abs_diff(b), e)
            };
            let own = distance(magnitude);
            for other in [before, after] {
                if other == 0.0 && magnitude == 0.0 {
                    continue;
                }
                let theirs = distance(other);
                assert!(
                    compare((own.0.max(1), own.1), (theirs.0.max(1), theirs.1)).is_le(),
                    "{what}: a neighbor is nearer"
                );
            }
        }
    }

    #[test]
    fn a_scaled_integer_is_rounded_to_the_double_the_mode_names() {
        let mut state = 0x9e37_79b9_7f4a_7c15u64;
        let mut next = move || {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            state ^ (state >> 31)
        };
        for _ in 0..200_000 {
            let bits = 1 + next() % 62;
            let m = u128::from(next() >> (64 - bits)).max(1);
            // Around the subnormal range, where the grid is fixed.
            let e = -1130 + (next() % 100) as i64;
            let what = format!("{m} * 2^{e}");
            let v = (m, e);
            for negative in [false, true] {
                macro_rules! mode {
                    ($r:ty) => {{
                        let (f, flags) = round_scaled::<$r>(negative, m, e);
                        check::<$r>(v, negative, f, flags, &what);
                    }};
                }
                mode!(Nearest);
                mode!(Upward);
                mode!(Downward);
                mode!(TowardZero);
            }
        }
    }

    #[test]
    fn the_same_normal_result_can_have_different_underflow_flags() {
        // The first value is halfway between the last subnormal and the
        // first normal. It fits in 53 bits with an unbounded exponent.
        // The second is halfway between that value and the first normal.
        let tiny = (1_u128 << 53) - 1;
        let near = (1_u128 << 54) - 1;
        for negative in [false, true] {
            let normal = if negative {
                -f64::MIN_POSITIVE
            } else {
                f64::MIN_POSITIVE
            };
            let underflow = Status::UNDERFLOW | Status::INEXACT;
            assert_eq!(
                round_scaled::<Nearest>(negative, tiny, -1075),
                (normal, underflow)
            );
            assert_eq!(
                round_scaled::<Nearest>(negative, near, -1076),
                (normal, Status::INEXACT)
            );
        }
    }

    #[test]
    fn underflow_is_tininess_after_rounding_to_53_bits() {
        // 2^-1022 - 2^-1076: half way between 2^-1022 - 2^-1075 and 2^-1022
        // on the 53-bit grid. To nearest (a tie, to even) and upward it
        // rounds to 2^-1022 with an unbounded exponent range, which is not
        // tiny; downward and toward zero it is below 2^-1022. The double is
        // 2^-1022 - 2^-1074 downward and toward zero, 2^-1022 otherwise.
        let (m, e) = ((1u128 << 54) - 1, -1076);
        let smallest_normal = f64::MIN_POSITIVE;
        let below = f64::from_bits(smallest_normal.to_bits() - 1);
        let (f, flags) = round_scaled::<Nearest>(false, m, e);
        assert_eq!((f, flags), (smallest_normal, Status::INEXACT));
        let (f, flags) = round_scaled::<Upward>(false, m, e);
        assert_eq!((f, flags), (smallest_normal, Status::INEXACT));
        let (f, flags) = round_scaled::<Downward>(false, m, e);
        assert_eq!((f, flags), (below, Status::INEXACT | Status::UNDERFLOW));
        let (f, flags) = round_scaled::<TowardZero>(false, m, e);
        assert_eq!((f, flags), (below, Status::INEXACT | Status::UNDERFLOW));
        // Exact results never raise underflow.
        let (f, flags) = round_scaled::<Upward>(false, 3, -1074);
        assert_eq!((f.to_bits(), flags), (3, Status::NONE));
        let (f, flags) = round_scaled::<Downward>(true, 1, 1023);
        assert_eq!((f, flags), (-(2.0f64.powi(1023)), Status::NONE));
        // Overflow and the least subnormal.
        let (f, flags) = round_scaled::<Upward>(false, 1, 1024);
        assert_eq!(
            (f, flags),
            (f64::INFINITY, Status::OVERFLOW | Status::INEXACT)
        );
        let (f, flags) = round_scaled::<Downward>(false, 1, 1024);
        assert_eq!((f, flags), (f64::MAX, Status::OVERFLOW | Status::INEXACT));
        let (f, flags) = round_scaled::<Upward>(false, 1, -1100);
        assert_eq!(
            (f.to_bits(), flags),
            (1, Status::UNDERFLOW | Status::INEXACT)
        );
    }

    #[test]
    fn products_and_powers_of_two_are_rounded_once() {
        // The square of the double just below 2^-511: below 2^-1022 by a
        // little under 2^-1074, so the least upper double is 2^-1022 itself.
        let x = f64::from_bits(f64::from_bits(0x2000_0000_0000_0000).to_bits() - 1);
        let (f, flags) = square::<Upward>(x);
        assert_eq!(f, f64::MIN_POSITIVE);
        assert!(flags.contains(Status::UNDERFLOW | Status::INEXACT));
        let (f, _) = square::<Downward>(x);
        assert_eq!(f.to_bits(), f64::MIN_POSITIVE.to_bits() - 1);
        // pow2: exact where the result is on the grid, else rounded.
        assert_eq!(
            scale_pow2::<Upward>(1.0, -1074),
            (f64::from_bits(1), Status::NONE)
        );
        assert_eq!(
            scale_pow2::<Upward>(1.5, -1074),
            (f64::from_bits(2), Status::UNDERFLOW | Status::INEXACT)
        );
        assert_eq!(scale_pow2::<Nearest>(1.5, -1074).0.to_bits(), 2);
        assert_eq!(scale_pow2::<TowardZero>(1.5, -1074).0.to_bits(), 1);
        // An integer of 54 bits: the middle of two doubles.
        let odd = (1i64 << 54) + 1;
        assert_eq!(int_to_f64::<Nearest>(odd).0, (1u64 << 54) as f64);
        assert_eq!(int_to_f64::<Upward>(odd).0, (1u64 << 54) as f64 + 4.0);
        assert_eq!(int_to_f64::<Downward>(-odd).0, -((1u64 << 54) as f64 + 4.0));
        assert_eq!(int_to_f64::<TowardZero>(-odd).0, -((1u64 << 54) as f64));
    }

    #[test]
    fn a_square_root_is_rounded_to_the_double_the_mode_names() {
        let mut state = 0xdead_beef_cafe_f00du64;
        let mut next = move || {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            state ^ (state >> 29)
        };
        for k in 0..100_000 {
            // Normal and subnormal x, and the squares of doubles.
            let x = if k % 4 == 0 {
                let r = f64::from_bits((0x1c0 + next() % 0x600) << 52 | (next() & ((1 << 52) - 1)));
                r * r
            } else if k % 4 == 1 {
                f64::from_bits(next() & ((1 << 52) - 1)).max(f64::from_bits(1))
            } else {
                f64::from_bits(((next() % 0x7fe) + 1) << 52 | (next() & ((1 << 52) - 1)))
            };
            if !x.is_normal() && x == 0.0 || !x.is_finite() {
                continue;
            }
            let (mx, ex) = exact(x);
            for (mode, (r, flags)) in [
                (RoundingMode::Nearest, sqrt::<Nearest>(x)),
                (RoundingMode::Upward, sqrt::<Upward>(x)),
                (RoundingMode::Downward, sqrt::<Downward>(x)),
                (RoundingMode::TowardZero, sqrt::<TowardZero>(x)),
            ] {
                let (mr, er) = exact(r);
                let square = (mr * mr, 2 * er);
                let order = compare(square, (mx, ex));
                assert_eq!(
                    flags.contains(Status::INEXACT),
                    order.is_ne(),
                    "{x:e} {mode:?}"
                );
                let (before, after) = neighbors(r);
                let (mb, eb) = exact(before);
                let (ma, ea) = exact(after);
                match mode {
                    RoundingMode::Upward => {
                        assert!(
                            order.is_ge() && compare((mb * mb, 2 * eb), (mx, ex)).is_lt(),
                            "{x:e} up"
                        );
                    }
                    RoundingMode::Downward | RoundingMode::TowardZero => {
                        assert!(
                            order.is_le() && compare((ma * ma, 2 * ea), (mx, ex)).is_gt(),
                            "{x:e} down"
                        );
                    }
                    RoundingMode::Nearest => {
                        assert_eq!(r.to_bits(), x.sqrt().to_bits());
                    }
                }
            }
        }
    }
}
