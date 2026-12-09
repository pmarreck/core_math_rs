// Correctly rounded e^x-1 function for binary64 values.
//
// Copyright (c) 2024 Alexei Sibidanov.
//
// This file is part of the CORE-MATH project
// (https://core-math.gitlabpages.inria.fr/).
//
// Permission is hereby granted, free of charge, to any person obtaining a copy
// of this software and associated documentation files (the "Software"), to deal
// in the Software without restriction, including without limitation the rights
// to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
// copies of the Software, and to permit persons to whom the Software is
// furnished to do so, subject to the following conditions:
//
// The above copyright notice and this permission notice shall be included in all
// copies or substantial portions of the Software.
//
// THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
// IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
// FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
// AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
// LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
// OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
// SOFTWARE.
//
// ExNative translated this file into Rust from src/binary64/expm1/expm1.c of CORE-MATH at the pinned revision 4531625f19bbc37c122cb3a6d3084c00db98a70a.
// Source map: `fasttwosum`, `fastsum`, `muldd` and `as_ldexp` are lines 83-87, 89-93, 95-99 and 129-144, shared with exp (src/exp/mod.rs: the C's helpers are the same text); `cr_expm1` is lines 361-441, with its fast path for |x| < 0.25 (lines 372-391) in `small` and its fast path for |x| >= 0.25 (lines 421-440) in `large`; `expm1` is those two paths for 2^-53 <= |x| < 37.4, the rest being `cr_expm1`. Rounding modes (`expm1_with`): the operations whose result depends on the hardware mode become the helpers of src/rounding.rs: `fma(0x1p-54, |x|, x)` (line 367, for |x| < 2^-53) is decided exactly in `tiny`; `z*z` (line 405) is `overflow`; the arithmetic of the saturation toward -1 (lines 411-413: `-1.0 + 0x1p-55` and the expression after it) is `round_sum` and `round_product`; `ub` and `lb` (lines 389 and 437) use `round_sum`; every operation of `as_expm1_accurate` (lines 288-359), its helpers and `as_expm1_database`'s sum (line 175) is `round_sum`, `round_product` or `round_fma`, so that it rounds as the C does under `fesetround`; the fast paths' intermediates stay in round-to-nearest.

//! Correctly rounded e^x-1 for binary64 values: the fast paths.

mod accurate;
mod status;
mod tables;

pub use status::expm1_status;

use crate::exp_family::{as_ldexp, fastsum, fasttwosum, muldd};
use crate::rounding::{
    Downward, Nearest, Rounding, RoundingMode, TowardZero, Upward, overflow, round_pair_scaled,
    round_product, round_sum,
};
use crate::{b, nearest_i64};
use accurate::{as_expm1_accurate, as_expm1_accurate_with};
use tables::{T0, T1, TZ};

/// The correctly rounded e^`x` - 1 (`cr_expm1` of CORE-MATH), rounded to
/// nearest: [`expm1_with`] with [`Nearest`].
///
/// This is `cr_expm1`'s fast paths for 2^-53 <= |x| < 37.4 as a function of
/// its own. Every other argument goes to [`cr_expm1`], the C function as a
/// whole (see `exp` for the reason of the split). Both compute the same
/// bits: the arithmetic is the same `small` and `large`.
pub fn expm1(x: f64) -> f64 {
    expm1_in::<Nearest>(x)
}

/// The correctly rounded e^`x` - 1 in the rounding mode `R`: the result of
/// CORE-MATH's `cr_expm1` run under `fesetround` of that mode, bit for bit,
/// with the mode chosen by the type `R` ([`Nearest`], [`Upward`],
/// [`Downward`] or [`TowardZero`]) and never by the hardware.
///
/// The result is the double that mode rounds the exact e^`x` - 1 to: for
/// [`Upward`] the least double not below it, for [`Downward`] the greatest
/// double not above it, for [`TowardZero`] the one of those that is not
/// farther from zero. Results that overflow are an infinity or the largest
/// finite double, as the mode says. e^`x` - 1 is above -1 for every finite
/// `x`, so for a very negative `x` the result is -1 or the double after it
/// (toward zero), as the mode says. `expm1(+0.0)` is +0 and `expm1(-0.0)`
/// is -0, `expm1(-inf)` is -1 in every mode, and for a tiny `x` the result
/// is `x` or its neighbor toward zero (the exact value is a hair above
/// `x`).
///
/// [`Upward`]: crate::Upward
/// [`Downward`]: crate::Downward
/// [`TowardZero`]: crate::TowardZero
pub fn expm1_with<R: Rounding>(x: f64) -> f64 {
    // One function for each mode, each a copy of the body with the mode
    // folded in (see `exp_with`).
    match R::MODE {
        RoundingMode::Nearest => expm1(x),
        RoundingMode::Upward => expm1_upward(x),
        RoundingMode::Downward => expm1_downward(x),
        RoundingMode::TowardZero => expm1_toward_zero(x),
    }
}

