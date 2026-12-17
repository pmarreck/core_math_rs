// Correctly rounded hyperbolic cosine for binary64 values.
//
// Copyright (c) 2023-2025 Alexei Sibidanov <sibid@uvic.ca>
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
// ExNative translated this file into Rust from src/binary64/cosh/cosh.c of CORE-MATH at the pinned revision 4531625f19bbc37c122cb3a6d3084c00db98a70a.
// Source map: `fasttwosum` is cosh.c lines 46-50 (src/exp_family.rs, generic over the rounding mode), `muldd`, `polydd` and `as_exp_accurate` are lines 52-70 and 72-88 (accurate.rs, generic over the rounding mode), and `cosh` is cr_cosh, lines 158-386 (the portable branch of the `#if defined(__x86_64__)` at line 242). The accurate paths are in accurate.rs. Rounding modes (`cosh_with`): the operations whose result depends on the hardware mode become the helpers of src/rounding.rs: `fma(ax, 0x1p-55, 1)` (line 257) is `round_fma`; `0x1p1023 * 2.0` (line 284) is `overflow`; the products of each error bound `e` (lines 271, 308, 337 and 368), the final products `(lb*sp)*2` and `th *= 2; th *= sp` (lines 309 and 318-319) are `round_product`; `lb` and `ub` (lines 271-272, 308-309, 337-339 and 368-370) are the rounding test of src/hyperbolic.rs; every operation of the accurate paths, the sum `rh += rl` (line 381) included, and the recomputation of the table products `th, tl` and `qh, ql` they start from (which the C's fast path rounds in the mode, line 297 and following) is `round_sum`, `round_product` or `round_fma`; the fast paths' intermediates stay in round-to-nearest.

//! Correctly rounded hyperbolic cosine of a binary64 value: the fast path.

mod accurate;
mod accurate_tables;
mod status;
mod tables;

pub use status::cosh_status;

use crate::exp_family::fasttwosum;
use crate::fma::fma;
use crate::hyperbolic::{rounding_test, table_product};
use crate::nan::quieted;
use crate::rounding::{
    Downward, Nearest, Rounding, RoundingMode, TowardZero, Upward, overflow, round_fma,
    round_product, round_sum,
};
use crate::{b, neg_clear_fraction};
use accurate::{as_cosh_database, as_cosh_zero, as_exp_accurate};
use tables::{T0, T1};

/// The correctly rounded hyperbolic cosine of `x` (`cr_cosh` of CORE-MATH),
/// rounded to nearest: [`cosh_with`] with [`Nearest`].
pub fn cosh(x: f64) -> f64 {
    cosh_in::<Nearest>(x)
}

/// The correctly rounded hyperbolic cosine of `x` in the rounding mode `R`:
/// the result of CORE-MATH's `cr_cosh` run under `fesetround` of that mode,
/// bit for bit, with the mode chosen by the type `R` ([`Nearest`], [`Upward`],
/// [`Downward`] or [`TowardZero`]) and never by the hardware.
///
/// The result is the double that mode rounds the exact cosh(`x`) to: for
/// [`Upward`] the least double not below it, for [`Downward`] the greatest
/// double not above it, for [`TowardZero`] the one of those that is not
/// farther from zero. cosh(`x`) is above 1 for every nonzero `x`, so for a
/// tiny `x` the result is 1 or the double after it, as the mode says
/// (`cosh(+-0.0)` is 1). A result that overflows is an infinity or the largest
/// finite double, as the mode says; `cosh(+-inf)` is `+inf`.
///
/// [`Upward`]: crate::Upward
/// [`Downward`]: crate::Downward
/// [`TowardZero`]: crate::TowardZero
pub fn cosh_with<R: Rounding>(x: f64) -> f64 {
    // One function for each mode, each a copy of the body with the mode
    // folded in. `cosh_with` must not hold the body itself: a function it
    // reaches would be exported, called through the symbol table, and no
    // longer the code of `cosh`.
    match R::MODE {
        RoundingMode::Nearest => cosh(x),
        RoundingMode::Upward => cosh_upward(x),
        RoundingMode::Downward => cosh_downward(x),
        RoundingMode::TowardZero => cosh_toward_zero(x),
    }
}

#[inline(never)]
fn cosh_upward(x: f64) -> f64 {
    cosh_in::<Upward>(x)
}

#[inline(never)]
fn cosh_downward(x: f64) -> f64 {
    cosh_in::<Downward>(x)
}

#[inline(never)]
fn cosh_toward_zero(x: f64) -> f64 {
    cosh_in::<TowardZero>(x)
}

