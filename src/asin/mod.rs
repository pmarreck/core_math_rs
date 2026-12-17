// Correctly-rounded binary64 arcsine function.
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
// ExNative translated this file into Rust from src/binary64/asin/asin.c of CORE-MATH at the pinned revision 4531625f19bbc37c122cb3a6d3084c00db98a70a.
// Source map: the helpers are asin.c lines 84-111 and `asin_in` is cr_asin, lines 116-248, with the mode of `fesetround` as the type `R` (`asin` is `asin_in::<Nearest>`). Rounding modes: the operations of the C that the mode decides are the tiny argument (line 225, `fma(2^-55, x, x)`), the sum for |x| = 1 (line 202), the rounding test of the fast path (line 245: `lb` and `ub`) and, in refine.rs, the last sum (line 342) and the sums of the table of exceptions (line 392); everything else the C computes stays in round-to-nearest here (see modes.rs).

//! Correctly rounded arc sine of a binary64 value: the fast path.

mod modes;
mod refine;
mod refine_tables;
mod status;
mod tables;

use crate::fma::fma;
use crate::nan::{DEFAULT_NAN, quieted};
use crate::rounding::{Nearest, Rounding, RoundingMode, round_fma, round_sum};
use crate::{b, nearest_i64};
pub use modes::asin_with;
use modes::{ends, ends_directed, fast_form};
use refine::as_asin_refine;
pub use status::asin_status;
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
    let ahhh = ch * xh;
    (ahhh, (cl * xh + ch * xl) + fma(ch, xh, -ahhh))
}

/// The correctly rounded arc sine of `x` (`cr_asin` of CORE-MATH).
///
/// The C returns the platform's NaN for |x| > 1; this returns `DEFAULT_NAN`
/// (`nan.rs`), and a NaN argument quieted.
pub fn asin(x: f64) -> f64 {
    asin_in::<Nearest>(x)
}

/// `cr_asin` of CORE-MATH in the mode `R`.
#[inline(always)]
fn asin_in<R: Rounding>(x: f64) -> f64 {
    let ix = x.to_bits();
    let ax = ix << 1;
    let (f0h, f0l, t, jd, ji, z, zl, eps);
    // exhaustive search done for 2^-4 <= x < 1 with and without FMA contraction
    if ax > 0x7fc0000000000000 {
        // |x|>0.5
        // BEGIN GENERATED OFF from asin/asin.c off (tools/tables)
        const OFF: [[f64; 2]; 2] = [
            [b(0x3ff921fb54442d18), b(0x3c91a62633145c07)],
            [b(0xbff921fb54442d18), b(0xbc91a62633145c07)],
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
        // for |x|>0.5 we use range reduction for double angle formula
        // asin(x) = pi/2 - 2*asin(sqrt((1-x)/2)) and for x<-0.5 acos(x) = -pi/2 +
        // 2*asin(sqrt((1-|x|)/2))
        let tt = 2.0 - 2.0 * x.abs();
        let y = tt * b(0x4040000000000000);
        jd = crate::round_ties_even(y);
        ji = nearest_i64(y);
        z = tt.sqrt().copysign(-x);
        zl = fma(z, z, -tt) * ((-0.5 / tt) * z);
        t = 0.25 * tt - jd * b(0x3f80000000000000);
        // fails with 0x1.98p-52 and x=0x1.3f47056fc030ap-1 (rndz, no fma)
        eps = (z * t).abs() * b(0x3cb9900000000000);
    } else {
        // |x|<=0.5
        // for |x| < 0x1.7137449123ef6p-26 |asin(x) - x| is less than half of ulp of asin(x)
        if ax < 0x7cae26e892247dec {
            // The C's fma in the mode: x (1 + 2^-55), exactly, even for a
            // subnormal x (the helper has its own path for such products).
            return round_fma::<R>(b(0x3c80000000000000), x, x);
        }
        f0h = 0.0;
        f0l = 0.0;
        let tt = x * x;
        let y = tt * b(0x4060000000000000);
        jd = crate::round_ties_even(y);
        ji = nearest_i64(y);
        t = fma(x, x, -b(0x3f80000000000000) * jd);
        z = x;
        zl = 0.0;
        // fails for 0x1.76p-52 with x=0x1.e4bf4521f41acp-2 (rndz, no FMA)
        eps = (z * t).abs() * b(0x3cb7700000000000);
    }
    // asin(xh+xl) = (xh + xl)*(cc[j][0] + (cc[j][1] + t*Poly(t, cc[j]+2)))
    // where t = xh^2 - j/128 and j = round(128*xh^2)
    // The C's `int64_t j = jd`: 0 <= jd <= 32 or <= 32 (t <= 1, or x^2 <= 1/4),
    // an exact integer, taken without the saturating cast.
    let j = ji;
    let c = &CC[j as usize];
    let t2 = t * t;
    let d = t * ((c[2] + t * c[3]) + t2 * ((c[4] + t * c[5]) + t2 * (c[6] + t * c[7])));
    let fh = c[0];
    let fl = c[1] + d;
    let (fh, fl) = muldd(z, zl, fh, fl);
    let (fh, fl) = fastsum(f0h, f0l, fh, fl);
    if let Some(result) = fast_form::<R>(fh, fl, eps) {
        return result;
    }
    let (ub, lb) = if R::MODE == RoundingMode::Nearest {
        ends::<R>(fh, fl, eps)
    } else {
        ends_directed::<R>(fh, fl, eps)
    };
    if lb != ub {
        return as_asin_refine::<R>(x, lb);
    }
    lb
}
