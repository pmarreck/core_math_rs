// Correctly rounded exp2 function for binary64 values.
//
// Copyright (c) 2023-2026 Alexei Sibidanov <sibid@uvic.ca>.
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
// ExNative translated this file into Rust from src/binary64/exp2/exp2.c of CORE-MATH at the pinned revision 4531625f19bbc37c122cb3a6d3084c00db98a70a.
// Source map: `fasttwosum`, `fastsum`, `muldd`, `as_ldexp` and `as_todenormal` are lines 103-113, 115-119, 140-157 and 159-180, shared with exp (src/exp/mod.rs: the C's helpers are the same text); `cr_exp2` is lines 340-404, with its fast path up to the rounding test (lines 360-376) in `approximate` and `EPS` its line 372 (`eps`, 0x1.fdp-63); `exp2` is lines 360-380 for 2^-54 < |x| < 1022 and a non-integer `x`. Rounding modes (`exp2_with`): the operations whose result depends on the hardware mode become the helpers of src/rounding.rs: `1.0 + copysign(0x1p-54, x)` (line 357) is `round_sum`; `0x1p-1022*0x1p-1022` and `0x1p1023*x` (lines 349 and 354) are `underflow` and `overflow`; `ub` and `lb` (lines 375-376 and the subnormal branch's) use `round_sum`; every operation of `as_exp2_accurate` (lines 289-338) and its helpers, and `as_exp2_database`'s sum (line 216), is `round_sum`, `round_product` or `round_fma`, so that it rounds as the C does under `fesetround`; the fast path's intermediates stay in round-to-nearest.

//! Correctly rounded 2^x for binary64 values: the fast path.

mod accurate;
mod status;
mod tables;

pub use status::exp2_status;

use crate::exp_family::{as_ldexp, as_todenormal, fasttwosum, muldd};
use crate::rounding::{
    Downward, Nearest, Rounding, RoundingMode, TowardZero, Upward, overflow, round_pair, round_sum,
    underflow,
};
use crate::{b, nearest_i64};
use accurate::{as_exp2_accurate, as_exp2_accurate_with};
use tables::{T0, T1};

/// The correctly rounded 2^`x` (`cr_exp2` of CORE-MATH), rounded to nearest:
/// [`exp2_with`] with [`Nearest`].
///
/// This is `cr_exp2`'s fast path for 2^-54 < |x| < 1022 and a `x` that is
/// not an integer, whose results are normal doubles, as a function of its
/// own. Every other argument goes to [`cr_exp2`], the C function as a whole
/// (see `exp` for the reason of the split). Both compute the same bits: the
/// arithmetic is the same `approximate`, and `scale` is `as_ldexp` wherever
/// this function uses it.
pub fn exp2(x: f64) -> f64 {
    exp2_in::<Nearest>(x)
}

/// The correctly rounded 2^`x` in the rounding mode `R`: the result of
/// CORE-MATH's `cr_exp2` run under `fesetround` of that mode, bit for bit,
/// with the mode chosen by the type `R` ([`Nearest`], [`Upward`],
/// [`Downward`] or [`TowardZero`]) and never by the hardware.
///
/// The result is the double that mode rounds the exact 2^`x` to: for
/// [`Upward`] the least double not below it, for [`Downward`] the greatest
/// double not above it, for [`TowardZero`] the one of those that is not
/// farther from zero (2^`x` is positive, so that is [`Downward`]'s).
/// Results that overflow are an infinity or the largest finite double, and
/// results that underflow a zero or the least subnormal, as the mode says;
/// `exp2(+0.0)` and `exp2(-0.0)` are 1 and `exp2(-inf)` is +0 in every mode.
/// 2^`x` is exact for an integer `x` from -1074 to 1023, in every mode.
///
/// [`Upward`]: crate::Upward
/// [`Downward`]: crate::Downward
/// [`TowardZero`]: crate::TowardZero
pub fn exp2_with<R: Rounding>(x: f64) -> f64 {
    // One function for each mode, each a copy of the body with the mode
    // folded in (see `exp_with`).
    match R::MODE {
        RoundingMode::Nearest => exp2(x),
        RoundingMode::Upward => exp2_upward(x),
        RoundingMode::Downward => exp2_downward(x),
        RoundingMode::TowardZero => exp2_toward_zero(x),
    }
}

