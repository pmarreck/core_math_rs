//! The rounding decision of a fast path in a directed mode, for a result of
//! any binade and either sign: `sin`'s and `cos`'s, which share it.
//!
//! A fast path ends with a double-double `fh + fl` that approximates the exact
//! result `v` within `eps`, where `v` is never a double (the sine and the
//! cosine of a nonzero double are transcendental). [`decide`] returns the
//! result of the mode for `v` when `fh + fl` and `eps` say it is certain, and
//! `None` when `fh + fl` is within `eps` of a double, where the caller's
//! accurate path decides.

use super::{Rounding, RoundingMode, round_pair_scaled};

/// The result of the mode `R` for a value within `eps` of `fh + fl`, when
/// that is certain; `None` when `fh + fl` is within `eps` of a double.
/// Exact for any `fh` and `fl`, with a chain of seven dependent operations
/// between the sum and the result.
///
/// `fh + fl = s + e` exactly (Fast2Sum is exact for finite operands whose sum is finite), `s` the
/// double nearest to it, so `|e|` is at most half the gap between `s` and its
/// neighbor on `e`'s side. If `|e| > eps`, the value `v` is within `eps` of
/// `s + e` and so strictly on `e`'s side of `s` (and short of that neighbor:
/// `|e| + eps` is less than the gap), and it is not `s`, nor a double. The
/// result is then `s` or that neighbor, as the mode chooses: `s` itself when
/// the mode rounds from `v` toward `s`, the neighbor when it rounds the other
/// way. The choice is made without a branch on the random sign of `e`, as a
/// change to the bits of `s`: one more is the next double away from zero, one
/// less the next toward zero.
#[inline(always)]
pub(crate) fn decide_exact<R: Rounding>(fh: f64, fl: f64, eps: f64) -> Option<f64> {
    let s = fh + fl;
    // Fast2Sum with the operand of larger magnitude first (as `round_sum`):
    // exact for every pair of doubles whose sum is finite.
    let (big, small) = if fh.abs() >= fl.abs() {
        (fh, fl)
    } else {
        (fl, fh)
    };
    let e = small - (s - big);
    // Only a tail above `eps` of a finite sum decides: a NaN tail (a NaN `fh`
    // or `fl`, or an infinite one) fails the comparison and declines, as any
    // does against a NaN `eps`; where a finite pair overflows, `s` is infinite
    // and `e` too, and the test of `s` declines.
    let decides = e.abs() > eps && s.is_finite();
    if !decides {
        return None;
    }
    let s_positive = s > 0.0;
    let e_positive = e > 0.0;
    // The change to the magnitude of s, as a change to its bits: +1 away
    // from zero, -1 toward it. Upward moves up in value when e > 0, which
    // is away from zero for a positive s and toward it for a negative s.
    let sign = 2 * i64::from(s_positive) - 1;
    let delta = match R::MODE {
        RoundingMode::Nearest => 0,
        RoundingMode::Upward => i64::from(e_positive) * sign,
        RoundingMode::Downward => i64::from(!e_positive) * -sign,
        RoundingMode::TowardZero => -i64::from(s_positive != e_positive),
    };
    Some(f64::from_bits(s.to_bits().wrapping_add(delta as u64)))
}

/// The result of the mode `R` for a value within `eps` of `fh + fl`, when
/// that is certain; `None` when `fh + fl` is within `eps` of a double.
///
/// The fast form is [`round_pair_scaled`]: the same two additions as the C's
/// test, with the interval moved half a gap in the direction of the mode (the
/// half gap computed from the exponent of `fh`, early, off the chain that
/// follows `fl`), so the dependent chain is two additions long, as the C's. It
/// declines where the sum leaves the binade of `fh` or lands on its power of
/// two (about 1 argument in 20 in `sin`), and then [`decide_exact`] runs.
#[inline(always)]
pub(crate) fn decide<R: Rounding>(fh: f64, fl: f64, eps: f64) -> Option<f64> {
    match round_pair_scaled::<R>(fh, fl, eps) {
        Some(r) => Some(r),
        None => decide_exact::<R>(fh, fl, eps),
    }
}

#[cfg(test)]
mod tests;
