//! The rounding test of a fast path, for a positive result, in a directed
//! mode, without the error terms of [`round_sum`](super::round_sum).
//!
//! A fast path ends with a double-double `fh + fl` that approximates the exact
//! result `v` within `eps`, and CORE-MATH's test rounds `fh + (fl + eps)` and
//! `fh + (fl - eps)` in the mode: when they agree, that is the result.
//! In round-to-nearest that is two additions. In a directed mode
//! `round_sum` needs the error of each addition (TwoSum), a sign test on it,
//! and a conditional step to the neighboring double, which is a chain of
//! dependent operations and a branch whose direction is random.
//!
//! [`round_pair`] gets the same answer from the same two additions, by moving
//! the interval instead of correcting the sum. Directed upward, `up(v)` is
//! `RN(v + h)` with `h` half the gap between doubles, for every `v` that is
//! not on the grid of doubles: `v + h` is then nearer to `up(v)` than to any
//! other double. Directed downward, `down(v)` is `RN(v - h)`. So if
//! `RN(A + h)` and `RN(B + h)` are equal for the ends `A` and `B` of the
//! interval, no double lies between them and that double is `up(v)` for every
//! `v` in it. The mode is a constant added to `fl`.

use super::{Rounding, RoundingMode};

/// 2^-11: how far from either end of [1, 2) `fh` must be.
const MARGIN: f64 = f64::from_bits(0x3f40_0000_0000_0000);
/// 2^-53, half the gap between doubles in [1, 2).
const HALF_GAP: f64 = f64::from_bits(0x3ca0_0000_0000_0000);

/// The result `r` of the mode for the exact value `v`, when every `v` within
/// `eps` of `fh + fl` rounds to the same `r`; `None` when that is not
/// certain. `r` is in [1, 2) (the grid of 2^-52 that the trick above needs).
///
/// Contract, checked by `debug_assert!`: `2^-62 <= eps` and
/// `|fl| + 2 eps < 2^-12`. `fh` is any double: one not in `(1 + 2^-11,
/// 2 - 2^-11)` gets `None` (a caller whose `fh` is in another binade scales
/// `fh` and `fl` by the same power of two, exactly), because `fh + fl` may
/// then leave [1, 2), where the gap between doubles is another.
///
/// What it guarantees. `Some(r)` is a result the C's test also gives: with
/// `round_sum::<R>(fh, fl + eps)` and `round_sum::<R>(fh, fl - eps)` equal
/// (the C rounds `fl + eps` and `fl - eps` in the mode, which moves each by at
/// most one unit of its last place, at most `2^-65`, which is at most
/// `eps / 8`), both are `r`. The interval tested here is `eps` widened by a
/// quarter (`1.25 eps`, which stays at least `1.17 eps` after the addition to
/// `fl` rounds): it covers that of the C, so `None` happens a little more
/// often than the C's test failing, and then the caller runs the C's own
/// test.
///
/// For [`Nearest`](super::Nearest) it is the plain test of the C (`eps`
/// unwidened), whatever `fh` is.
#[inline(always)]
pub(crate) fn round_pair<R: Rounding>(fh: f64, fl: f64, eps: f64) -> Option<f64> {
    if R::MODE == RoundingMode::Nearest {
        let (ub, lb) = (fh + (fl + eps), fh + (fl - eps));
        return if ub == lb { Some(lb) } else { None };
    }
    debug_assert!(eps >= f64::from_bits(0x3c10_0000_0000_0000) && fl.abs() + 2.0 * eps < 2.441e-4);
    if !(fh > 1.0 + MARGIN && fh < 2.0 - MARGIN) {
        return None;
    }
    let widened = eps + 0.25 * eps;
    let (high, low) = match R::MODE {
        RoundingMode::Upward => (HALF_GAP + widened, HALF_GAP - widened),
        _ => (widened - HALF_GAP, -HALF_GAP - widened),
    };
    let ub = fh + (fl + high);
    let lb = fh + (fl + low);
    if ub == lb { Some(ub) } else { None }
}

/// `s`, the round-to-nearest sum of a double-double `s + e` (`e` its exact
/// tail), rounded in the mode, when the tail is surely on the side its sign
/// says: `|e| > eps`, where `eps` bounds the error of the double-double (a
/// stage past a fast path's, whose own error bound is looser). `None` within
/// `eps` of zero, where the exact value may be on either side of `s`.
///
/// For finite `s` and `e` with `s` the nearest double to `s + e`, as `directed`
/// requires; and the exact value is `s + e` up to `eps`, so that no double lies
/// between it and `s`.
#[inline(always)]
pub(crate) fn round_tail<R: Rounding>(s: f64, e: f64, eps: f64) -> Option<f64> {
    if e.abs() > eps {
        Some(super::directed::<R>(s, e))
    } else {
        None
    }
}

#[cfg(test)]
mod tests;