#[inline(never)]
fn exp2_upward(x: f64) -> f64 {
    exp2_in::<Upward>(x)
}

#[inline(never)]
fn exp2_downward(x: f64) -> f64 {
    exp2_in::<Downward>(x)
}

#[inline(never)]
fn exp2_toward_zero(x: f64) -> f64 {
    exp2_in::<TowardZero>(x)
}

/// The body of `exp2` and of the functions `exp2_with` calls for the other
/// modes, with the mode folded away.
#[inline(always)]
fn exp2_in<R: Rounding>(x: f64) -> f64 {
    let aix = x.to_bits() & (!0u64 >> 1);
    // One compare for 0x1p-54 < |x| < 1022: not the C's tiny, overflow,
    // underflow, special values or subnormal case. Then |4096 x| < 4186112,
    // so -1022 <= ie <= 1022: 2^ie is a normal double, and so is the result.
    const TINY: u64 = 0x3c971547652b82ff; // the least |x| above 0x1.71547652b82fep-54
    const LARGE: u64 = 0x408ff00000000000; // 1022
    if aix.wrapping_sub(TINY) >= LARGE - TINY {
        return (Paths::<R>::CR_EXP2)(x);
    }
    let (fh, fl, ie, integral) = approximate(x);
    // The C does not test the rounding of an integer `x` (the result is a power
    // of two, exactly): `z` is 0 and 4096 x is a multiple of 4096. That case
    // is left to `cr_exp2`, which knows the integers.
    if integral {
        return (Paths::<R>::CR_EXP2)(x);
    }
    // In a directed mode: the rounding test without the error terms of
    // `round_sum`, which settles all but a few inputs in a thousand; the C's
    // own test, which it implies, settles the rest. `fh` is 2^(i/4096) for an
    // integer i in [0, 4096) here (up to the table's last bits), so in [1, 2),
    // where `round_pair` works.
    if R::MODE != RoundingMode::Nearest {
        debug_assert!((1.0..2.0).contains(&fh));
        if let Some(r) = round_pair::<R>(fh, fl, PAIR_EPS) {
            return scale(r, ie);
        }
    }
    let ub = round_sum::<R>(fh, fl + EPS);
    let lb = round_sum::<R>(fh, fl - EPS);
    if ub != lb {
        return accurate::<R>(x);
    }
    scale(lb, ie)
}

/// The error bound of the fast path's rounding test: `eps` of the C,
/// 0x1.fdp-63.
const EPS: f64 = b(0x3c0fd00000000000);

/// The error bound handed to `round_pair`, which needs at least 2^-62: a
/// little more than `EPS`. The test then declines a few more inputs than the
/// C's does, and settles none that the C's would not.
const PAIR_EPS: f64 = b(0x3c10000000000000);

/// The C's `as_ldexp(lb, ie)` for a normal result `lb * 2^ie` and an `ie`
/// for which 2^ie is a normal double (-1022 <= ie <= 1022 here): multiplying
/// by 2^ie gives the same bits as adding `ie` to the exponent field, and
/// stays in the vector register (see `exp`).
#[inline(always)]
fn scale(lb: f64, ie: i64) -> f64 {
    lb * f64::from_bits(((ie + 1023) as u64) << 52)
}

/// The fast path of `cr_exp2` up to its rounding test: `fh + fl`
/// approximates 2^`x` / 2^`ie`, and `integral` says that 4096 `x` is a
/// multiple of 4096 (`x` is an integer).
#[inline(always)]
fn approximate(x: f64) -> (f64, f64, i64, bool) {
    let sx = 4096.0 * x;
    let fx = crate::round_ties_even(sx);
    let z = sx - fx;
    let z2 = z * z;
    // The C's `(i64)fx`, without the checks of Rust's saturating cast (see `exp`).
    let k = nearest_i64(sx);
    let i1 = (k & 0x3f) as usize;
    let i0 = ((k >> 6) & 0x3f) as usize;
    let ie = k >> 12;
    let t0h = T0[i0][1];
    let t0l = T0[i0][0];
    let t1h = T1[i1][1];
    let t1l = T1[i1][0];
    let (th, tl) = muldd::<Nearest>(t0h, t0l, t1h, t1l);
    // BEGIN GENERATED C from exp2/exp2.c c (tools/tables)
    const C: [f64; 4] = [
        b(0x3f262e42fefa39ef),
        b(0x3e4ebfbdff82c58f),
        b(0x3d6c6b08d73b3e01),
        b(0x3c83b2ab6fdda001),
    ];
    // END GENERATED C
    let tz = th * z;
    let fh = th;
    let fl = tz * ((C[0] + z * C[1]) + z2 * (C[2] + z * C[3])) + tl;
    (fh, fl, ie, z == 0.0 && k & 0xfff == 0)
}