#[inline(never)]
fn expm1_upward(x: f64) -> f64 {
    expm1_in::<Upward>(x)
}

#[inline(never)]
fn expm1_downward(x: f64) -> f64 {
    expm1_in::<Downward>(x)
}

#[inline(never)]
fn expm1_toward_zero(x: f64) -> f64 {
    expm1_in::<TowardZero>(x)
}

/// The body of `expm1` and of the functions `expm1_with` calls for the other
/// modes, with the mode folded away.
#[inline(always)]
fn expm1_in<R: Rounding>(x: f64) -> f64 {
    let aix = x.to_bits() & (!0u64 >> 1);
    // |x| < 0.25 and not tiny: the C's first fast path
    if aix < 0x3fd0000000000000 {
        if aix < 0x3ca0000000000000 {
            // |x| < 2^-53
            return (Paths::<R>::CR_EXPM1)(x);
        }
        let (fh, fl, eps) = small(x);
        return finish::<R>(fh, fl, eps).unwrap_or_else(|| (Paths::<R>::ACCURATE)(x));
    }
    // 0.25 <= |x| < 0x1.25e4f7b2737fap+5 (37.4): the C's second fast path,
    // where 2^ie is a normal double and the result is not -1 + 2^-55.
    if aix >= 0x40425e4f7b2737fa {
        return (Paths::<R>::CR_EXPM1)(x);
    }
    let (fh, fl, eps, ie) = large::<false>(x);
    match finish::<R>(fh, fl, eps) {
        Some(lb) => scale(lb, ie),
        None => (Paths::<R>::ACCURATE)(x),
    }
}

/// The rounding test of the fast paths: the result when the interval of
/// `fh + fl` within `eps` rounds to one double in the mode `R`, `None` when
/// it does not (`cr_expm1` then calls the accurate path).
///
/// In a directed mode first the test without the error terms of `round_sum`
/// (`round_pair_scaled`), which settles all but a few inputs in a thousand;
/// the C's own test, which it implies, settles the rest.
#[inline(always)]
fn finish<R: Rounding>(fh: f64, fl: f64, eps: f64) -> Option<f64> {
    if let Some(r) = round_pair_scaled::<R>(fh, fl, eps) {
        return Some(r);
    }
    if R::MODE == RoundingMode::Nearest {
        return None;
    }
    c_test::<R>(fh, fl, eps)
}

/// The C's own test, `ub != lb` of the rounding in the mode.
#[inline(never)]
#[cold]
fn c_test<R: Rounding>(fh: f64, fl: f64, eps: f64) -> Option<f64> {
    let ub = round_sum::<R>(fh, fl + eps);
    let lb = round_sum::<R>(fh, fl - eps);
    if ub != lb { None } else { Some(lb) }
}

/// The C's `as_ldexp(lb, ie)` for a result `lb * 2^ie` and an `ie` for which
/// 2^ie is a normal double (-54 <= ie <= 54 here): multiplying by 2^ie gives
/// the same bits as adding `ie` to the exponent field, and stays in the
/// vector register (see `exp`).
#[inline(always)]
fn scale(lb: f64, ie: i64) -> f64 {
    lb * f64::from_bits(((ie + 1023) as u64) << 52)
}

