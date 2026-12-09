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