/// `cr_exp2` of CORE-MATH as a whole, for the arguments `exp2` leaves to it.
#[inline(never)]
fn cr_exp2(x: f64) -> f64 {
    cr_exp2_in::<Nearest>(x)
}

/// `cr_exp2` for the other rounding modes: a function of its own, so that the
/// round-to-nearest one stays as it was.
#[inline(never)]
fn cr_exp2_with<R: Rounding>(x: f64) -> f64 {
    cr_exp2_in::<R>(x)
}

/// The functions the fast path hands over to, for the mode `R` (see `exp`).
struct Paths<R>(core::marker::PhantomData<R>);

impl<R: Rounding> Paths<R> {
    const CR_EXP2: fn(f64) -> f64 = match R::MODE {
        RoundingMode::Nearest => cr_exp2,
        _ => cr_exp2_with::<R>,
    };
    const ACCURATE: fn(f64) -> f64 = match R::MODE {
        RoundingMode::Nearest => as_exp2_accurate,
        _ => as_exp2_accurate_with::<R>,
    };
}

/// The accurate path in the mode `R`.
#[inline(always)]
fn accurate<R: Rounding>(x: f64) -> f64 {
    (Paths::<R>::ACCURATE)(x)
}

/// The body of `cr_exp2` and `cr_exp2_with`, with the rounding mode `R`.
#[inline(always)]
fn cr_exp2_in<R: Rounding>(x: f64) -> f64 {
    let ix = x.to_bits();
    let ax = ix << 1;
    if ax == 0 {
        return 1.0;
    }
    if ax >= 0x8120000000000000 {
        // |x| >= 1024
        if ax > 0xffe0000000000000 {
            // nan
            return x + x;
        }
        if ax == 0xffe0000000000000 {
            // +/-inf
            return if ix >> 63 != 0 { 0.0 } else { x };
        }
        if ix >> 63 != 0 {
            // x <= -1024
            if ix >= 0xc090cc0000000000 {
                // x <= -1075: underflow (the C's 0x1p-1022 * 0x1p-1022)
                return underflow::<R>(false);
            }
        } else {
            // x >= 1024: overflow (the C's 0x1p1023 * x)
            return overflow::<R>(false);
        }
    }
    // for |x| <= 0x1.71547652b82fep-54, 2^x rounds to 1 to nearest
    if ax <= 0x792e2a8eca5705fc {
        return round_sum::<R>(1.0, b(0x3c90000000000000).copysign(x));
    }
    // 2^x is exact where `frac` is 0: x is an integer
    let m = ix << 12;
    let ex = (ax >> 53).wrapping_sub(0x3ff);
    let frac = (ex >> 63) | (m << (ex & 63));
    let (mut fh, mut fl, ie, _) = approximate(x);
    if ix <= 0xc08ff00000000000 {
        // x >= -1022
        if frac != 0 {
            let ub = round_sum::<R>(fh, fl + EPS);
            fh = round_sum::<R>(fh, fl - EPS);
            if ub != fh {
                return accurate::<R>(x);
            }
        }
        as_ldexp(fh, ie)
    } else {
        // subnormal case
        let e;
        (fh, e) = fasttwosum::<R>(f64::from_bits(((1 - ie) as u64) << 52), fh);
        fl += e;
        if frac != 0 {
            let ub = round_sum::<R>(fh, fl + EPS);
            fh = round_sum::<R>(fh, fl - EPS);
            if ub != fh {
                return accurate::<R>(x);
            }
        }
        as_todenormal(fh)
    }
}
