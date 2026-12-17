//! Correctly rounded complementary error function of a binary64 value in each
//! of the four rounding modes: the directed modes' path and entry points.
//!
//! The fast path, `cr_erfc_fast`, returns a double-double `h + l` and an
//! absolute error bound `err`; the C's rounding test then compares `h + (l -
//! err)` with `h + (l + err)`, the two sums computed in the mode. That test
//! is not copied. The approximation stays in round-to-nearest arithmetic, the
//! arithmetic its bound was derived for (CORE-MATH's analysis), and the
//! decision is the shared [`decide`] of `src/rounding/decide.rs`, which gives
//! the result of the mode when `h + l` is further than `err` from a double
//! and declines otherwise; the accurate path then decides, as the C's does
//! when its test fails. `err` is the C's own value (a product of the bound
//! of `cr_erf_fast` and `h`, plus the error of the sum with 1 where it is not
//! exact), as the C's own test uses it.
//!
//! The ranges the C decides before its fast path (erfc rounds to 2, 1 or 0 to
//! nearest) are the C's own operations in the mode, emulated one by one with
//! the helpers of `src/rounding.rs`. The accurate path is the plain one up to
//! its last operations (see `accurate` and `asympt_accurate`), which are the
//! mode's.

use super::accurate::cr_erfc_accurate;
use super::{cr_erfc_fast, erfc};
use crate::b;
use crate::nan::quieted;
use crate::rounding::{
    Downward, Rounding, RoundingMode, TowardZero, Upward, decide, round_fma, round_product,
    round_sum,
};

/// The correctly rounded complementary error function of `x` in the rounding
/// mode `R`: the result of CORE-MATH's `cr_erfc` run under `fesetround` of
/// that mode, bit for bit, with the mode chosen by the type `R`
/// ([`Nearest`](crate::Nearest), [`Upward`], [`Downward`] or [`TowardZero`])
/// and never by the hardware.
///
/// The result is the double that the mode rounds the exact erfc(`x`) to.
/// erfc(+-0) is 1 exactly, erfc(+infinity) is 0 and erfc(-infinity) is 2,
/// exactly. For |`x`| very small erfc(`x`) is just below 1 (above 1 for a
/// negative `x`) and for a very negative `x` just below 2; for `x` beyond
/// 0x1.b39dc41e48bfdp+4 it is below half the least subnormal and the result
/// is 0 or the least subnormal. A NaN gives a NaN, in every mode.
pub fn erfc_with<R: Rounding>(x: f64) -> f64 {
    // One function for each mode, each a copy of the body with the mode
    // folded in. `erfc_with` must not hold the body itself: a function it
    // reaches would be exported, called through the symbol table, and no
    // longer the code of `erfc`.
    match R::MODE {
        RoundingMode::Nearest => erfc(x),
        RoundingMode::Upward => erfc_upward(x),
        RoundingMode::Downward => erfc_downward(x),
        RoundingMode::TowardZero => erfc_toward_zero(x),
    }
}

#[inline(never)]
fn erfc_upward(x: f64) -> f64 {
    erfc_in::<Upward>(x)
}

#[inline(never)]
fn erfc_downward(x: f64) -> f64 {
    erfc_in::<Downward>(x)
}

#[inline(never)]
fn erfc_toward_zero(x: f64) -> f64 {
    erfc_in::<TowardZero>(x)
}

/// `cr_erfc` of CORE-MATH in the mode `R`, for the directed modes.
#[inline(always)]
fn erfc_in<R: Rounding>(x: f64) -> f64 {
    let t = x.to_bits();
    let at = t & 0x7fffffffffffffff;

    if t >= 0x8000000000000000 {
        // x = -NaN or x <= 0 (excluding +0)
        // for x <= -0x1.7744f8f74e94bp2, erfc(x) rounds to 2 (to nearest)
        if t >= 0xc017744f8f74e94b {
            // x = NaN or x <= -0x1.7744f8f74e94bp2
            if t >= 0xfff0000000000000 {
                // -Inf or NaN
                if t == 0xfff0000000000000 {
                    return 2.0; // -Inf
                }
                return quieted(x); // -NaN
            }
            // The C's `2.0 - 0x1p-54`, a quarter of a gap below 2: 2 or the
            // double below it, as the mode says.
            return round_sum::<R>(2.0, -b(0x3c90000000000000));
        }

        // for -0x1.c5bf891b4ef6ap-54 <= x <= 0, erfc(x) rounds to 1 (to nearest)
        if b(0xbc9c5bf891b4ef6a) <= x {
            return round_fma::<R>(-x, b(0x3c90000000000000), 1.0); // above 1
        }
    } else {
        // x = +NaN or x >= 0 (excluding -0)
        // for x >= 0x1.b39dc41e48bfdp+4, erfc(x) < 2^-1075
        if at >= 0x403b39dc41e48bfd {
            // x = NaN or x >= 0x1.b39dc41e48bfdp+4
            if at >= 0x7ff0000000000000 {
                // +Inf or NaN
                if at == 0x7ff0000000000000 {
                    return 0.0; // +Inf
                }
                return quieted(x); // +NaN
            }
            // The C's `0x1p-1074 * 0.25`: 0 or the least subnormal, as the
            // mode says.
            return round_product::<R>(b(0x0000000000000001), 0.25);
        }

        // for 0 <= x <= 0x1.c5bf891b4ef6ap-55, erfc(x) rounds to 1 (to nearest)
        if x <= b(0x3c8c5bf891b4ef6a) {
            return round_fma::<R>(-x, b(0x3c90000000000000), 1.0); // below 1
        }
    }

    let (h, l, err) = cr_erfc_fast(x);
    if let Some(r) = decide::<R>(h, l, err) {
        return r;
    }

    cr_erfc_accurate::<R>(x)
}

#[cfg(test)]
mod tests;