/// The body of `cosh` and of the functions `cosh_with` calls for the other
/// modes, with the mode folded away.
#[inline(always)]
fn cosh_in<R: Rounding>(x: f64) -> f64 {
    // The function cosh(x) is approximated by a minimax polynomial
    // cosh(x)~1+x^2*P(x^2) for |x|<0.125. For other arguments the
    // identity cosh(x)=(exp(|x|)+exp(-|x|))/2 is used. For |x|<5 both
    // exp(|x|) and exp(-|x|) are calculated with slightly higher precision than
    // double. For 5<|x|<36.736801, exp(-|x|) is rather small and is
    // calculated with double precision but exp(|x|) is calculated with
    // higher than double precision. For 36.736801<|x|<710.47586
    // exp(-|x|) becomes too small and only exp(|x|) is calculated,
    // yielding an accuracy of 106 bits.
    const S: f64 = b(0x40b71547652b82fe);
    let ax = x.abs();
    let v0 = fma(ax, S, b(0x4198000002000000));
    let jt = v0.to_bits();
    // (the portable branch of the C; the x86 one does the same with SSE)
    // Where t is used, |x| <= 710.5 puts v0 in [2^26, 2^27): its low 26 bits
    // are its fraction (crate::neg_clear_fraction).
    let t = b(0xc198000000000000) - neg_clear_fraction(v0, 26);
    // The first test compares |x| as a double, the later ones its bits as
    // integers, as the C (see "Comparing as doubles" in lib.rs).
    if ax < b(0x3fc0000000000000) {
        // |x| < 0.125
        if ax < b(0x3e50000000000000) {
            // |x| < 0x1p-26: the C's `fma(ax, 0x1p-55, 1)` in the mode
            return round_fma::<R>(ax, b(0x3c80000000000000), 1.0);
        }
        // q(x) = 1 + c0*x^2 + c1*x^4 + c2*x^6 + c3*x^8 + c4*x^10 is a degree-10
        // polynomial approximating cosh(x) on [2^-26, 0.125] such that:
        // |q(x) - cosh(x)| < 2^-67.518 * x^2.
        // This polynomial was generated with the following Sollya command:
        // d = [2^-26,0.125];
        // q=1+x^2*fpminimax((cosh(x)-1)/x^2, [|0,2,4,6,8|], [|53...|], d, absolute);
        // BEGIN GENERATED C from cosh/cosh.c c (tools/tables)
        const C: [f64; 5] = [
            b(0x3fe0000000000000),
            b(0x3fa5555555555554),
            b(0x3f56c16c16c1d0c0),
            b(0x3efa01a0075066b4),
            b(0x3e927faff8dcc1c8),
        ];
        // END GENERATED C
        let x2 = x * x;
        let x4 = x2 * x2;
        let p = x2 * ((C[0] + x2 * C[1]) + x4 * ((C[2] + x2 * C[3]) + x4 * C[4]));
        // fails with e = x2*(0x1.c8p-52), x=0x1.0f0a7d6ea89ep-14 (rndu, no FMA)
        let e = round_product::<R>(x2, b(0x3cc8400000000000));
        if let Some(r) = rounding_test::<R>(1.0, p, e) {
            return r;
        }
        return as_cosh_zero::<R>(x);
    }

    let aix = ax.to_bits();
    // treat large values apart to avoid a spurious invalid exception
    if aix > 0x408633ce8fb9f87d {
        // |x| > 0x1.633ce8fb9f87dp+9
        if aix > 0x7ff0000000000000 {
            return quieted(x); // nan
        }
        if aix == 0x7ff0000000000000 {
            return x.abs(); // inf
        }
        // overflow (the C's 0x1p1023 * 2.0)
        return overflow::<R>(false);
    }

    // now 0.125 <= |x| <= 0x1.633ce8fb9f87dp+9
    // This branch was tested exhaustively with/without FMA by Vincenzo
    // Innocente and Paul Zimmermann.
    let il = ((jt << 14) >> 40) as i64;
    let jl = -il;
    let i1 = (il & 0x3f) as usize;
    let i0 = ((il >> 6) & 0x3f) as usize;
    let ie = il >> 12;
    let j1 = (jl & 0x3f) as usize;
    let j0 = ((jl >> 6) & 0x3f) as usize;
    let je = jl >> 12;
    let mut sp = f64::from_bits(((1022 + ie) as u64) << 52);
    let sm = f64::from_bits(((1022 + je) as u64) << 52);
    let t0h = T0[i0][1];
    let t0l = T0[i0][0];
    let t1h = T1[i1][1];
    let t1l = T1[i1][0];
    let mut th = t0h * t1h;
    let mut tl = t0h * t1l + t1h * t0l + fma(t0h, t1h, -th);
    const L2H: f64 = b(0x3f262e42ff000000);
    const L2L: f64 = b(0x3d0718432a1b0e26);
    let dx = (ax - L2H * t) + L2L * t;
    let dx2 = dx * dx;
    let mx = -dx;
    // BEGIN GENERATED CH from cosh/cosh.c ch (tools/tables)
    const CH: [f64; 4] = [
        b(0x3ff0000000000000),
        b(0x3fe0000000000000),
        b(0x3fc5555555aaaaae),
        b(0x3fa55555551c98c0),
    ];
    // END GENERATED CH
    let pp = dx * ((CH[0] + dx * CH[1]) + dx2 * (CH[2] + dx * CH[3]));
    let mut rh;
    let mut rl;
    if aix > 0x4014000000000000 {
        // |x| > 5
        if aix > 0x40425e4f7b2737fa {
            // |x| >~ 36.736801
            sp = f64::from_bits(((1021 + ie) << 52) as u64);
            rh = th;
            rl = tl + th * pp;
            let e = round_product::<R>(0.12e-18, th);
            let test_large = rounding_test::<R>(rh, rl, e);
            if let Some(lb) = test_large {
                return round_product::<R>(round_product::<R>(lb, sp), 2.0);
            }

            if R::MODE != RoundingMode::Nearest {
                (th, tl) = table_product::<R>(T0[i0], T1[i1]);
            }
            (th, tl) = as_exp_accurate::<R>(ax, t, th, tl);
            (th, tl) = fasttwosum::<R>(th, tl);
            let ul = tl.to_bits();
            let ml = ul.wrapping_add(8) & (!0u64 >> 12);
            th = round_sum::<R>(th, tl);
            th = round_product::<R>(th, 2.0);
            th = round_product::<R>(th, sp);
            // if the exponent difference between eh and el is larger than 103,
            // or if the last bits from ml are <= 8 in absolute value,
            // call the accurate path
            // when ml<=16 is false, we never have eh-el>103
            if ml <= 16 {
                return as_cosh_database::<R>(x, th);
            }
            return th;
        }
        let q0h = T0[j0][1];
        let q1h = T1[j1][1];
        let mut qh = q0h * q1h;
        th *= sp;
        tl *= sp;
        qh *= sm;
        let pm = mx * ((CH[0] + mx * CH[1]) + dx2 * (CH[2] + mx * CH[3]));
        let em = qh + qh * pm;
        rh = th;
        rl = (tl + em) + th * pp;

        let e = round_product::<R>(b(0x3c02020000000000), rh);
        let test_middle = rounding_test::<R>(rh, rl, e);
        // fails with e = 0x1.afbp-64*rh and x=0x1.4173941572a71p+2 (rndz)
        if let Some(lb) = test_middle {
            return lb;
        }

        if R::MODE != RoundingMode::Nearest {
            (th, tl) = table_product::<R>(T0[i0], T1[i1]);
            (th, tl) = (th * sp, tl * sp);
        }
        (th, tl) = as_exp_accurate::<R>(ax, t, th, tl);
        if aix > 0x403f666666666666 {
            // |x| > 0x1.f666666666666p+4
            if R::MODE != RoundingMode::Nearest {
                qh = round_product::<R>(q0h, q1h) * sm;
            }
            rh = round_sum::<R>(th, qh);
            rl = round_sum::<R>(round_sum::<R>(round_sum::<R>(th, -rh), qh), tl);
        } else {
            let (mut qh, mut ql) = table_product::<R>(T0[j0], T1[j1]);
            qh *= sm;
            ql *= sm;
            (qh, ql) = as_exp_accurate::<R>(-ax, -t, qh, ql);
            rh = round_sum::<R>(th, qh);
            rl = round_sum::<R>(
                round_sum::<R>(round_sum::<R>(round_sum::<R>(th, -rh), qh), ql),
                tl,
            );
        }
    } else {
        // |x| <= 5
        let q0h = T0[j0][1];
        let q0l = T0[j0][0];
        let q1h = T1[j1][1];
        let q1l = T1[j1][0];
        let mut qh = q0h * q1h;
        let mut ql = q0h * q1l + q1h * q0l + fma(q0h, q1h, -qh);
        th *= sp;
        tl *= sp;
        qh *= sm;
        ql *= sm;
        let pm = mx * ((CH[0] + mx * CH[1]) + dx2 * (CH[2] + mx * CH[3]));
        let fph = th;
        let fpl = tl + th * pp;
        let fmh = qh;
        let fml = ql + qh * pm;

        rh = fph + fmh;
        rl = ((fph - rh) + fmh) + fml + fpl;
        let e = round_product::<R>(b(0x3c1c0a0000000000), rh);
        let test_small = rounding_test::<R>(rh, rl, e);
        // fails with e = 0x1.855p-64*rh and x=0x1.dbf464fbc8795p+0 (rndz, no fma)
        if let Some(lb) = test_small {
            return lb;
        }
        if R::MODE != RoundingMode::Nearest {
            (th, tl) = table_product::<R>(T0[i0], T1[i1]);
            (th, tl) = (th * sp, tl * sp);
            (qh, ql) = table_product::<R>(T0[j0], T1[j1]);
            (qh, ql) = (qh * sm, ql * sm);
        }
        (th, tl) = as_exp_accurate::<R>(ax, t, th, tl);
        (qh, ql) = as_exp_accurate::<R>(-ax, -t, qh, ql);
        rh = round_sum::<R>(th, qh);
        rl = round_sum::<R>(
            round_sum::<R>(round_sum::<R>(round_sum::<R>(th, -rh), qh), ql),
            tl,
        );
    }
    (rh, rl) = fasttwosum::<R>(rh, rl);
    let ul = rl.to_bits();
    let ml = ul.wrapping_add(8) & (!0u64 >> 12);
    rh = round_sum::<R>(rh, rl);
    // when ml<=16 is false, we never have eh-el>103
    if ml <= 16 {
        return as_cosh_database::<R>(x, rh);
    }
    rh
}

#[cfg(test)]
mod tests;