/// The fast path for 2^-53 <= |x| < 0.25 up to its rounding test: `fh + fl`
/// approximates e^x - 1 within `eps`.
#[inline(always)]
fn small(x: f64) -> (f64, f64, f64) {
    // BEGIN GENERATED C from expm1/expm1.c c (tools/tables)
    const C: [f64; 6] = [
        b(0x3f80000000000000),
        b(0x3f00000000000000),
        b(0x3e755555555551ad),
        b(0x3de555555555599c),
        b(0x3d511111ad1ad69d),
        b(0x3cb6c16c168b1fb5),
    ];
    // END GENERATED C
    let sx = b(0x4060000000000000) * x; // 0x1p7 * x
    let fx = crate::round_ties_even(sx);
    let z = sx - fx;
    let z2 = z * z;
    // The C's `(i64)fx`, without the checks of Rust's saturating cast (see `exp`).
    let i = nearest_i64(sx);
    let th = TZ[(i + 32) as usize][1];
    let tl = TZ[(i + 32) as usize][0];
    let fh = z * C[0];
    let fl = z2 * ((C[1] + z * C[2]) + z2 * (C[3] + z * (C[4] + z * C[5])));
    const E0: f64 = b(0x3bea000000000000); // 0x1.ap-65
    let eps = z2 * E0 + b(0x3970000000000000); // + 0x1p-104
    let (rh, mut rl) = fasttwosum::<Nearest>(th, fh);
    rl += tl + fl;
    let (fh, fl) = muldd::<Nearest>(th, tl, fh, fl);
    let (fh, fl) = fastsum::<Nearest>(rh, rl, fh, fl);
    (fh, fl, eps)
}

/// The fast path for 0.25 <= |x| up to its rounding test: `fh + fl`
/// approximates (e^x - 1) / 2^`ie` within `eps`. With `FULL` the offset is
/// dropped from `ie` = 75 on, as the C does (the largest `x` has `ie` up to
/// 1024); `expm1` itself stops at 37.4, where `ie` is at most 54.
#[inline(always)]
fn large<const FULL: bool>(x: f64) -> (f64, f64, f64, i64) {
    let (th, tl, dx, ie) = reduce(x);
    let dx2 = dx * dx;
    // BEGIN GENERATED CH from expm1/expm1.c ch (tools/tables)
    const CH: [f64; 4] = [
        b(0x3ff0000000000000),
        b(0x3fe0000000000000),
        b(0x3fc55555557e54ff),
        b(0x3fa55555553a12f4),
    ];
    // END GENERATED CH
    let p = (CH[0] + dx * CH[1]) + dx2 * (CH[2] + dx * CH[3]);
    let fh = th;
    let tx = th * dx;
    let mut fl = tl + tx * p;
    let eps = b(0x3c0833beace2b6fe) * th; // 1.64e-19 * th
    // off = -2^-ie, so that fh + off is 2^-ie (e^x - 1)
    let off = f64::from_bits(((2048 + 1023 - ie) as u64) << 52);
    let (fh, e) = if ie < 53 {
        fasttwosum::<Nearest>(off, fh)
    } else if !FULL || ie < 75 {
        fasttwosum::<Nearest>(fh, off)
    } else {
        (fh, 0.0)
    };
    fl += e;
    (fh, fl, eps, ie)
}

/// The argument reduction of the fast path: `th + tl` is 2^(i/4096) for the
/// integer `i` = `jt` & 4095 near x / ln(2) * 4096, `dx` the rest of `x`, and
/// `ie` the power of two.
#[inline(always)]
fn reduce(x: f64) -> (f64, f64, f64, i64) {
    const S: f64 = b(0x40b71547652b82fe); // 2^12 / ln(2)
    let y = x * S;
    let t = crate::round_ties_even(y);
    let jt = nearest_i64(y);
    let i0 = ((jt >> 6) & 0x3f) as usize;
    let i1 = (jt & 0x3f) as usize;
    let ie = jt >> 12;
    let t0h = T0[i0][1];
    let t0l = T0[i0][0];
    let t1h = T1[i1][1];
    let t1l = T1[i1][0];
    let (th, tl) = muldd::<Nearest>(t0h, t0l, t1h, t1l);
    const L2H: f64 = b(0x3f262e42ff000000);
    const L2L: f64 = b(0x3d0718432a1b0e26);
    let dx = (x - L2H * t) + L2L * t;
    (th, tl, dx, ie)
}

/// `cr_expm1` of CORE-MATH as a whole, for the arguments `expm1` leaves to it.
#[inline(never)]
fn cr_expm1(x: f64) -> f64 {
    cr_expm1_in::<Nearest>(x)
}

/// `cr_expm1` for the other rounding modes: a function of its own, so that
/// the round-to-nearest one stays as it was.
#[inline(never)]
fn cr_expm1_with<R: Rounding>(x: f64) -> f64 {
    cr_expm1_in::<R>(x)
}

