// Correctly rounded hyperbolic tangent function for binary64 values.
//
// Copyright (c) 2023-2026 Alexei Sibidanov, Cyprien Peignier, Paul Zimmermann
//
// Alexei Sibidanov designed the original algorithm, while Cyprien Peignier and
// Paul Zimmermann extended the fma formula for |x0| <= 0x1.d12ed0af1a27fp-27,
// and improved the minimax polynomial for x0 <= |x| < 0.25.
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
// ExNative translated this file into Rust from src/binary64/tanh/tanh.c of CORE-MATH at the pinned revision 4531625f19bbc37c122cb3a6d3084c00db98a70a.
// Source map: `fasttwosum` is tanh.c lines 51-55 (src/exp_family.rs), `fasttwosub` lines 57-61, `muldd_acc` lines 63-67, `mulddd_acc` lines 69-75 and `polydd` lines 77-92 (accurate.rs, generic over the rounding mode), and `tanh` is cr_tanh, lines 179-390 (the portable branch of the `#if defined(__x86_64__)` at line 268). The accurate paths are in accurate.rs. Rounding modes (`tanh_with`): the operations whose result depends on the hardware mode become the helpers of src/rounding.rs: `f - df` (line 265) is `round_sum`; `fma(x, -0x1p-55, x)` (line 291) is `round_fma`; the products of each error bound `e` (lines 319, 346 and 364) are `round_product`; `lb` and `ub` (lines 319-320 and 346-351) are the rounding test of src/hyperbolic.rs and those of lines 364-369 (`one - (rh + e)`, `one - (rh - e)`) are two nested `round_sum` each; every operation of the accurate paths (lines 376-390), their divisions (`1/qh`, line 379) and the recomputation of the table product `th, tl` they start from (which the C's fast path rounds in the mode, lines 284 and 369 and following) is `round_sum`, `round_product`, `round_fma` or `round_quotient`; the fast paths' intermediates, their divisions included, stay in round-to-nearest.

//! Correctly rounded hyperbolic tangent of a binary64 value: the fast path.

mod accurate;
mod accurate_tables;
mod status;
mod tables;

pub use status::tanh_status;

use crate::exp_family::fasttwosum;
use crate::fma::fma;
use crate::hyperbolic::{rounding_test, table_product};
use crate::nan::quieted;
use crate::rounding::{
    Downward, Nearest, Rounding, RoundingMode, TowardZero, Upward, round_fma, round_product,
    round_sum,
};
use crate::{b, neg_clear_fraction};
use accurate::{
    as_exp_accurate, as_tanh_database, as_tanh_zero, fasttwosub, muldd_acc, round_quotient,
};
use tables::{T0, T1};

/// The correctly rounded hyperbolic tangent of `x` (`cr_tanh` of CORE-MATH),
/// rounded to nearest: [`tanh_with`] with [`Nearest`].
pub fn tanh(x: f64) -> f64 {
    tanh_in::<Nearest>(x)
}

/// The correctly rounded hyperbolic tangent of `x` in the rounding mode `R`:
/// the result of CORE-MATH's `cr_tanh` run under `fesetround` of that mode,
/// bit for bit, with the mode chosen by the type `R` ([`Nearest`], [`Upward`],
/// [`Downward`] or [`TowardZero`]) and never by the hardware.
///
/// The result is the double that mode rounds the exact tanh(`x`) to: for
/// [`Upward`] the least double not below it, for [`Downward`] the greatest
/// double not above it, for [`TowardZero`] the one of those that is not
/// farther from zero. tanh(`x`) is smaller than `x` in magnitude, so for a
/// tiny `x` the result is `x` or the double next to it toward zero, as the
/// mode says (`tanh(+-0.0)` is the zero itself), and for a large `|x|` it is
/// +-1 or the double next to it toward zero (below 1 in magnitude, never
/// above), as the mode says; `tanh(+-inf)` is `+-1`.
///
/// [`Upward`]: crate::Upward
/// [`Downward`]: crate::Downward
/// [`TowardZero`]: crate::TowardZero
pub fn tanh_with<R: Rounding>(x: f64) -> f64 {
    // One function for each mode, each a copy of the body with the mode
    // folded in. `tanh_with` must not hold the body itself: a function it
    // reaches would be exported, called through the symbol table, and no
    // longer the code of `tanh`.
    match R::MODE {
        RoundingMode::Nearest => tanh(x),
        RoundingMode::Upward => tanh_upward(x),
        RoundingMode::Downward => tanh_downward(x),
        RoundingMode::TowardZero => tanh_toward_zero(x),
    }
}

