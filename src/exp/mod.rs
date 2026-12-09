// Correctly rounded exponential function for binary64 values.
//
// Copyright (c) 2022-2026 Alexei Sibidanov <sibid@uvic.ca>.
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
// ExNative translated this file into Rust from src/binary64/exp/exp.c of CORE-MATH at the pinned revision 4531625f19bbc37c122cb3a6d3084c00db98a70a.
// Source map: `fasttwosum` is exp.c lines 84-88; `fastsum` is lines 90-94; `muldd` is lines 96-100; `fastfma_dw` is `FastFMA_DW`, lines 125-139; `opolydd` is lines 141-148; `as_ldexp` is lines 150-165 (the portable branch); `as_todenormal` is lines 168-187; `cr_exp` is cr_exp, lines 360-426, with its fast path up to the rounding test (lines 389-406) in `approximate` and `EPS` its line 407; `exp` is lines 389-406 and the normal branch, lines 421-423, for 0x1p-54 < |x| < 708, with `scale` in place of `as_ldexp` there. Rounding modes (`exp_with`): the operations whose result depends on the hardware mode become the helpers of src/rounding.rs: `1.0 + x` (line 365) is `round_sum`; `z*z` at lines 379 and 386 is `overflow` and `underflow`; `ub` and `lb` (lines 417-422, and the subnormal branch's) use `round_sum`; every operation of `as_exp_accurate` (lines 314-358), its helpers and `as_exp_database`'s sum (line 230) is `round_sum`, `round_product` or `round_fma`, so that it rounds as the C does under `fesetround`; the fast path's intermediates stay in round-to-nearest.

//! Correctly rounded exponential function for binary64 values: the fast path.

mod accurate;
mod status;
mod tables;

pub use status::exp_status;

use crate::b;
use crate::fma::fma;
use crate::rounding::{
    Downward, Nearest, Rounding, RoundingMode, TowardZero, Upward, overflow, round_fma, round_pair,
    round_product, round_sum, underflow,
};
use accurate::{as_exp_accurate, as_exp_accurate_with};
use tables::{T0, T1};

/// `fasttwosum` of CORE-MATH: the sum and its rounding error, for |x| >= |y|.
///
/// Every operation rounds in the mode `R`, as the C's do under `fesetround`:
/// the sum, the difference `s - x` and the error `y - z`. For |x| >= |y| and
/// most other arguments of the C's calls the last two are exact; where they
/// are not, they are what the C computes in that mode.
pub(super) fn fasttwosum<R: Rounding>(x: f64, y: f64) -> (f64, f64) {
    let s = round_sum::<R>(x, y);
    let z = round_sum::<R>(s, -x);
    (s, round_sum::<R>(y, -z))
}

/// `fastsum` of CORE-MATH: the sum of two double-doubles.
pub(super) fn fastsum<R: Rounding>(xh: f64, xl: f64, yh: f64, yl: f64) -> (f64, f64) {
    let (sh, sl) = fasttwosum::<R>(xh, yh);
    (sh, round_sum::<R>(round_sum::<R>(xl, yl), sl))
}

/// `muldd` of CORE-MATH: the product of two double-doubles.
///
/// The fused multiply-add of `ch`, `xh` and `-ahhh` is the error of the product `ahhh`, rounded in the
/// mode, so it is exact in every mode and is the same fused multiply-add.
pub(super) fn muldd<R: Rounding>(xh: f64, xl: f64, ch: f64, cl: f64) -> (f64, f64) {
    let ahhh = round_product::<R>(ch, xh);
    let cross = round_sum::<R>(round_product::<R>(ch, xl), round_product::<R>(cl, xh));
    (ahhh, round_sum::<R>(cross, fma(ch, xh, -ahhh)))
}

/// `FastFMA_DW` of CORE-MATH, Algorithm 4 of "Extended-Precision FMA under
/// Parameterized Double-Word Overlap: Tight Error Bounds and Examples" by
/// Jeannerod, Joldes, Louvet and Muller (Arith 2026).
///
/// As in the C, `ah * bl + f` and `al * bh + g` are a multiplication and a
/// separate addition (the C replaced the original algorithm's two FMAs by
/// them), not fused.
pub(super) fn fastfma_dw<R: Rounding>(
    ah: f64,
    al: f64,
    bh: f64,
    bl: f64,
    ch: f64,
    cl: f64,
) -> (f64, f64) {
    let dh = round_fma::<R>(ah, bh, ch);
    let t = round_sum::<R>(ch, -dh);
    let e = round_fma::<R>(ah, bh, t);
    let f = round_sum::<R>(e, cl);
    let g = round_sum::<R>(round_product::<R>(ah, bl), f);
    (dh, round_sum::<R>(round_product::<R>(al, bh), g))
}