/// The functions the fast paths hand over to, for the mode `R` (see `exp`).
struct Paths<R>(core::marker::PhantomData<R>);

impl<R: Rounding> Paths<R> {
    const CR_EXPM1: fn(f64) -> f64 = match R::MODE {
        RoundingMode::Nearest => cr_expm1,
        _ => cr_expm1_with::<R>,
    };
    const ACCURATE: fn(f64) -> f64 = match R::MODE {
        RoundingMode::Nearest => as_expm1_accurate,
        _ => as_expm1_accurate_with::<R>,
    };
}

/// `-1.0 + 0x1p-55` and the expression of the saturation toward -1, in the
/// mode `R`: the C's arithmetic under `fesetround`.
#[inline(always)]
fn saturated<R: Rounding>(x: f64) -> f64 {
    if x.to_bits() >= 0xc042b708872320e2 {
        // x <= -0x1.2b708872320e2p+5
        return round_sum::<R>(-1.0, b(0x3c80000000000000));
    }
    let a = round_sum::<R>(
        round_sum::<R>(b(0x40425e4f7b2737fa), x),
        b(0x3cc8486612173c69),
    );
    round_sum::<R>(
        round_product::<R>(a, b(0x3c971547652b82fe)),
        -b(0x3fefffffffffffff),
    )
}

/// The result of `cr_expm1` for an argument with |x| < 2^-53 (not 0): the
/// double `x` or its neighbor toward zero, as the mode says.
///
/// The C computes `fma(0x1p-54, |x|, x)`. That is the sum of `x` and a
/// positive amount 2^-54 |x| (positive whatever the sign of `x`, which is
/// the sign of the exact e^x - 1 - x too), less than half the distance from
/// `x` to its neighbors even where `x` is a power of two below which the
/// distance is half as much (a tie, which goes to `x`, the even one): so
/// `x` to nearest, upward the next double above `x` and downward `x`, and
/// toward zero `x` for a positive `x` and the next double above it for a
/// negative one. The product 2^-54 |x| can be below the helpers' limit of
/// 2^-969 or underflow, which is why this is decided here.
#[inline(always)]
fn tiny<R: Rounding>(x: f64) -> f64 {
    let above = match R::MODE {
        RoundingMode::Nearest | RoundingMode::Downward => false,
        RoundingMode::Upward => true,
        RoundingMode::TowardZero => x < 0.0,
    };
    if above {
        // x is nonzero and finite: one more toward positive infinity
        if x > 0.0 {
            f64::from_bits(x.to_bits() + 1)
        } else {
            f64::from_bits(x.to_bits() - 1)
        }
    } else {
        x
    }
}

/// The body of `cr_expm1` and `cr_expm1_with`, with the rounding mode `R`.
#[inline(always)]
fn cr_expm1_in<R: Rounding>(x: f64) -> f64 {
    let ix = x.to_bits();
    let aix = ix & (!0u64 >> 1);
    if aix < 0x3fd0000000000000 {
        // |x| < 0.25
        if aix < 0x3ca0000000000000 {
            // |x| < 2^-53
            if aix == 0 {
                return x;
            }
            return tiny::<R>(x);
        }
        let (fh, fl, eps) = small(x);
        return finish::<R>(fh, fl, eps).unwrap_or_else(|| (Paths::<R>::ACCURATE)(x));
    }
    // |x| >= 0.25
    if aix >= 0x40862e42fefa39f0 {
        // |x| >= 0x1.62e42fefa39fp+9
        if aix > 0x7ff0000000000000 {
            // nan
            return x + x;
        }
        if aix == 0x7ff0000000000000 {
            // +/-inf
            return if ix >> 63 != 0 { -1.0 } else { x };
        }
        if ix >> 63 == 0 {
            // x >= 0x1.62e42fefa39fp+9: overflow (the C's volatile z = 0x1p1023; z*z)
            return overflow::<R>(false);
        }
    }
    if ix >= 0xc0425e4f7b2737fa {
        // x <= -0x1.25e4f7b2737fap+5
        return saturated::<R>(x);
    }
    let (fh, fl, eps, ie) = large::<true>(x);
    match finish::<R>(fh, fl, eps) {
        Some(lb) => as_ldexp(lb, ie),
        None => (Paths::<R>::ACCURATE)(x),
    }
}
