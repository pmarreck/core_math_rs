//! Correctly rounded error function of a binary64 value in each of the four
//! rounding modes: the directed modes' path and entry points.
//!
//! The fast path, `cr_erf_fast`, returns a double-double `h + l` and a
//! relative error bound `err`; the C's rounding test then compares `u + (v -
//! err u)` with `u + (v + err u)` (`u`, `v` being `h` and `l` with the sign
//! of the argument), the two sums computed in the mode. That test is not
//! copied. The approximation stays in round-to-nearest arithmetic, the
//! arithmetic its bound was derived for (CORE-MATH's analysis), and the
//! decision is the shared [`decide`] of `src/rounding/decide.rs`, which gives
//! the result of the mode when `h + l` is further than the bound from a
//! double and declines otherwise; the accurate path then decides, as the
//! C's does when its test fails.
//!
//! The tiny range (|x| < 2^-61) and the saturation to +-1 (|x| above the
//! cutoff where erf rounds to +-1 in round-to-nearest) are the C's own
//! operations in the mode, emulated one by one with the helpers of
//! `src/rounding.rs`. The accurate path is the C's, every operation in the
//! mode (`cr_erf_accurate::<R>`), so that it gives the values the C gives
//! under `fesetround`, including where the exact value is too near a double
//! for its accuracy: its last operation, the sum `h + l`, is the mode's too.

use super::{CH, CL, cr_erf_accurate, cr_erf_fast, erf};
use crate::b;
use crate::nan::quieted;
use crate::rounding::{
    Downward, Rounding, RoundingMode, TowardZero, Upward, decide, round_fma, round_product,
    round_sum,
};

/// The correctly rounded error function of `x` in the rounding mode `R`: the
/// result of CORE-MATH's `cr_erf` run under `fesetround` of that mode, bit
/// for bit, with the mode chosen by the type `R` ([`Nearest`](crate::Nearest),
/// [`Upward`], [`Downward`] or [`TowardZero`]) and never by the hardware.
///
/// The result is the double that the mode rounds the exact erf(`x`) to. For
/// a tiny `x` (|x| < 2^-61) erf(`x`) is just below 2 `x` / sqrt(pi) in
/// magnitude (by less than 2^-123 relative), and the result is that value in
/// the mode. For a large |`x`| erf(`x`) is within a half unit of 1 (of -1)
/// and the result is 1 (-1) or the double next to it toward zero, as the mode
/// says. erf(+-0) is the zero itself and erf(+-infinity) is +-1, exactly. A
/// NaN gives a NaN, in every mode.
pub fn erf_with<R: Rounding>(x: f64) -> f64 {
    // One function for each mode, each a copy of the body with the mode
    // folded in. `erf_with` must not hold the body itself: a function it
    // reaches would be exported, called through the symbol table, and no
    // longer the code of `erf`.
    match R::MODE {
        RoundingMode::Nearest => erf(x),
        RoundingMode::Upward => erf_upward(x),
        RoundingMode::Downward => erf_downward(x),
        RoundingMode::TowardZero => erf_toward_zero(x),
    }
}

#[inline(never)]
fn erf_upward(x: f64) -> f64 {
    erf_in::<Upward>(x)
}

#[inline(never)]
fn erf_downward(x: f64) -> f64 {
    erf_in::<Downward>(x)
}

#[inline(never)]
fn erf_toward_zero(x: f64) -> f64 {
    erf_in::<TowardZero>(x)
}

/// 1 + 2^-48: the factor that makes the bound `err * |h|` a bound on the
/// error of `h + l` whatever `l` is (see `bound`).
const WIDEN: f64 = b(0x3ff0000000000010);

/// A bound on |h + l - erf(z)| from the fast path's `h` and relative error
/// `err`, for [`decide`]: `h` is `u`, with the sign of the argument or not.
///
/// CORE-MATH's bound is |h + l - erf(z)| < err * |erf(z)|, and |erf(z)| <=
/// (|h| + |l|)(1 + err) with |l| far below 2^-48 |h| (the tail of a
/// double-double), so `err * WIDEN * |h|` is above the bound, whatever the
/// roundings of the two products (each at most 2^-53 relative, against the
/// 2^-48 of the factor). `err` is known as early as the branch of the fast
/// path, so `err * WIDEN` is off the chain from `h`.
#[inline(always)]
fn bound(u: f64, err: f64) -> f64 {
    u.abs() * (err * WIDEN)
}

/// `cr_erf` of CORE-MATH in the mode `R`, for the directed modes.
#[inline(always)]
fn erf_in<R: Rounding>(x: f64) -> f64 {
    let z = x.abs();
    let ux = z.to_bits();
    // erf(x) rounds to +/-1 for RNDN for |x| > 0x1.7afb48dc96626p+2
    if ux > 0x4017afb48dc96626 {
        let os = 1.0f64.copysign(x);
        // the encoding of +Inf
        const MASK: u64 = 0x7ff0000000000000;
        if ux > MASK {
            return quieted(x); // NaN
        }
        if ux == MASK {
            return os; // +/-Inf
        }
        // The C's `os - 0x1p-54 * os`: the product is exact, and the
        // difference, which is half a gap below 1 (above -1), is rounded in
        // the mode: to 1 (-1) or to the double next to it toward zero.
        return round_sum::<R>(os, -(b(0x3c90000000000000) * os));
    }
    if z < b(0x3c20000000000000) {
        // 0x1p-61
        if x == 0.0 {
            return x;
        }
        return erf_tiny::<R>(x);
    }
    let (h, l, err) = cr_erf_fast(z);
    let sign = x.to_bits() & 0x8000000000000000;
    let u = b(h.to_bits() ^ sign);
    let v = b(l.to_bits() ^ sign);
    if let Some(r) = decide::<R>(u, v, bound(u, err)) {
        return r;
    }

    let (h, l) = cr_erf_accurate::<R>(z);

    // The C's `h + l` and `(-h) + (-l)`, in the mode.
    if x >= 0.0 {
        round_sum::<R>(h, l)
    } else {
        round_sum::<R>(-h, -l)
    }
}

/// The C's computation for 0 < |x| < 2^-61 in the mode, operation by
/// operation: erf(x) is 2/sqrt(pi) * x to a relative 2^-123, and the C
/// corrects the tentative result `y` with the residual of a double-double
/// product evaluated at 2^106 x, out of the subnormal range.
///
/// Every operation whose rounding the mode changes is a helper. The scaling
/// by 2^106 and by 2^-106 of an exact value, and the subtraction `h - y *
/// 2^106` (both operands within a factor two of each other, so by Sterbenz's
/// lemma exact in every mode: `h` and `y` are the same product rounded at
/// scales 2^106 apart, `y` possibly on the subnormal grid, which moves it by
/// less than its own size) are plain operations, as in the C.
#[inline(always)]
fn erf_tiny<R: Rounding>(x: f64) -> f64 {
    let y = round_product::<R>(CH, x); // tentative result
    // scale x by 2^106 to get out the subnormal range (exact)
    let sx = x * b(0x4690000000000000); // 0x1p106
    // `a_mul(CH, sx)`: the product in the mode and its remainder, itself
    // exact for either rounding of the product
    let h = round_product::<R>(CH, sx);
    let mut l = round_fma::<R>(CH, sx, -h);
    l = round_fma::<R>(CL, sx, l);
    // the residual h + l - y: h - y * 2^106 is exact since h and y are very close
    l = round_sum::<R>(l, h - y * b(0x4690000000000000));
    round_fma::<R>(l, b(0x3950000000000000), y) // 0x1p-106
}

#[cfg(test)]
mod tests;
