//! The sum of two numbers of known order of magnitude, in a directed mode.

use super::{Rounding, RoundingMode};

/// `a + b` rounded in the mode, for finite `a` and `b` with `|a| >= |b|`
/// whose sum is a normal nonzero double: the C's `a + b` under `fesetround`,
/// as [`round_sum`](super::round_sum) gives it but with Fast2Sum (three
/// operations, exact in round-to-nearest when `|a| >= |b|`) in place of
/// TwoSum, without the tests for an overflow or an exact zero, which that
/// order and range exclude, and without a branch: the sum moves to its
/// neighbor by adding to or subtracting from its bits a 0 or a 1 that comes
/// from comparisons, since the side of the error is random for random
/// arguments and a branch on it mispredicts. For [`Nearest`](super::Nearest)
/// it is `a + b`.
///
/// The error `e` of the sum `s` (`a + b = s + e` exactly) says on which side
/// of `s` the exact sum lies. Adding one to the bits of a normal double
/// increases its magnitude by one unit in the last place, whatever its sign
/// (a binade boundary included), so the neighbor of `s` is `s`'s bits plus or
/// minus a step: upward the magnitude grows for a positive `s` and shrinks
/// for a negative one, when `e > 0`; downward the reverse, when `e < 0`;
/// toward zero the magnitude shrinks, when `e` has the sign opposite to `s`.
#[inline(always)]
pub(crate) fn round_sum_ordered<R: Rounding>(a: f64, b: f64) -> f64 {
    let s = a + b;
    if R::MODE == RoundingMode::Nearest {
        return s;
    }
    debug_assert!(a.abs() >= b.abs() && s.is_normal());
    let e = b - (s - a);
    let bits = s.to_bits();
    let negative = bits >> 63;
    let (step, grows) = match R::MODE {
        RoundingMode::Upward => (e > 0.0, negative == 0),
        RoundingMode::Downward => (e < 0.0, negative != 0),
        _ => ((e != 0.0) & ((e.to_bits() >> 63) != negative), false),
    };
    // +1 when the magnitude grows, -1 (wrapping) when it shrinks, times 0 or 1.
    let direction = (2 * u64::from(grows)).wrapping_sub(1);
    f64::from_bits(bits.wrapping_add(u64::from(step).wrapping_mul(direction)))
}

/// `a + b` rounded in the mode by one addition in round-to-nearest, with `b`
/// moved toward the mode by just under half the gap between doubles first:
/// `a + (b + bias)`, where `bias` is `below_half_gap` upward,
/// `-below_half_gap` downward, and toward zero the one of the two that
/// points toward zero from `a`. For [`Nearest`](super::Nearest) it is `a + b`.
///
/// Why: directed upward, `up(v)` is the nearest double to `v + h`, for `h`
/// half the gap `g` between doubles and `v` not on the grid of doubles
/// ([`round_pair`](super::round_pair) uses that). With `beta` a little below
/// `h`, the nearest double to `v + beta` is still `up(v)` for every `v` more
/// than `h - beta` above a double, and is `v` for a `v` on the grid; downward
/// and toward zero are symmetric. That replaces the error term, the sign test
/// and the step of [`round_sum_ordered`] by one addition, which can run before
/// `b` is known when `b` comes last.
///
/// Contract: `below_half_gap` is `beta = h (1 - 2^-53)`, the double just
/// below half the gap between doubles in the binade of `a`, and the exact
/// sum `a + b`, moved by up to `h`, stays inside that binade (the caller
/// keeps `a` farther than `|b| + h` from both ends of it, where the gap
/// changes).
///
/// What it guarantees: the result of the mode, except when the exact sum
/// lies within `2^-53 (|b| + g)` of a double (the shift `h - beta =
/// 2^-53 h`, plus the rounding of `b + bias`, at most `2^-53 (|b| + h)`).
/// There the result may be the neighbor of the mode's result, so a caller
/// uses this helper only where such a sum is recognized afterward and sent
/// to an exact path, as the tests that follow the sums of `cbrt` and `rsqrt`
/// do.
#[inline(always)]
pub(crate) fn round_sum_biased<R: Rounding>(a: f64, b: f64, below_half_gap: f64) -> f64 {
    let bias = match R::MODE {
        RoundingMode::Nearest => return a + b,
        RoundingMode::Upward => below_half_gap,
        RoundingMode::Downward => -below_half_gap,
        RoundingMode::TowardZero => -below_half_gap.copysign(a),
    };
    a + (b + bias)
}

/// The `beta` of [`round_sum_biased`] for a normal `a` at least 2^-968 in
/// magnitude: `h (1 - 2^-53)` with `h` half the gap between doubles in `a`'s
/// binade, from the bits of `a` (exponent 54 below, every fraction bit set).
#[inline(always)]
pub(crate) fn below_half_gap(a: f64) -> f64 {
    const EXPONENT: u64 = 0x7ff << 52;
    const FRACTION: u64 = (1 << 52) - 1;
    debug_assert!(a.abs() >= f64::from_bits(0x0370_0000_0000_0000) && a.is_finite());
    f64::from_bits(((a.to_bits() & EXPONENT) - (54 << 52)) | FRACTION)
}

#[cfg(test)]
mod tests;
