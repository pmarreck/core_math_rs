// Correctly-rounded arc cosine of binary64 value.
//
// Copyright (c) 2024-2025 Alexei Sibidanov.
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
// ExNative translated this file into Rust from src/binary64/acos/acos.c of CORE-MATH at the pinned revision 4531625f19bbc37c122cb3a6d3084c00db98a70a.
// Source map: the helpers are acos.c lines 88-136 and `acos_in` is cr_acos, lines 140-291, with the mode of `fesetround` as the type `R` (`acos` is `acos_in::<Nearest>`). Rounding modes: the operations of the C that the mode decides are the sum for |x| = 1 (line 222) and the two rounding tests of the fast path (lines 256-258 and 287-289: `lb` and `ub`); in refine.rs every operation of the accurate path (lines 292-431) is rounded in the mode (see modes.rs); everything else the C computes in the fast path stays in round-to-nearest here.

//! Correctly rounded arc cosine of a binary64 value: the fast path.

mod modes;
mod refine;
mod status;
mod tables;

use crate::fma::fma;
use crate::nan::{DEFAULT_NAN, quieted};
use crate::rounding::{Nearest, Rounding, RoundingMode, round_sum};
use crate::{b, nearest_i64};
pub use modes::acos_with;
use modes::{ends, ends_directed, fast_form};
use refine::as_acos_refine;
pub use status::acos_status;
use tables::CC;

/// `fasttwosum` of CORE-MATH: the sum and its rounding error, for |x| >= |y|.
pub(super) fn fasttwosum(x: f64, y: f64) -> (f64, f64) {
    let s = x + y;
    let z = s - x;
    (s, y - z)
}

/// `fastsum` of CORE-MATH.
pub(super) fn fastsum(xh: f64, xl: f64, yh: f64, yl: f64) -> (f64, f64) {
    let (sh, sl) = fasttwosum(xh, yh);
    (sh, (xl + yl) + sl)
}

/// `muldd` of CORE-MATH.
pub(super) fn muldd(xh: f64, xl: f64, ch: f64, cl: f64) -> (f64, f64) {
    let ahhh = xh * ch;
    (ahhh, (xh * cl + xl * ch) + fma(xh, ch, -ahhh))
}

/// The correctly rounded arc cosine of `x` (`cr_acos` of CORE-MATH).
///
/// The C returns the platform's NaN for |x| > 1; this returns `DEFAULT_NAN`
/// (`nan.rs`), and a NaN argument quieted.
pub fn acos(x: f64) -> f64 {
    acos_in::<Nearest>(x)
}

/// `cr_acos` of CORE-MATH in the mode `R`.
#[inline(always)]
fn acos_in<R: Rounding>(x: f64) -> f64 {
    let ix = x.to_bits();
    let ax = ix << 1;
    let (f0h, f0l, t, jd, ji, z, zl, eps);
    if ax > 0x7fc0000000000000 {
        // |x|>0.5
        // BEGIN GENERATED OFF from acos/acos.c off (tools/tables)
        const OFF: [[f64; 2]; 2] = [
            [b(0x0000000000000000), b(0x0000000000000000)],
            [b(0x400921fb54442d18), b(0x3ca1a62633145c07)],
        ];
        // END GENERATED OFF
        let k = (ix >> 63) as usize;
        f0h = OFF[k][0];
        f0l = OFF[k][1];
        if ax >= 0x7fe0000000000000 {
            // |x| >= 1
            if ax == 0x7fe0000000000000 {
                // |x| = 1
                return round_sum::<R>(f0h, f0l);
            }
            if ax > 0xffe0000000000000 {
                // nan
                return quieted(x);
            }
            // |x|>1
            return DEFAULT_NAN;
        }
        // For x>0.5 we use range reduction for double angle formula
        // acos(x) = 2*asin(sqrt((1-x)/2)) and for x<-0.5, acos(x) = pi -
        // 2*asin(sqrt((1+x)/2)).
        let tt = 2.0 - 2.0 * x.abs();
        let y = tt * b(0x4040000000000000);
        jd = crate::round_ties_even(y);
        ji = nearest_i64(y);
        z = tt.sqrt().copysign(x);
        zl = fma(z, z, -tt) * ((-0.5 / tt) * z);
        t = 0.25 * tt - jd * b(0x3f80000000000000);
        // fails with 0x1.8bp-52 for x=-0x1.3e827a2cd6d51p-1 (no FMA)
        eps = (z * t).abs() * b(0x3cb8c00000000000) + b(0x3960000000000000);
    } else {
        // |x|<=0.5
        f0h = b(0x3ff921fb54442d18);
        f0l = b(0x3c91a62633145c07);
        if ax <= 0x7e00000000000000 {
            // |x| < 2^-15
            const C: f64 = -b(0x3fc5555555555555);
            // Avoid a spurious underflow for |x| <= x0 := 0x1.cb3b3869747f4p-55;
            // moreover for |x| <= x0 we always have lb=ub, thus the accurate
            // path is never called.
            let v = if ax <= 0x791967670d2e8fe8 {
                0.0
            } else {
                (x * x) * (C * x)
            };
            let (h, w) = fasttwosum(f0h, -x);
            let l = v + (w + f0l);
            const EPS1: f64 = b(0x3b03400000000000);
            if let Some(result) = fast_form::<R>(h, l, EPS1) {
                return result;
            }
            let (ub, lb) = if R::MODE == RoundingMode::Nearest {
                ends::<R>(h, l, EPS1)
            } else {
                ends_directed::<R>(h, l, EPS1)
            };
            if lb != ub {
                return as_acos_refine::<R>(x, lb);
            }
            return lb;
        }
        // for 2^-15 <= |x| <= 0.5 we use acos(x) = pi/2 - asin(x) so the argument
        // range for asin is the same for both branches to reuse the lookup tables.
        let tt = x * x;
        let y = tt * b(0x4060000000000000);
        jd = crate::round_ties_even(y);
        ji = nearest_i64(y);
        t = fma(x, x, -b(0x3f80000000000000) * jd);
        z = -x;
        zl = 0.0;
        // eps < 0 for x > 0, but the rounding test is still correct
        eps = (z * t) * b(0x3cb8100000000000);
    }
    // asin(xh+xl) = (xh + xl)*(cc[j][0] + (cc[j][1] + t*Poly(t, cc[j]+2)))
    // where t = xh^2 - j/128 and j = round(128*xh^2)
    // The C's `(int64_t)jd` (acos.c, `int64_t j = jd`): 0 <= jd <= 32 here (t <= 1,
    // or x^2 <= 1/4), an exact integer, taken without the saturating cast.
    let j = ji;
    let c = &CC[j as usize];
    let t2 = t * t;
    let d = t * ((c[2] + t * c[3]) + t2 * ((c[4] + t * c[5]) + t2 * (c[6] + t * c[7])));
    let fh = c[0];
    let fl = c[1] + d;
    let (fh, fl) = muldd(z, zl, fh, fl);
    let (fh, fl) = fastsum(f0h, f0l, fh, fl);
    // `eps` has the sign of `z * t`, negative for some arguments: the C's test
    // is the same pair of sums, `ub` and `lb` swapped.
    if let Some(result) = fast_form::<R>(fh, fl, eps.abs()) {
        return result;
    }
    let (ub, lb) = if R::MODE == RoundingMode::Nearest {
        ends::<R>(fh, fl, eps)
    } else {
        ends_directed::<R>(fh, fl, eps)
    };
    if lb != ub {
        return as_acos_refine::<R>(x, lb);
    }
    lb
}