#[inline(never)]
fn tanh_upward(x: f64) -> f64 {
    tanh_in::<Upward>(x)
}

#[inline(never)]
fn tanh_downward(x: f64) -> f64 {
    tanh_in::<Downward>(x)
}

#[inline(never)]
fn tanh_toward_zero(x: f64) -> f64 {
    tanh_in::<TowardZero>(x)
}

/// The body of `tanh` and of the functions `tanh_with` calls for the other
/// modes, with the mode folded away.
#[inline(always)]
fn tanh_in<R: Rounding>(x: f64) -> f64 {
    // The function tanh(x) is approximated by minimax polynomial for
    // |x|<0.25.  For other values we use this identity tanh(|x|) = 1 -
    // 2*exp(-2*|x|)/(1 + exp(-2*|x|)).  For large |x|>3.683 the term
    // 2*exp(-2*|x|)/(1 + exp(-2*|x|)) becomes small and we can use less
    // precise formula for exponential.
    let ax = x.abs();
    // for |x| >= 0x1.30fc1931f09cap+4, tanh(x) rounds to +1 or -1 to nearest,
    // this avoid a spurious overflow in the computation of v0 below
    // The first test compares |x| as a double (see "Comparing as doubles" in
    // lib.rs), so a NaN fails it (the C's integer test passes it).
    #[allow(clippy::neg_cmp_op_on_partial_ord)]
    if !(ax < b(0x40330fc1931f09ca)) {
        if ax.is_nan() {
            return quieted(x); // nan
        }
        let f = 1.0f64.copysign(x);
        if ax == f64::INFINITY {
            return f;
        }
        // The C's `f - df` in the mode: 1 - 2^-55 (rounded up to 1 to
        // nearest) or the double below 1 in the directed modes that round
        // toward zero or the other way.
        let df = f64::copysign(b(0x3c80000000000000), x);
        if R::MODE == RoundingMode::Nearest {
            return f - df;
        }
        return round_sum::<R>(f, -df);
    }
    let aix = ax.to_bits();
    const S: f64 = -b(0x40c71547652b82fe);
    let v0 = fma(ax, S, b(0x4188000004000000));
    let jt = v0.to_bits();
    // (the portable branch of the C; the x86 one does the same with SSE)
    // Where t is used, |x| < 19.1 puts v0 in [2^25, 2^26): its low 27 bits
    // are its fraction (neg_clear_fraction).
    let t = b(0xc188000000000000) - neg_clear_fraction(v0, 27);
    let i1 = ((jt >> 27) & 0x3f) as usize;
    let i0 = ((jt >> 33) & 0x3f) as usize;
    let ie = ((jt << 13) as i64) >> 52;
    let sp = f64::from_bits(((1023 + ie) as u64) << 52);
    // BEGIN GENERATED CH from tanh/tanh.c ch (tools/tables)
    const CH: [f64; 4] = [
        b(0x4000000000000000),
        b(0x4000000000000000),
        b(0x3ff55555557e54ff),
        b(0x3fe55555553a12f4),
    ];
    // END GENERATED CH
    let t0h = T0[i0][1];
    let t1h = T1[i1][1];
    let mut th = t0h * t1h;
    let mut tl;
    if aix < 0x400d76c8b4395810 {
        // |x| ~< 3.683
        if aix < 0x3fd0000000000000 {
            // |x| < 0x1p-2
            if aix <= 0x3e4d12ed0af1a27f {
                // |x| <= 0x1.d12ed0af1a27fp-27
                if aix == 0 {
                    return x;
                }
                // We have underflow when 0 < |x| < 2^-1022 or when |x| = 2^-1022
                // and rounding towards zero. The result is the C's
                // `fma(x, -0x1p-55, x)` in the mode.
                return round_fma::<R>(x, -b(0x3c80000000000000), x);
            } // endif |x| <= 0x1.d12ed0af1a27fp-27
            // BEGIN GENERATED C from tanh/tanh.c c (tools/tables)
            const C: [f64; 8] = [
                b(0xbfd5555555555555),
                b(0x3fc1111111110f33),
                b(0xbfaba1ba1b9b8ea6),
                b(0x3f9664f4838e0a43),
                b(0xbf8226e17d1bc09b),
                b(0x3f6d6c64dfba2565),
                b(0xbf57bdd094d327af),
                b(0x3f41535ad0c31d0e),
            ];
            // END GENERATED C
            let x2 = x * x;
            let x3 = x2 * x;
            let x4 = x2 * x2;
            let x8 = x4 * x4;
            let p1 = (C[4] + x2 * C[5]) + x4 * (C[6] + x2 * C[7]);
            let mut p0 = (C[0] + x2 * C[1]) + x4 * (C[2] + x2 * C[3]);
            p0 += x8 * p1;
            p0 *= x3;
            let (rh, rl) = fasttwosum::<Nearest>(x, p0);
            // The branch 0x1.d12ed0af1a27fp-27 <= x < 0x1p-26 was checked
            // exhaustively (with and without fma contraction) with revision 1820535,
            // with the error bound e = x3*0x1.4dp-52.
            // It fails with 0x1.4cp-52 and x=0x1.27a0e7f47f0fap-4 (rndz, no fma
            // contraction).
            // The interval [0x1p-3, 0x1.00cp-3] was
            // checked exhaustively with rndz and without fma contraction,
            // with error bound e = x3*0x1.80p-52: no failure.
            // The interval [0x1.015891c9eaef8p-3, 0x1.019891c9eaef8p-3] was
            // checked exhaustively with rndz and without fma contraction,
            // with error bound e = x3*0x1.80p-52: no failure.
            let e = round_product::<R>(x3, b(0x3cbc000000000000));
            if let Some(r) = rounding_test::<R>(rh, rl, e) {
                return r;
            }
            return as_tanh_zero::<R>(x);
        } // endif |x| < 0x1p-2

        let t0l = T0[i0][0];
        let t1l = T1[i1][0];
        tl = t0h * t1l + t1h * t0l + fma(t0h, t1h, -th);
        th *= sp;
        tl *= sp;
        const L2H: f64 = -b(0x3f162e42ff000000);
        const L2L: f64 = -b(0x3cf718432a1b0e26);
        let dx = (L2H * t - ax) - L2L * t;
        let dx2 = dx * dx;
        let p = dx * ((CH[0] + dx * CH[1]) + dx2 * (CH[2] + dx * CH[3]));
        let mut rh = th;
        let mut rl = tl + rh * p;
        (rh, rl) = fasttwosum::<Nearest>(rh, rl);

        let mut ph = rh;
        let mut pl = rl;
        let mut qh = rh;
        let mut ql = rl;
        let qd;
        (qh, qd) = fasttwosum::<Nearest>(1.0, qh);
        ql += qd;

        let rqh = 1.0 / qh;
        let rql = (ql * rqh + fma(rqh, qh, -1.0)) * -rqh;
        (ph, pl) = muldd_acc::<Nearest>(ph, pl, rqh, rql);

        // This branch was tested exhaustively with/without fma contraction.
        // During this search, a failure was found with the original error
        // bound (e = rh*0x1p-62) and x=+/-0x1.a0112a16e9318p+1 (rndu, no fma
        // contraction). Another failure was found with x=+/-0x1.a0bd10af4ac2bp+1
        // and e = rh*0x1.0cp-62 (rndu, no fma contraction).
        let e = round_product::<R>(rh, b(0x3c10d00000000000));
        (rh, rl) = fasttwosub::<Nearest>(0.5, ph);
        rl -= pl;
        rh *= 2.0f64.copysign(x);
        rl *= 2.0f64.copysign(x);
        let test_middle = rounding_test::<R>(rh, rl, e);
        if let Some(lb) = test_middle {
            return lb;
        }
    } else {
        // 3.683 ~< x < 0x1.30fc1931f09cap+4
        const L2: f64 = -b(0x3f162e42fefa39ef);
        let dx = fma(L2, t, -ax);
        let dx2 = dx * dx;
        let p = dx * ((CH[0] + dx * CH[1]) + dx2 * (CH[2] + dx * CH[3]));
        let mut rh = th * sp;
        rh += (p + ((2.0 * b(0x3c83000000000000)) * ax)) * rh;
        // This branch was tested exhaustively with/without fma contraction.
        // During this search, the largest 9-bit value of e for which it fails was
        // found to be e = rh*0x1.fap-50 with x=0x1.09cc2de69e78cp+2
        // (rndu, with/without fma contraction). Thus the bound below can be
        // reduced to rh*0x1.fbp-50.
        let e = round_product::<R>(rh, b(0x3ce1000000000000));
        rh = (2.0 * rh) / (1.0 + rh);
        let one = 1.0f64.copysign(x);
        rh = rh.copysign(x);
        // The C's `one - (rh + e)` and `one - (rh - e)`, each operation
        // rounded in the mode: the form of the rounding test is not that of
        // `rounding_test`, so each result is computed as the C does.
        let lb = round_sum::<R>(one, -round_sum::<R>(rh, e));
        let ub = round_sum::<R>(one, -round_sum::<R>(rh, -e));
        if lb == ub {
            return lb;
        }

        let t0l = T0[i0][0];
        let t1l = T1[i1][0];
        tl = t0h * t1l + t1h * t0l + fma(t0h, t1h, -th);
        th *= sp;
        tl *= sp;
    }
    if R::MODE != RoundingMode::Nearest {
        // The accurate path starts from the table product the C's fast path
        // rounded in the mode.
        (th, tl) = table_product::<R>(T0[i0], T1[i1]);
        (th, tl) = (th * sp, tl * sp);
    }
    let (mut rh, mut rl) = as_exp_accurate::<R>(-2.0 * ax, t, th, tl);
    let (mut qh, qd) = fasttwosum::<R>(1.0, rh);
    let mut ql = round_sum::<R>(rl, qd);
    (qh, ql) = fasttwosum::<R>(qh, ql);
    let rqh = round_quotient::<R>(1.0, qh);
    let rql = round_product::<R>(
        round_sum::<R>(round_product::<R>(ql, rqh), round_fma::<R>(rqh, qh, -1.0)),
        -rqh,
    );
    let (ph, pl) = muldd_acc::<R>(rh, rl, rqh, rql);
    (rh, rl) = fasttwosub::<R>(0.5, ph);
    rl = round_sum::<R>(rl, -pl);
    (rh, rl) = fasttwosum::<R>(rh, rl);
    let res = round_sum::<R>(2.0f64.copysign(x) * rh, 2.0f64.copysign(x) * rl);
    let lu = rl.to_bits();
    if (lu.wrapping_add(32) & (!0u64 >> 12)) < 65 {
        return as_tanh_database::<R>(x, res);
    }
    res
}

#[cfg(test)]
mod tests;
