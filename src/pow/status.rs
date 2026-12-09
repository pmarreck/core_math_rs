//! The rounding modes and the exception flags of `pow`: `pow_with` and
//! `pow_status`, and what they add to the body of `cr_pow` (`pow_in`).
//!
//! The flags are IEEE 754's, not the C's where they differ: inexact for every
//! result that is not exact, overflow when the result rounded with an
//! unbounded exponent range exceeds the largest double, underflow when it is
//! tiny after rounding (below 2^-1022) and inexact, invalid and division by
//! zero for the special cases; no flag for an exact result (a power that is a
//! double, the square root of a perfect square). CORE-MATH's `cr_pow` raises
//! other flags in some cases (and one wrong result, `pow(-2^-1024, -1)` in a
//! directed mode), which the oracle's MPFR check confirms and counts; see
//! docs/plan_context/pow-upstream-report.md. The result for a case of that
//! kind is the correctly rounded one, not the C's.

use super::fast::{Range, range};
use super::generic::pow_in;
use crate::RoundingUnproven;
use crate::rounding::{
    Downward, Nearest, Rounding, RoundingMode, TowardZero, Upward, round_fma, round_pair, round_sum,
};
use crate::status::Status;

/// A recorder of the exception flags of a call: `()` records nothing, so
/// that the plain functions compile to the code they had without flags,
/// and [`Status`] accumulates them.
pub(super) trait Flags {
    /// Whether anything is recorded: code that only computes flags is
    /// guarded by it, and vanishes from the functions that record nothing.
    const ON: bool;

    /// Records that the C raises `flag` here.
    fn raise(&mut self, flag: Status);
}

impl Flags for () {
    const ON: bool = false;

    #[inline(always)]
    fn raise(&mut self, _flag: Status) {}
}

impl Flags for Status {
    const ON: bool = true;

    #[inline(always)]
    fn raise(&mut self, flag: Status) {
        *self |= flag;
    }
}

/// The correctly rounded `x^y` in the rounding mode `R`: the result of
/// CORE-MATH's `cr_pow` run under `fesetround` of that mode, bit for bit,
/// except where the C is wrong (`pow(-2^-1024, -1)` in the upward and
/// downward modes, where it has the two results swapped: this returns the
/// correctly rounded one), with the mode chosen by the type `R`
/// ([`Nearest`](crate::Nearest), [`Upward`], [`Downward`] or [`TowardZero`])
/// and never by the hardware.
///
/// The result is the double that the mode rounds the exact x^y to. Results
/// that overflow are an infinity or the largest finite double, and results
/// that underflow a zero or the least subnormal, as the mode says. Where
/// CORE-MATH cannot establish the rounding (no known input) the result is
/// the closest one its last phase reached, as for [`pow`](crate::pow);
/// [`pow_status`] reports such inputs.
pub fn pow_with<R: Rounding>(x: f64, y: f64) -> f64 {
    // One function for each mode, each a copy of the body with the mode
    // folded in. `pow_with` must not hold the body itself: a function it
    // reaches would be exported, called through the symbol table, and no
    // longer the code of `pow`.
    match R::MODE {
        RoundingMode::Nearest => super::pow(x, y),
        RoundingMode::Upward => pow_upward(x, y),
        RoundingMode::Downward => pow_downward(x, y),
        RoundingMode::TowardZero => pow_toward_zero(x, y),
    }
}

#[inline(never)]
fn pow_upward(x: f64, y: f64) -> f64 {
    let (Ok(r) | Err(r)) = pow_in::<Upward, ()>(x, y, &mut ());
    r
}

#[inline(never)]
fn pow_downward(x: f64, y: f64) -> f64 {
    let (Ok(r) | Err(r)) = pow_in::<Downward, ()>(x, y, &mut ());
    r
}

#[inline(never)]
fn pow_toward_zero(x: f64, y: f64) -> f64 {
    let (Ok(r) | Err(r)) = pow_in::<TowardZero, ()>(x, y, &mut ());
    r
}