/// `opolydd` of CORE-MATH: a double-double polynomial in a double-double
/// argument.
pub(super) fn opolydd<R: Rounding>(xh: f64, xl: f64, c: &[[f64; 2]]) -> (f64, f64) {
    let mut i = c.len() - 1;
    let mut ch = c[i][0];
    let mut cl = c[i][1];
    while i > 0 {
        i -= 1;
        (ch, cl) = fastfma_dw::<R>(xh, xl, ch, cl, c[i][0], c[i][1]);
    }
    (ch, cl)
}

/// `as_ldexp` of CORE-MATH: `x` times 2^`i` by adding `i` to the exponent
/// field, without the checks `ldexp` makes.
#[inline(always)]
pub(super) fn as_ldexp(x: f64, i: i64) -> f64 {
    f64::from_bits(x.to_bits().wrapping_add((i as u64) << 52))
}

/// `as_todenormal` of CORE-MATH: sets the exponent of a binary64 number to 0
/// (subnormal range) and clears its sign.
pub(super) fn as_todenormal(x: f64) -> f64 {
    f64::from_bits(x.to_bits() & (!0u64 >> 12))
}

/// The correctly rounded exponential of `x` (`cr_exp` of CORE-MATH), rounded to
/// nearest: [`exp_with`] with [`Nearest`].
///
/// This is `cr_exp`'s fast path for 0x1p-54 < |x| < 708, whose results are
/// normal doubles, as a function of its own. Every other argument goes to
/// [`cr_exp`], the C function as a whole. The split keeps the integer operations of those cases out of this
/// function: LLVM otherwise merges the results of all of them in a general
/// register and moves every result, the common one included, there and back,
/// about six cycles on the critical path that the C does not pay. Both
/// compute the same bits: the arithmetic is the same `approximate`, and
/// `scale` is `as_ldexp` wherever this function uses it.
pub fn exp(x: f64) -> f64 {
    exp_in::<Nearest>(x)
}

/// The correctly rounded exponential of `x` in the rounding mode `R`: the
/// result of CORE-MATH's `cr_exp` run under `fesetround` of that mode, bit
/// for bit, with the mode chosen by the type `R` ([`Nearest`], [`Upward`],
/// [`Downward`] or [`TowardZero`](crate::TowardZero)) and never by the
/// hardware.
///
/// The result is the double that mode rounds the exact exp(`x`) to: for
/// [`Upward`] the least double not below it, for [`Downward`] the greatest
/// double not above it, for [`TowardZero`](crate::TowardZero) the one of those
/// that is not farther from zero. Results that overflow are an infinity or the
/// largest finite double, and results that underflow a zero or the least
/// subnormal, as the mode says; `exp(+0.0)` and `exp(-0.0)` are 1 and
/// `exp(-inf)` is +0 in every mode.
///
/// [`Upward`]: crate::Upward
/// [`Downward`]: crate::Downward
pub fn exp_with<R: Rounding>(x: f64) -> f64 {
    // One function for each mode, each a copy of the body with the mode
    // folded in. `exp_with` must not hold the body itself: a function it
    // reaches would be exported, called through the symbol table, and no
    // longer the code of `exp`.
    match R::MODE {
        RoundingMode::Nearest => exp(x),
        RoundingMode::Upward => exp_upward(x),
        RoundingMode::Downward => exp_downward(x),
        RoundingMode::TowardZero => exp_toward_zero(x),
    }
}

#[inline(never)]
fn exp_upward(x: f64) -> f64 {
    exp_in::<Upward>(x)
}

#[inline(never)]
fn exp_downward(x: f64) -> f64 {
    exp_in::<Downward>(x)
}

#[inline(never)]
fn exp_toward_zero(x: f64) -> f64 {
    exp_in::<TowardZero>(x)
}

