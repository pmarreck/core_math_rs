//! Correctly rounded sine of a binary64 value in each of the four rounding
//! modes: the directed modes' fast path and entry points.
//!
//! The fast path's approximation `fh + fl` (see `approx`) stays in
//! round-to-nearest arithmetic: CORE-MATH's error bound `eps` holds in every
//! mode, so it holds there. Only the rounding test is the mode's, and it is
//! not the C's test: the C rounds `fh + (fl - eps)` and `fh + (fl + eps)` in
//! the mode and returns the result when they agree. Here TwoSum splits the
//! sum `fh + fl` into the double nearest to it, `s`, and its error `e`
//! exactly. When `|e| > eps` the exact sine, which is within `eps` of
//! `fh + fl`, is on the side of `s` that `e`'s sign says, and no double lies
//! between it and `s`, so the result of any mode is `s` or the double next to
//! it on that side. When `|e| <= eps` the approximation is within `eps` of a
//! double and the accurate path decides. The C goes to its accurate path for
//! the same inputs, a few in a thousand.
//!
//! The accurate paths do not depend on the mode up to their last addition
//! (see `accurate`), so the result is correctly rounded in each mode whenever
//! the C's is.

use super::accurate::{sin_large_accurate_with, sin_small_accurate_with};
use super::approx::{self, EPS_LARGE, EPS_MODERATE};
use super::sin;
use crate::b;
use crate::rounding::{Downward, Rounding, RoundingMode, TowardZero, Upward};

/// The correctly rounded sine of `x` in the rounding mode `R`: the result of
/// CORE-MATH's `cr_sin` run under `fesetround` of that mode, bit for bit,
/// with the mode chosen by the type `R` ([`Nearest`](crate::Nearest),
/// [`Upward`], [`Downward`] or [`TowardZero`]) and never by the hardware.
///
/// The result is the double that mode rounds the exact sin(`x`) to. For a
/// tiny `x` (|x| < 2^-26) that is `x`, or the double next to `x` toward zero
/// (zero for the least subnormal), as the mode says: sin(`x`) is just below
/// `x` in magnitude. `sin(+0.0)` and `sin(-0.0)` are the zeros themselves,
/// and an infinity or a NaN gives a NaN, in every mode.
pub fn sin_with<R: Rounding>(x: f64) -> f64 {
    // One function for each mode, each a copy of the body with the mode
    // folded in. `sin_with` must not hold the body itself: a function it
    // reaches would be exported, called through the symbol table, and no
    // longer the code of `sin`.
    match R::MODE {
        RoundingMode::Nearest => sin(x),
        RoundingMode::Upward => sin_upward(x),
        RoundingMode::Downward => sin_downward(x),
        RoundingMode::TowardZero => sin_toward_zero(x),
    }
}

#[inline(never)]
fn sin_upward(x: f64) -> f64 {
    sin_in::<Upward>(x)
}

#[inline(never)]
fn sin_downward(x: f64) -> f64 {
    sin_in::<Downward>(x)
}

#[inline(never)]
fn sin_toward_zero(x: f64) -> f64 {
    sin_in::<TowardZero>(x)
}

/// `cr_sin` of CORE-MATH in the mode `R`, for the directed modes.
#[inline(always)]
fn sin_in<R: Rounding>(x: f64) -> f64 {
    let t = x.to_bits();
    let e = ((t >> 52) & 0x7ff) as i32;
    if e < 0x3ff - 26 {
        // |x| < 2^-26
        if t << 1 == 0 {
            return x;
        }
        return tiny::<R>(x);
    }
    if e < 0x3ff + 31 {
        // |x| < 2^31
        let (fh, fl) = approx::moderate(x, (t >> 63) as usize);
        if let Some(r) = decide::<R>(fh, fl, EPS_MODERATE) {
            return r;
        }
        if x.abs() < b(0x3ef0000000000000) {
            // 0x1p-16
            return sin_small_accurate_with::<R>(x);
        }
        return sin_large_accurate_with::<R>(x);
    }
    if e == 0x7ff {
        // NaN, +Inf and -Inf.
        return b(0x7ff8000000000000);
    }
    sin_large_in::<R>(x)
}

/// `cr_sin_large` of CORE-MATH in the mode `R`: the fast path for |x| >= 2^31.
#[inline(never)]
fn sin_large_in<R: Rounding>(x: f64) -> f64 {
    let (fh, fl) = approx::large(x);
    if let Some(r) = decide::<R>(fh, fl, EPS_LARGE) {
        return r;
    }
    sin_large_accurate_with::<R>(x)
}

/// The sine of a nonzero `x` with |x| < 2^-26, which the C computes as
/// `fma(x, -0x1p-54, x)` under the mode: the exact value x (1 - 2^-54) rounded
/// in the mode.
///
/// That value is below |x| in magnitude and above the double next to `x`
/// toward zero, call it `p`: |x| 2^-54 is less than the gap between `p` and
/// `x`, even where |x| is a power of two and the gap below it is the smaller
/// one, and the neighbor of the least subnormal is zero. So rounding away from
/// zero gives `x`, and rounding toward zero gives `p`, which is one less in the
/// bits. The sine itself, x - x^3/6 + ..., lies between the same two doubles,
/// so the correctly rounded sine is the same. This needs none of the helpers'
/// limits on the size of a product (|x| can be subnormal). `Nearest` is not
/// used (it is `sin`'s own fused multiply-add) and gives `x`: the value is
/// within half a gap of `x`, with a tie only at a power of two, where `x` is
/// the even one.
#[inline(always)]
fn tiny<R: Rounding>(x: f64) -> f64 {
    let toward_zero = match R::MODE {
        RoundingMode::Nearest => false,
        RoundingMode::Upward => x < 0.0,
        RoundingMode::Downward => x > 0.0,
        RoundingMode::TowardZero => true,
    };
    if toward_zero {
        f64::from_bits(x.to_bits() - 1)
    } else {
        x
    }
}