/// `x^y` in the rounding mode `R` and the exception flags it raises: the
/// result is bit for bit that of [`pow_with`], and the flags are IEEE 754's,
/// with underflow after rounding as the type [`Status`] documents (those that
/// CORE-MATH's `cr_pow` raises under `fesetround` of the mode, read with
/// `fetestexcept`, except on the few inputs where the C raises others); or the
/// error [`RoundingUnproven`] where the C cannot establish the rounding.
///
/// - A NaN argument gives a NaN, invalid for a signaling NaN (quiet bit
///   clear) in either argument. `pow(x, +-0)` is 1 for every `x`, a quiet NaN
///   included, and `pow(1, y)` is 1 for every `y`; both silent.
/// - A negative finite `x` with a `y` that is not an integer is a NaN and
///   raises invalid. `pow(+-0, y)` for a finite `y < 0` is an infinity and
///   raises division by zero; the infinities and the other zero results are
///   exact and raise nothing.
/// - A result that is a double (an integer power whose significand fits, a
///   power of two, the square root of a perfect square) is exact and raises
///   nothing. Every other finite result raises inexact, with overflow when
///   the result rounded with an unbounded exponent range exceeds the largest
///   double, and with underflow when that rounded result is below 2^-1022.
///   The C's flags differ from these on a few inputs (see the module's
///   documentation); `pow_status` has the ones above.
pub fn pow_status<R: Rounding>(x: f64, y: f64) -> Result<(f64, Status), RoundingUnproven> {
    // As in `pow_with`: the generic function reaches no more than these.
    match R::MODE {
        RoundingMode::Nearest => status_nearest(x, y),
        RoundingMode::Upward => status_upward(x, y),
        RoundingMode::Downward => status_downward(x, y),
        RoundingMode::TowardZero => status_toward_zero(x, y),
    }
}

/// `pow_in` in the mode `R` with the flags it raises.
#[inline(always)]
fn status_in<R: Rounding>(x: f64, y: f64) -> Result<(f64, Status), RoundingUnproven> {
    let mut flags = Status::NONE;
    match pow_in::<R, Status>(x, y, &mut flags) {
        Ok(result) => Ok((result, flags)),
        Err(approximation) => Err(RoundingUnproven::new(approximation)),
    }
}

#[inline(never)]
fn status_nearest(x: f64, y: f64) -> Result<(f64, Status), RoundingUnproven> {
    status_in::<Nearest>(x, y)
}

#[inline(never)]
fn status_upward(x: f64, y: f64) -> Result<(f64, Status), RoundingUnproven> {
    status_in::<Upward>(x, y)
}

#[inline(never)]
fn status_downward(x: f64, y: f64) -> Result<(f64, Status), RoundingUnproven> {
    status_in::<Downward>(x, y)
}

#[inline(never)]
fn status_toward_zero(x: f64, y: f64) -> Result<(f64, Status), RoundingUnproven> {
    status_in::<TowardZero>(x, y)
}

/// The error bound of the fast path's test, relative: the floor of the
/// absolute `eps` that `round_pair` accepts (2^-62).
const EPS_FLOOR: f64 = f64::from_bits(0x3c10_0000_0000_0000);

/// The rounding test of the fast path in a directed mode, in the binade of
/// `eh`: the result of the mode that every value within `err * |eh|` of
/// `eh + el` rounds to, scaled like `eh` (the caller multiplies by the power
/// of two); `None` where that is not certain. `negative` is the sign of the
/// result, whose magnitude `eh + el` approximates.
///
/// The C computes `res_min = res_h + fma(err, -res_h, res_l)` and `res_max`
/// likewise in the mode, and takes `res_max` when they are equal. With
/// `res_h = eh * d` and `res_l = el * d` for a power of two `d` (exact, since
/// the result is a normal double) that is `d` times the same expressions of
/// `eh` and `el`; for a negative result they are the negatives of the
/// expressions of the opposite mode. `round_pair` answers where the interval
/// is inside the binade and away from its ends (almost always), and the C's
/// own test, in this mode, the rest.
#[inline(always)]
pub(super) fn directed_test<R: Rounding>(
    eh: f64,
    el: f64,
    err: f64,
    negative: bool,
) -> Option<f64> {
    if !negative {
        return test_positive::<R>(eh, el, err);
    }
    let magnitude = match R::MODE {
        RoundingMode::Upward => test_positive::<Downward>(eh, el, err),
        RoundingMode::Downward => test_positive::<Upward>(eh, el, err),
        _ => test_positive::<R>(eh, el, err),
    };
    magnitude.map(|r| -r)
}

#[inline(always)]
fn test_positive<R: Rounding>(eh: f64, el: f64, err: f64) -> Option<f64> {
    // `eps` is the half-width of the C's interval. `round_pair` wants at
    // least 2^-62; a wider interval only makes it give up more often.
    if let Some(r) = round_pair::<R>(eh, el, (err * eh).max(EPS_FLOOR)) {
        return Some(r);
    }
    let lo = round_sum::<R>(eh, round_fma::<R>(err, -eh, el));
    let hi = round_sum::<R>(eh, round_fma::<R>(err, eh, el));
    if lo == hi { Some(hi) } else { None }
}

/// The flags of a result the first phase settles, which is not exact: inexact,
/// with overflow or underflow where `rh` (the approximation of y log x)
/// shows the result out of range.
pub(super) fn fast_path_flags(rh: f64) -> Status {
    match range(rh) {
        Range::Overflow => Status::OVERFLOW | Status::INEXACT,
        Range::Underflow => Status::UNDERFLOW | Status::INEXACT,
        _ => Status::INEXACT,
    }
}
