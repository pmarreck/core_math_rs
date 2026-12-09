// Correctly rounded 10^x exponential function for binary64 values.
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
// ExNative translated this file into Rust from src/binary64/exp10/exp10.c of CORE-MATH at the pinned revision 4531625f19bbc37c122cb3a6d3084c00db98a70a.
// Source map: `fasttwosum`, `fastsum`, `muldd`, `as_ldexp` and `as_todenormal` are lines 84-88, 90-94, 96-100, 115-130 and 132-150, shared with exp (src/exp/mod.rs: the C's helpers are the same text); `cr_exp10` is lines 310-381, with its fast path up to the rounding test (lines 346-362) in `approximate` and `EPS` its line 360 (`eps`, 2.17e-19); `exp10` is lines 346-366 for 2^-56 < |x| < 307, without an integer. Rounding modes (`exp10_with`): the operations whose result depends on the hardware mode become the helpers of src/rounding.rs: `1.0 + x` (line 342) is `round_sum`; `0x1p1023*2.0` and `0x1.8p-1022*0x1p-55` (lines 322 and 328) are `overflow` and `underflow`; `ub` and `lb` (lines 361-362 and the subnormal branch's) use `round_sum`; every operation of `as_exp10_accurate` (lines 262-308) and its helpers, and `as_exp10_database`'s sum (line 183), is `round_sum`, `round_product` or `round_fma`, so that it rounds as the C does under `fesetround`; the fast path's intermediates stay in round-to-nearest.

//! Correctly rounded 10^x for binary64 values: the fast path.

mod accurate;
mod status;
mod tables;

pub use status::exp10_status;

use crate::exp_family::{as_ldexp, as_todenormal, fasttwosum, muldd};
use crate::rounding::{
    Downward, Nearest, Rounding, RoundingMode, TowardZero, Upward, overflow, round_pair, round_sum,
    underflow,
};
use crate::{b, nearest_i64};
use accurate::{as_exp10_accurate, as_exp10_accurate_with};
use tables::{T0, T1};

/// The correctly rounded 10^`x` (`cr_exp10` of CORE-MATH), rounded to
/// nearest: [`exp10_with`] with [`Nearest`].
///
/// This is `cr_exp10`'s fast path for 2^-56 < |x| < 307 and a `x` whose
/// result is not one of its exact powers of ten, whose results are normal
/// doubles, as a function of its own. Every other argument goes to
/// [`cr_exp10`], the C function as a whole (see `exp` for the reason of the
/// split). Both compute the same bits: the arithmetic is the same
/// `approximate`, and `scale` is `as_ldexp` wherever this function uses it.
pub fn exp10(x: f64) -> f64 {
    exp10_in::<Nearest>(x)
}

/// The correctly rounded 10^`x` in the rounding mode `R`: the result of
/// CORE-MATH's `cr_exp10` run under `fesetround` of that mode, bit for bit,
/// with the mode chosen by the type `R` ([`Nearest`], [`Upward`],
/// [`Downward`] or [`TowardZero`]) and never by the hardware.
///
/// The result is the double that mode rounds the exact 10^`x` to: for
/// [`Upward`] the least double not below it, for [`Downward`] the greatest
/// double not above it, for [`TowardZero`] the one of those that is not
/// farther from zero (10^`x` is positive, so that is [`Downward`]'s).
/// Results that overflow are an infinity or the largest finite double, and
/// results that underflow a zero or the least subnormal, as the mode says;
/// `exp10(+0.0)` and `exp10(-0.0)` are 1 and `exp10(-inf)` is +0 in every
/// mode. 10^`x` is exact for the integers 0 to 22, in every mode.
///
/// [`Upward`]: crate::Upward
/// [`Downward`]: crate::Downward
/// [`TowardZero`]: crate::TowardZero
pub fn exp10_with<R: Rounding>(x: f64) -> f64 {
    // One function for each mode, each a copy of the body with the mode
    // folded in (see `exp_with`).
    match R::MODE {
        RoundingMode::Nearest => exp10(x),
        RoundingMode::Upward => exp10_upward(x),
        RoundingMode::Downward => exp10_downward(x),
        RoundingMode::TowardZero => exp10_toward_zero(x),
    }
}

