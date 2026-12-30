//! The double operations of CORE-MATH's binary32 functions of two arguments
//! (`atan2f`, `atan2pif`, `hypotf`, `powf`, `compoundf`), each rounded in the
//! mode as the C's operation is under `fesetround`: a sum, a difference, a
//! product, a fused multiply-add, a quotient and a square root, with short
//! names so that a translation reads like the C. Called with
//! [`Nearest`](super::Nearest) each is the plain operation (`add::<Nearest>(a,
//! b)` is `a + b`), so the plain functions keep the C's arithmetic to nearest.

use super::{Rounding, RoundingMode, round_div, round_fma, sqrt as round_sqrt};

pub(crate) use super::dd::{add, mul, sub};

/// `a * b + c` with one rounding in the mode: the C's `__builtin_fma`.
#[inline(always)]
pub(crate) fn fma<R: Rounding>(a: f64, b: f64, c: f64) -> f64 {
    round_fma::<R>(a, b, c)
}

/// `a / b` in the mode.
#[inline(always)]
pub(crate) fn div<R: Rounding>(a: f64, b: f64) -> f64 {
    round_div::<R>(a, b)
}

/// The square root of a double that is not negative (a zero gives itself, an
/// infinity or a NaN what the root to nearest gives), in the mode: the C's
/// `__builtin_sqrt`.
#[inline(always)]
pub(crate) fn sqrt<R: Rounding>(x: f64) -> f64 {
    if R::MODE == RoundingMode::Nearest || x == 0.0 || !x.is_finite() {
        x.sqrt()
    } else {
        round_sqrt::<R>(x).0
    }
}
