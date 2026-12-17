//! The rounding test of a fast path in a directed mode, for a result of any
//! binade and either sign: [`round_pair`](super::round_pair) generalized.
//!
//! A fast path ends with a double-double `fh + fl` that approximates the exact
//! result `v` within `eps` (`v` is never a double), and CORE-MATH's test rounds
//! `fh + (fl + eps)` and `fh + (fl - eps)` in the mode: when they agree, that is
//! the result. [`round_pair`](super::round_pair) gets the same answer from two
//! additions in round-to-nearest by moving the interval half a gap (a gap is the
//! distance between doubles) in the direction of the mode, because
//! `RN(v + gap/2)` is the double above `v` and `RN(v - gap/2)` the one below,
//! provided `v` and its neighbors are in one binade. That function needs
//! `fh` in the middle of [1, 2). Here the half gap is taken from the exponent
//! of `fh`, and the requirement on the binade is checked on the result instead
//! of the argument.
//!
//! Why the result is right. Let `2^k <= |fh| < 2^(k+1)`, `g = 2^(k-52)` the
//! gap there and `hg = g/2`. The two sums `RN(fh + RN(fl + (shift +- w)))`, with
//! `w` twice `eps` (the margin of one `eps` absorbs the rounding of the inner
//! sums, the least of the errors), bracket `v + shift` for every `v` within
//! `eps` of `fh + fl`, so when both equal `D`, `RN(v + shift) = D`, where `shift` is
//! `+hg` upward, `-hg` downward, and toward zero `-hg` for a positive `fh` and
//! `+hg` for a negative one. If `D` has the exponent and sign of `fh` and a nonzero
//! mantissa field (it is not the power of two `2^k`, and has a neighbor on
//! either side in the binade's grid), then `v + shift` lies within `hg` of `D`
//! on a grid of spacing `g`, so `v` lies in the open interval of width `g`
//! (`v` is not a double) at whose end the mode's direction puts `D`: `D` is the
//! result of the mode for `v`, whatever `v` in the interval. Otherwise the
//! answer is `None`, which asks the caller for the C's own test.

use super::{Rounding, RoundingMode};

const SIGN: u64 = 1 << 63;
const EXPONENT: u64 = 0x7ff << 52;
const MANTISSA: u64 = (1 << 52) - 1;
/// 4 times 2^-52 (2^-50): `eps` must be at least 4 units in the last place of
/// `|fl|` plus the half gap at `fh`, so that the inner sums round by less than
/// the margin the widening leaves (see the conditions below).
pub(crate) const ULPS: f64 = f64::from_bits(0x3cd0_0000_0000_0000);
/// The least exponent field of an `fh` whose half gap 2^(k-53) is normal.
pub(crate) const MIN_FIELD: u64 = 54 << 52;

/// The result `D` of the mode for the exact value `v`, for every `v` that is
/// not a double and lies within `eps` of `fh + fl`; `None` when that is not
/// certain.
///
/// In a directed mode its conditions are checked, and outside them the answer
/// is `None`: `fh` has an exponent field of at least 54 (|`fh`| is at least
/// 2^-969, so that its half gap `2^(k-53)` is normal), and `eps` is at least
/// 4 units in the last place of `|fl|` + the half gap, so that the inner sums
/// `fl + (shift +- 2 eps)` and the C's `fl +- eps` round by less than the `eps`
/// the widening adds (which also makes `eps` positive). Unchecked, SMT finds
/// inputs where the answer is not the C's: a negative `eps`, a subnormal `fh`,
/// an `eps` far below the gap at `fh`. A caller whose `eps` failed the check
/// would lose speed, not correctness: it then runs the C's test.
///
/// What it guarantees. `Some(r)` is a result the C's test also gives:
/// [`c_test::<R>(fh, fl, eps)`](super::c_test) is `Some(r)` as well (the
/// interval tested here covers the C's, so `None` happens a little more often
/// than the C's test failing, and the caller then runs the C's test). A zero,
/// an infinity or a NaN gets `None` too: the sum then does not have the
/// exponent of `fh`. For [`Nearest`](super::Nearest) it is the plain test of
/// the C.
#[inline(always)]
pub(crate) fn round_pair_scaled<R: Rounding>(fh: f64, fl: f64, eps: f64) -> Option<f64> {
    if R::MODE == RoundingMode::Nearest {
        let (ub, lb) = (fh + (fl + eps), fh + (fl - eps));
        return if ub == lb { Some(lb) } else { None };
    }
    let bits = fh.to_bits();
    // Half the gap at fh: 2^(k-53), with the sign of the mode's direction. The
    // subtraction wraps for an `fh` below the contract, which the check refuses.
    let half_gap = (bits & EXPONENT).wrapping_sub(53 << 52);
    // The power of two of `|fl|` + the half gap, times 4 2^-52: 4 units in its
    // last place, exactly (a subnormal unit included).
    let s = fl.abs() + f64::from_bits(half_gap);
    if !(bits & EXPONENT >= MIN_FIELD && eps >= ULPS * f64::from_bits(s.to_bits() & EXPONENT)) {
        return None;
    }
    let shift = match R::MODE {
        RoundingMode::Upward => f64::from_bits(half_gap),
        RoundingMode::Downward => f64::from_bits(half_gap | SIGN),
        // Toward zero: down for a positive result, up for a negative one.
        _ => f64::from_bits(half_gap | (!bits & SIGN)),
    };
    let widened = eps + eps;
    // Added to `fl` as two sums (not `fl + shift` first), so that the chain
    // after `fl` is two additions, as the C's test has.
    let ub = fh + (fl + (shift + widened));
    let lb = fh + (fl + (shift - widened));
    // `d` has the exponent and sign of fh and a mantissa field that is not
    // zero exactly when `d - base` is in 1..2^52: one subtraction and one
    // comparison (a different exponent or sign wraps around or goes past
    // 2^52).
    let base = bits & (SIGN | EXPONENT);
    let field = ub.to_bits().wrapping_sub(base).wrapping_sub(1);
    if ub == lb && field < MANTISSA {
        Some(ub)
    } else {
        None
    }
}

#[cfg(test)]
mod tests;
