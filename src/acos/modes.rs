//! Correctly rounded arc cosine of a binary64 value in each of the four
//! rounding modes: the entry points and the rounding test of `cr_acos`.
//!
//! The C never reads the mode: it relies on the hardware rounding every
//! operation under `fesetround`. Here the fast path runs in round-to-nearest
//! arithmetic, as CORE-MATH's error bounds (`eps` and `eps1`, their analysis
//! for round-to-nearest arithmetic; their comments name the directed-mode
//! inputs that made them widen `eps`) are stated for it, and the operations
//! whose result the mode changes are emulated exactly:
//!
//! - the sum of the pair `0` or `pi` for |x| = 1 is [`round_sum`];
//! - the rounding tests compare `lb = fh + (fl - eps)` and `ub = fh + (fl +
//!   eps)` (`eps` has the sign of `z * t` in the C and is negative for some
//!   arguments; the small-argument branch has a constant `eps1`), each
//!   addition rounded in the mode. [`ends`] computes them as the C does, each
//!   sum a [`round_sum`]. A test first asks [`fast_form`], the shared
//!   [`round_pair_scaled`] on `|eps|` (a result of it is one the C's test also
//!   gives), and runs the C's own, out of line ([`ends_directed`]), where it
//!   declines;
//! - the accurate path (`refine.rs`) is not run in round-to-nearest, as the
//!   fast path is: every operation of it is rounded in the mode, with the
//!   helpers of `src/rounding/dd.rs` and `round_div`, `sqrt`, `round_fma`
//!   (the reason is in `dd.rs`: the sign of a tail a hundred bits below the
//!   result decides the results that lie within 2^-52 of a unit in the last
//!   place of a double, and it depends on the arithmetic that computed it).
//!   The sums of its exceptions and its final sum are `round_sum`.

use super::{acos, acos_in};
use crate::rounding::{
    Downward, Rounding, RoundingMode, TowardZero, Upward, round_pair_scaled, round_sum,
};

/// The correctly rounded arc cosine of `x` in the rounding mode `R`: the result
/// of CORE-MATH's `cr_acos` run under `fesetround` of that mode, bit for bit,
/// with the mode chosen by the type `R` ([`Nearest`](crate::Nearest),
/// [`Upward`], [`Downward`] or [`TowardZero`]) and never by the hardware.
///
/// The result is the double that mode rounds the exact acos(`x`) to.
/// `acos(1)` is +0 (exact), `acos(-1)` is the double next to pi that the mode
/// chooses, and `acos(+-0.0)` and the arguments near it give the double next
/// to pi/2 that the mode chooses. For |`x`| > 1 (infinities included) the
/// result is the default NaN, and a NaN argument gives its quieted self, in
/// every mode.
pub fn acos_with<R: Rounding>(x: f64) -> f64 {
    // One function for each mode, each a copy of the body with the mode
    // folded in. `acos_with` must not hold the body itself: a function it
    // reaches would be exported, called through the symbol table, and no
    // longer the code of `acos`.
    match R::MODE {
        RoundingMode::Nearest => acos(x),
        RoundingMode::Upward => acos_upward(x),
        RoundingMode::Downward => acos_downward(x),
        RoundingMode::TowardZero => acos_toward_zero(x),
    }
}

#[inline(never)]
fn acos_upward(x: f64) -> f64 {
    acos_in::<Upward>(x)
}

#[inline(never)]
fn acos_downward(x: f64) -> f64 {
    acos_in::<Downward>(x)
}

#[inline(never)]
fn acos_toward_zero(x: f64) -> f64 {
    acos_in::<TowardZero>(x)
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