/// The body of `exp` and of the functions `exp_with` calls for the other
/// modes, with the mode folded away.
#[inline(always)]
fn exp_in<R: Rounding>(x: f64) -> f64 {
    let aix = x.to_bits() & (!0u64 >> 1);
    // One compare for 0x1p-54 < |x| < 708: not the C's 1 + x, overflow,
    // underflow, special values or subnormal case. Then |x*S| < 4184025, so
    // -1022 <= ie <= 1021: 2^ie and the result are normal doubles.
    const TINY: u64 = 0x3c90000000000001; // the least |x| above 0x1p-54
    const LARGE: u64 = 0x4086200000000000; // 708
    if aix.wrapping_sub(TINY) >= LARGE - TINY {
        return (Paths::<R>::CR_EXP)(x);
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

/// The error bound of the fast path's rounding test.
const EPS: f64 = b(0x3c12700000000000);

/// The C's `as_ldexp(lb, ie)` for a normal result `lb * 2^ie` and an `ie`
/// for which 2^ie is a normal double (-1022 <= ie <= 1021 here): multiplying by
/// 2^ie gives the same bits as adding `ie` to the exponent field, and stays
/// in the vector register, where GCC adds in place (`vpaddq`) and LLVM would
/// move `lb` to a general register and back.
#[inline(always)]
fn scale(lb: f64, ie: i64) -> f64 {
    lb * f64::from_bits(((ie + 1023) as u64) << 52)
}

/// The fast path of `cr_exp` up to its rounding test: `fh + fl` approximates
/// exp(x) / 2^ie.
#[inline(always)]
fn approximate(x: f64) -> (f64, f64, i64) {
    const S: f64 = b(0x40b71547652b82fe);
    let y = x * S;
    let t = crate::round_ties_even(y);
    // The C's `(i64)t`, for the integral |t| < 2^23 here, without the checks
    // of Rust's saturating cast (two compares and two conditional moves on the
    // critical path): adding 1.5*2^52 rounds y to the nearest integer, ties to
    // even, like round_ties_even, and leaves it in the low bits of the sum.
    let jt = (y + b(0x4338000000000000))
        .to_bits()
        .wrapping_sub(0x4338000000000000) as i64;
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
    // Cody-Waite argument reduction: since |x| < 745, we have |t| < 2^23,
    // thus since l2h is exactly representable on 29 bits, l2h*t is exact.
    let dx = (x - L2H * t) + L2L * t;
    let dx2 = dx * dx;
    // |dx| < log(2)/2^13 (experimentally)
    // 1 + x*(c0 + c1*x + ... + c3*x^3) is a degree-4 approximation of exp(x)
    // on [-log(2)/2^13,log(2)/2^13] with absolute error bounded by 2^-76.173
    // according to Sollya
    // BEGIN GENERATED CH from exp/exp.c ch (tools/tables)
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
    let fl = tl + tx * p;
    (fh, fl, ie)
}

/// `cr_exp` of CORE-MATH as a whole, for the arguments `exp` leaves to it.
#[inline(never)]
fn cr_exp(x: f64) -> f64 {
    cr_exp_in::<Nearest>(x)
}

/// `cr_exp` for the other rounding modes: a function of its own, so that the
/// round-to-nearest one stays as it was.
#[inline(never)]
fn cr_exp_with<R: Rounding>(x: f64) -> f64 {
    cr_exp_in::<R>(x)
}

/// The functions the fast path hands over to, for the mode `R`: those of
/// round-to-nearest (`cr_exp`, `as_exp_accurate`) or the generic ones of the
/// other modes. They are constants, chosen when the mode is known, so that
/// the generic copy for `Nearest`, which would be identical to `cr_exp` and
/// merged with it (a call through the symbol table instead of a direct one),
/// is never made.
struct Paths<R>(core::marker::PhantomData<R>);

impl<R: Rounding> Paths<R> {
    const CR_EXP: fn(f64) -> f64 = match R::MODE {
        RoundingMode::Nearest => cr_exp,
        _ => cr_exp_with::<R>,
    };
    const ACCURATE: fn(f64) -> f64 = match R::MODE {
        RoundingMode::Nearest => as_exp_accurate,
        _ => as_exp_accurate_with::<R>,
    };
}

/// The accurate path in the mode `R`.
#[inline(always)]
fn accurate<R: Rounding>(x: f64) -> f64 {
    (Paths::<R>::ACCURATE)(x)
}

/// The body of `cr_exp` and `cr_exp_with`, with the rounding mode `R`.
#[inline(always)]
fn cr_exp_in<R: Rounding>(x: f64) -> f64 {
    let mut ix = x.to_bits();
    let aix = ix & (!0u64 >> 1);
    // exp(x) rounds to 1 to nearest for |x| <= 0x1p-54
    if aix <= 0x3c90000000000000 {
        return round_sum::<R>(1.0, x);
    }
    if aix >= 0x40862e42fefa39f0 {
        // |x| >= 0x1.62e42fefa39fp+9
        if aix > 0x7ff0000000000000 {
            // nan
            return x + x;
        }
        if aix == 0x7ff0000000000000 {
            // |x| = inf
            if ix >> 63 != 0 {
                // x = -inf
                return 0.0;
            }
            // x = inf
            return x;
        }
        if ix >> 63 == 0 {
            // x >= 0x1.62e42fefa39fp+9: overflow (the C's 0x1p1023 * 0x1p1023)
            return overflow::<R>(false);
        }
        if aix >= 0x40874910d52d3052 {
            // x <= -0x1.74910d52d3052p+9: underflow (the C's 0x1p-1022 * 0x1p-1022)
            return underflow::<R>(false);
        }
    }
    let (mut fh, mut fl, ie) = approximate(x);
    if ix > 0xc086232bdd7abcd2 {
        // subnormal case: x < -0x1.6232bdd7abcd2p+9
        ix = ((1 - ie) as u64) << 52;
        let e;
        (fh, e) = fasttwosum::<R>(f64::from_bits(ix), fh);
        fl += e;
        let ub = round_sum::<R>(fh, fl + EPS);
        let lb = round_sum::<R>(fh, fl - EPS);
        if ub != lb {
            return accurate::<R>(x);
        }
        fh = as_todenormal(lb);
    } else {
        let ub = round_sum::<R>(fh, fl + EPS);
        let lb = round_sum::<R>(fh, fl - EPS);
        if ub != lb {
            return accurate::<R>(x);
        }
        fh = as_ldexp(lb, ie);
    }
    fh
}
