//! Correctly rounded arc sine of a binary64 value in each of the four
//! rounding modes: the entry points and the rounding test of `cr_asin`.
//!
//! The C never reads the mode: it relies on the hardware rounding every
//! operation under `fesetround`. Here the fast path runs in round-to-nearest
//! arithmetic, as CORE-MATH's error bound `eps` (their analysis, for
//! round-to-nearest arithmetic; their comments name the directed-mode inputs
//! that made them widen it) is stated for it, and the operations whose result
//! the mode changes are emulated exactly:
//!
//! - the tiny argument, `fma(2^-55, x, x)`, is [`round_fma`];
//! - the sum of the pair `+-pi/2` for |x| = 1 is [`round_sum`];
//! - the rounding test compares `lb = fh + (fl - eps)` and `ub = fh + (fl +
//!   eps)`, each addition rounded in the mode. [`ends`] computes them as the
//!   C does, each sum a [`round_sum`]. The test first asks [`fast_form`],
//!   the shared [`round_pair_scaled`] (a result of it is one the C's test
//!   also gives), and runs the C's own, out of line ([`ends_directed`]),
//!   where it declines;
//! - the accurate path (`refine.rs`) is not run in round-to-nearest, as the
//!   fast path is: every operation of it is rounded in the mode, with the
//!   helpers of `src/rounding/dd.rs` and `round_div`, `sqrt`, `round_fma`.
//!   Its tail, a hundred bits below the result, decides the results that lie
//!   within 2^-52 of a unit in the last place of a double, and the sign of
//!   that tail depends on the arithmetic that computed it (see `dd.rs`). The
//!   final sum and the sums of its table of exceptions are `round_sum`.

use super::{asin, asin_in};
use crate::rounding::{
    Downward, Rounding, RoundingMode, TowardZero, Upward, round_pair_scaled, round_sum,
};

/// The correctly rounded arc sine of `x` in the rounding mode `R`: the result
/// of CORE-MATH's `cr_asin` run under `fesetround` of that mode, bit for bit,
/// with the mode chosen by the type `R` ([`Nearest`](crate::Nearest),
/// [`Upward`], [`Downward`] or [`TowardZero`]) and never by the hardware.
///
/// The result is the double that mode rounds the exact asin(`x`) to.
/// `asin(+-0.0)` is the zero itself (exact). For 0 < |`x`| < 0x1.7137449123ef6p-26
/// the arc sine is just beyond `x` in magnitude, so the result is `x` or the
/// double next to it away from zero, as the mode says. `asin(+-1)` is the
/// double next to `+-pi/2` that the mode chooses. For |`x`| > 1 (infinities
/// included) the result is the default NaN, and a NaN argument gives its
/// quieted self, in every mode.
pub fn asin_with<R: Rounding>(x: f64) -> f64 {
    // One function for each mode, each a copy of the body with the mode
    // folded in. `asin_with` must not hold the body itself: a function it
    // reaches would be exported, called through the symbol table, and no
    // longer the code of `asin`.
    match R::MODE {
        RoundingMode::Nearest => asin(x),
        RoundingMode::Upward => asin_upward(x),
        RoundingMode::Downward => asin_downward(x),
        RoundingMode::TowardZero => asin_toward_zero(x),
    }
}

#[inline(never)]
fn asin_upward(x: f64) -> f64 {
    asin_in::<Upward>(x)
}

#[inline(never)]
fn asin_downward(x: f64) -> f64 {
    asin_in::<Downward>(x)
}

#[inline(never)]
fn asin_toward_zero(x: f64) -> f64 {
    asin_in::<TowardZero>(x)
}

/// The two ends of the C's rounding test, as it runs under `fesetround`: `ub =
/// fh + (fl + eps)` and `lb = fh + (fl - eps)`, each sum rounded in the mode.
/// The C returns `lb` when they agree, and otherwise calls its accurate path
/// with `lb`. To nearest the sums are plain additions.
#[inline(always)]
pub(super) fn ends<R: Rounding>(fh: f64, fl: f64, eps: f64) -> (f64, f64) {
    let ub = round_sum::<R>(fh, round_sum::<R>(fl, eps));
    let lb = round_sum::<R>(fh, round_sum::<R>(fl, -eps));
    (ub, lb)
}

/// [`ends`] out of line and cold, for a directed mode: the fast form decides
/// all but a few calls in a thousand, and inlined at its call the four sums
/// would grow the common path.
#[inline(never)]
#[cold]
pub(super) fn ends_directed<R: Rounding>(fh: f64, fl: f64, eps: f64) -> (f64, f64) {
    ends::<R>(fh, fl, eps)
}

/// The shared fast form of the test, in a directed mode: [`round_pair_scaled`]
/// answers with the result the C's test also gives, or declines (`None`,
/// always for round-to-nearest, where the C's test is two additions already)
/// and the caller runs the C's own test.
#[inline(always)]
pub(super) fn fast_form<R: Rounding>(fh: f64, fl: f64, eps: f64) -> Option<f64> {
    if R::MODE == RoundingMode::Nearest {
        return None;
    }
    round_pair_scaled::<R>(fh, fl, eps)
}

#[cfg(test)]
mod tests;