#[inline(never)]
fn exp10_upward(x: f64) -> f64 {
    exp10_in::<Upward>(x)
}

#[inline(never)]
fn exp10_downward(x: f64) -> f64 {
    exp10_in::<Downward>(x)
}

#[inline(never)]
fn exp10_toward_zero(x: f64) -> f64 {
    exp10_in::<TowardZero>(x)
}

/// The body of `exp10` and of the functions `exp10_with` calls for the other
/// modes, with the mode folded away.
#[inline(always)]
fn exp10_in<R: Rounding>(x: f64) -> f64 {
    let ix = x.to_bits();
    let aix = ix & (!0u64 >> 1);
    // One compare for 0x1.bcb7b1526e50ep-56 < |x| < 307: not the C's tiny,
    // overflow, underflow, special values or subnormal case. Then
    // |S x| < 4.2e6, so -1021 <= ie <= 1020: 2^ie and the result are normal
    // doubles.
    const TINY: u64 = 0x3c7bcb7b1526e50f; // the least |x| above 0x1.bcb7b1526e50ep-56
    const LARGE: u64 = 0x4073300000000000; // 307
    // An argument with 48 low zero bits may be an integer, whose power of
    // ten is exact: the C's own check, left to `cr_exp10`.
    if aix.wrapping_sub(TINY) >= LARGE - TINY || ix << 16 == 0 {
        return (Paths::<R>::CR_EXP10)(x);
    }
    let (fh, fl, ie) = approximate(x);
    // In a directed mode: the rounding test without the error terms of
    // `round_sum`, which settles all but a few inputs in a thousand; the C's
    // own test, which it implies, settles the rest. `fh` is 2^(i/4096) for an
    // integer i in [0, 4096) here (up to the table's last bits), so in [1, 2),
    // where `round_pair` works.
    if R::MODE != RoundingMode::Nearest {
        debug_assert!((1.0..2.0).contains(&fh));
        if let Some(r) = round_pair::<R>(fh, fl, EPS) {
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

/// The error bound of the fast path's rounding test: `eps` of the C, 2.17e-19
/// (a little more than the 2^-62 `round_pair` requires).
const EPS: f64 = b(0x3c1003039c8661a6);

/// The C's `as_ldexp(fh + fl, ie)` for a normal result `lb * 2^ie` and an
/// `ie` for which 2^ie is a normal double (-1021 <= ie <= 1020 here):
/// multiplying by 2^ie gives the same bits as adding `ie` to the exponent
/// field, and stays in the vector register (see `exp`).
#[inline(always)]
fn scale(lb: f64, ie: i64) -> f64 {
    lb * f64::from_bits(((ie + 1023) as u64) << 52)
}

/// The fast path of `cr_exp10` up to its rounding test: `fh + fl`
/// approximates 10^`x` / 2^`ie`.
#[inline(always)]
fn approximate(x: f64) -> (f64, f64, i64) {
    const S: f64 = b(0x40ca934f0979a371);
    let y = S * x;
    let t = crate::round_ties_even(y);
    // The C's `(i64)t`, without the checks of Rust's saturating cast (see `exp`).
    let jt = nearest_i64(y);
    let i1 = (jt & 0x3f) as usize;
    let i0 = ((jt >> 6) & 0x3f) as usize;
    let ie = jt >> 12;
    let t0h = T0[i0][1];
    let t0l = T0[i0][0];
    let t1h = T1[i1][1];
    let t1l = T1[i1][0];
    let (th, tl) = muldd::<Nearest>(t0h, t0l, t1h, t1l);
    const L0: f64 = b(0x3f13441350800000);
    const L1: f64 = b(0x3d1f79fef311f12b);
    let dx = (x - L0 * t) - L1 * t;
    let dx2 = dx * dx;
    // BEGIN GENERATED CH from exp10/exp10.c ch (tools/tables)
    const CH: [f64; 4] = [
        b(0x40026bb1bbb55516),
        b(0x40053524c73cea69),
        b(0x4000470591fd74e1),
        b(0x3ff2bd760a1f32a5),
    ];
    // END GENERATED CH
    let p = (CH[0] + dx * CH[1]) + dx2 * (CH[2] + dx * CH[3]);
    let fh = th;
    let fx = th * dx;
    let fl = tl + fx * p;
    (fh, fl, ie)
}

/// `cr_exp10` of CORE-MATH as a whole, for the arguments `exp10` leaves to it.
#[inline(never)]
fn cr_exp10(x: f64) -> f64 {
    cr_exp10_in::<Nearest>(x)
}

/// `cr_exp10` for the other rounding modes: a function of its own, so that
/// the round-to-nearest one stays as it was.
#[inline(never)]
fn cr_exp10_with<R: Rounding>(x: f64) -> f64 {
    cr_exp10_in::<R>(x)
}

/// The functions the fast path hands over to, for the mode `R` (see `exp`).
struct Paths<R>(core::marker::PhantomData<R>);

impl<R: Rounding> Paths<R> {
    const CR_EXP10: fn(f64) -> f64 = match R::MODE {
        RoundingMode::Nearest => cr_exp10,
        _ => cr_exp10_with::<R>,
    };
    const ACCURATE: fn(f64) -> f64 = match R::MODE {
        RoundingMode::Nearest => as_exp10_accurate,
        _ => as_exp10_accurate_with::<R>,
    };
}

/// The accurate path in the mode `R`.
#[inline(always)]
fn accurate<R: Rounding>(x: f64) -> f64 {
    (Paths::<R>::ACCURATE)(x)
}

/// The body of `cr_exp10` and `cr_exp10_with`, with the rounding mode `R`.
#[inline(always)]
fn cr_exp10_in<R: Rounding>(x: f64) -> f64 {
    let ix = x.to_bits();
    let aix = ix & (!0u64 >> 1);
    if aix > 0x40734413509f79fe {
        // |x| > 0x1.34413509f79fep+8
        if aix > 0x7ff0000000000000 {
            // nan
            return x + x;
        }
        if aix == 0x7ff0000000000000 {
            return if ix >> 63 != 0 { 0.0 } else { x };
        }
        if ix >> 63 == 0 {
            // x > 0x1.34413509f79fep+8: overflow (the C's 0x1p1023 * 2.0)
            return overflow::<R>(false);
        }
        if aix > 0x407439b746e36b52 {
            // x < -0x1.439b746e36b52p+8: underflow (the C's 0x1.8p-1022 * 0x1p-55)
            return underflow::<R>(false);
        }
    }
    // check x integer to avoid a spurious inexact exception
    if ix << 16 == 0 && (aix >> 48) <= 0x4036 {
        let kx = crate::round_ties_even(x);
        if kx == x {
            let k = kx as i64;
            if k >= 0 {
                let mut r = 1.0;
                for _ in 0..k {
                    r *= 10.0;
                }
                return r;
            }
        }
    }
    // avoid spurious underflow: for |x| <= 0x1.bcb7b1526e50ep-56,
    // exp10(x) rounds to 1 to nearest
    if aix <= 0x3c7bcb7b1526e50e {
        return round_sum::<R>(1.0, x);
    }
    let (fh, mut fl, ie) = approximate(x);
    if ix < 0xc0733a7146f72a42 {
        // x > -0x1.33a7146f72a42p+8
        let ub = round_sum::<R>(fh, fl + EPS);
        let lb = round_sum::<R>(fh, fl - EPS);
        if ub != lb {
            return accurate::<R>(x);
        }
        as_ldexp(round_sum::<R>(fh, fl), ie)
    } else {
        // x <= -0x1.33a7146f72a42p+8: exp10(x) < 2^-1022
        let (fh, tl) = fasttwosum::<R>(f64::from_bits(((1 - ie) as u64) << 52), fh);
        fl += tl;
        let lb = round_sum::<R>(fh, fl - EPS);
        let ub = round_sum::<R>(fh, fl + EPS);
        if ub != lb {
            return accurate::<R>(x);
        }
        as_todenormal(round_sum::<R>(fh, fl))
    }
}