/// The result of the mode `R` for a value within `eps` of `fh + fl`, when
/// that is certain; `None` when `fh + fl` is within `eps` of a double.
/// Exact for any `fh` and `fl`, with a chain of seven dependent operations
/// between the sum and the result.
///
/// `fh + fl = s + e` exactly (TwoSum is exact for finite operands), `s` the
/// double nearest to it, so `|e|` is at most half the gap between `s` and its
/// neighbor on `e`'s side. If `|e| > eps`, the value `v` is within `eps` of
/// `s + e` and so strictly on `e`'s side of `s`, and short of that neighbor
/// (`|e| + eps` is less than the gap); and it is not `s`, nor a double: it is
/// a sine of a nonzero argument. The result is then `s` or that neighbor, as
/// the mode chooses: `s` itself when the mode rounds from `v` toward `s`, the
/// neighbor when it rounds the other way. The choice is made without a branch
/// on the random sign of `e`, as a change to the bits of `s`: one more is the
/// next double away from zero, one less the next toward zero.
#[inline(always)]
fn decide_exact<R: Rounding>(fh: f64, fl: f64, eps: f64) -> Option<f64> {
    let s = fh + fl;
    let z = s - fh;
    let e = (fh - (s - z)) + (fl - z);
    if e.abs() <= eps {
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

/// The exponent field of a binary64.
const EXPONENT: u64 = 0x7ff0_0000_0000_0000;
/// The sign bit of a binary64.
const SIGN: u64 = 1 << 63;
/// The fraction field of a binary64.
const FRACTION: u64 = (1 << 52) - 1;

/// [`decide_exact`] where the sum `fh + fl` stays in the binade of `fh`, in
/// the same two additions as the C's test (the result's dependent chain is
/// two additions long, as the C's); `None` where that fails (the caller
/// then runs `decide_exact`).
///
/// Directed upward, `up(v) = RN(v + h)` for every `v` that is not a double,
/// where `h` is half the gap between the doubles around `v` and `RN` rounds to
/// nearest: `v + h` is nearer to `up(v)` than to any other double. Downward,
/// `down(v) = RN(v - h)`. Toward zero is one of the two, by the sign of `v`.
/// So when `RN(Y + h + w)` and `RN(Y + h - w)` agree, no double lies in the
/// interval `Y +- w` and that double is `up(v)` for every `v` in it. Here
/// `Y = fh + fl`, `w` is `eps` widened by a quarter (which covers the rounding
/// of `fl + h +- w`: at most half a unit in the last place of a number below
/// 2^-13, 2^-67, against a quarter of `eps`, which is more than 2^-65), `h` is
/// signed for the mode and the sign of `fh`, and the two sums are added to `fh`
/// as the C adds `fl +- eps`. `h` is computed from `fh` alone, from its
/// exponent field, early, off the chain that follows `fl`.
///
/// What makes it valid is that the values `Y + h +- w` lie in the binade of
/// `fh` and not below `2^e + 4 gap` (`2^e` the power of two of `fh`): the
/// grid of doubles is uniform there, and `RN(v + h)` is `up(v)`. Below the
/// binade the gap halves, and a result `2^e` could be the rounding of a `v`
/// whose `up` is the double under it. This is checked on the result `g` that
/// came out, since `RN` is monotone and `g` is where both ends landed: its
/// sign and exponent field are those of `fh` and its fraction is at least 4.
/// (The top of the binade needs no margin: a value above it rounds to a
/// `g` of the next exponent.) `fh` is a zero or at least 2^-900 in magnitude:
/// a zero makes `h` an enormous number, whose exponent is not `fh`'s.
#[inline(always)]
fn decide_fast<R: Rounding>(fh: f64, fl: f64, eps: f64) -> Option<f64> {
    let fh_bits = fh.to_bits();
    // 2^(e - 53) for the exponent 2^e of fh: half the gap between doubles
    // there. Its sign: up for upward, down for downward, and for toward zero
    // opposite to the sign of fh.
    let half = (fh_bits & EXPONENT).wrapping_sub(53 << 52) & EXPONENT;
    let signed = match R::MODE {
        RoundingMode::Nearest => half,
        RoundingMode::Upward => half,
        RoundingMode::Downward => half | SIGN,
        RoundingMode::TowardZero => half | (!fh_bits & SIGN),
    };
    let h = f64::from_bits(signed);
    let w = eps + 0.25 * eps;
    let high = h + w;
    let low = h - w;
    let ub = fh + (fl + high);
    let lb = fh + (fl + low);
    let g = ub.to_bits();
    // The same sign and exponent as fh, and the fraction at least 4.
    let same_binade = (g ^ fh_bits) >> 52 == 0;
    let interior = g & FRACTION >= 4;
    if ub == lb && same_binade && interior {
        Some(ub)
    } else {
        None
    }
}

/// The result of the mode `R` for a value within `eps` of `fh + fl`, when
/// that is certain; `None` when `fh + fl` is within `eps` of a double (see
/// [`decide_exact`] and [`decide_fast`]).
#[inline(always)]
fn decide<R: Rounding>(fh: f64, fl: f64, eps: f64) -> Option<f64> {
    match decide_fast::<R>(fh, fl, eps) {
        Some(r) => Some(r),
        None => decide_exact::<R>(fh, fl, eps),
    }
}

#[cfg(test)]
mod tests;
