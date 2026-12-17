//  Correctly-rounded complementary error function for the binary64 format
//
// Copyright (c) 2022-2026 Alexei Sibidanov, Paul Zimmermann, Tom Hubrecht and
// Claude-Pierre Jeannerod.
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
// ExNative translated this file into Rust from src/binary64/erfc/erfc.c of CORE-MATH at the pinned revision 4531625f19bbc37c122cb3a6d3084c00db98a70a.
// Source map: `cr_erfc_fast` is lines 923-985 and `erfc` is `cr_erfc` (lines 1202-1256) of erfc.c; `roundeven_finite` (lines 62-94) is `f64::round_ties_even`, not needed by the code here (`exp_1` and `exp_accurate` use `nearest_i64`). Rounding modes (`erfc_with`): `erfc`, `cr_erfc_fast` and `erfc_asympt_fast` are round-to-nearest and stay as they are; the directed modes' function (modes.rs) calls them and decides with the shared `decide`, and the accurate paths (`cr_erfc_accurate`, `cr_erf_accurate`, `erfc_asympt_accurate`, `exp_accurate`) are generic over the mode, each operation the C's under `fesetround`.

//! Correctly rounded complementary error function of a binary64 value: the
//! fast path.

mod accurate;
mod asympt;
mod asympt_accurate;
mod erf;
mod exp_accurate;
mod modes;
mod pow;
mod status;
mod tables_c;
mod tables_c2;
mod tables_c2_1;
mod tables_c2_2;
mod tables_c2_3;
mod tables_c2_4;
mod tables_c_1;
mod tables_c_2;
mod tables_c_3;
mod tables_c_4;
mod tables_exceptions_asympt;
mod tables_exceptions_negative;
mod tables_exceptions_positive;
mod tables_t;
mod tables_t1;
mod tables_t2;
mod tables_tacc;

use crate::b;
use crate::fma::fma;
use crate::nan::quieted;
use crate::rounding::Nearest;
use accurate::cr_erfc_accurate;
use asympt::erfc_asympt_fast;
use erf::{cr_erf_fast, fast_two_sum};
pub use modes::erfc_with;
pub use status::erfc_status;

/// `cr_erfc_fast`: given -0x1.7744f8f74e94bp2 < x < 0x1.b39dc41e48bfdp+4,
/// `(h, l, err)` with `h + l` a double-double approximation of erfc(x), with
/// *absolute* error bounded by `err`.
#[inline(always)]
fn cr_erfc_fast(x: f64) -> (f64, f64, f64) {
    if x < 0.0 {
        // erfc(x) = 1 - erf(x) = 1 + erf(-x)
        let (h, l, mut err) = cr_erf_fast(-x);
        // h+l approximates erf(-x), with relative error bounded by err,
        // where err <= 0x1.78p-69
        err *= h; // convert into absolute error
        let (h, t) = fast_two_sum(1.0, h);
        // since h <= 2, the fast_two_sum() error is bounded by 2^-105*h <= 2^-104
        let l = t + l;
        // The maximal value of err here is for |x| < 0.0625, where cr_erf_fast()
        // returns 0x1.78p-69, and h=1/2, yielding err = 0x1.78p-70 here.
        // Adding 0x1.4p-102 is thus exact.
        return (h, l, err + b(0x3994000000000000)); // 0x1.4p-102
    }
    // now 0 <= x < 0x1.b39dc41e48bfdp+4
    // 0x1.713786d9c7c09p+1
    const THRESHOLD1: f64 = b(0x400713786d9c7c09);
    if x <= THRESHOLD1 {
        let (h, l, mut err) = cr_erf_fast(x);
        // h+l approximates erf(x), with relative error bounded by err,
        // where err <= 0x1.78p-69
        err *= h; // convert into absolute error
        let (h, t) = fast_two_sum(1.0, -h);
        let l = t - l;
        // for x >= 0x1.e861fbb24c00ap-2, erf(x) >= 1/2, thus 1-h is exact
        // by Sterbenz theorem, thus t = 0 in fast_two_sum(), and we have t = -l
        // here, thus the absolute error is err
        if x >= b(0x3fde861fbb24c00a) {
            return (h, l, err);
        }
        // for x < 0x1.e861fbb24c00ap-2, the error in fast_two_sum() is bounded
        // by 2^-105*h, and since h <= 1/2, this yields 2^-106.
        // The absolute error is thus bounded by err + 0x1.4p-104.
        return (h, l, err + b(0x3974000000000000)); // 0x1.4p-104
    }
    // Now THRESHOLD1 < x < 0x1.b39dc41e48bfdp+4 thus erfc(x) < 0.000046.
    erfc_asympt_fast(x)
}

/// The correctly rounded complementary error function of `x` (`cr_erfc` of
/// CORE-MATH).
pub fn erfc(x: f64) -> f64 {
    let t = x.to_bits();
    let at = t & 0x7fffffffffffffff;

    if t >= 0x8000000000000000 {
        // x = -NaN or x <= 0 (excluding +0)
        // for x <= -0x1.7744f8f74e94bp2, erfc(x) rounds to 2 (to nearest)
        if t >= 0xc017744f8f74e94b {
            // x = NaN or x <= -0x1.7744f8f74e94bp2
            if t >= 0xfff0000000000000 {
                // -Inf or NaN
                if t == 0xfff0000000000000 {
                    return 2.0; // -Inf
                }
                return quieted(x); // NaN
            }
            return 2.0 - b(0x3c90000000000000); // rounds to 2 or below(2); 0x1p-54
        }

        // for -0x1.c5bf891b4ef6ap-54 <= x <= 0, erfc(x) rounds to 1 (to nearest)
        if b(0xbc9c5bf891b4ef6a) <= x {
            return fma(-x, b(0x3c90000000000000), 1.0);
        }
    } else {
        // x = +NaN or x >= 0 (excluding -0)
        // for x >= 0x1.b39dc41e48bfdp+4, erfc(x) < 2^-1075: rounds to 0 or 2^-1074
        if at >= 0x403b39dc41e48bfd {
            // x = NaN or x >= 0x1.b39dc41e48bfdp+4
            if at >= 0x7ff0000000000000 {
                // +Inf or NaN
                if at == 0x7ff0000000000000 {
                    return 0.0; // +Inf
                }
                return quieted(x); // NaN
            }
            return b(0x0000000000000001) * 0.25; // 0 or 2^-1074 wrt rounding
        }

        // for 0 <= x <= 0x1.c5bf891b4ef6ap-55, erfc(x) rounds to 1 (to nearest)
        if x <= b(0x3c8c5bf891b4ef6a) {
            return fma(-x, b(0x3c90000000000000), 1.0);
        }
    }

    // now -0x1.7744f8f74e94bp+2 < x < -0x1.c5bf891b4ef6ap-54
    // or 0x1.c5bf891b4ef6ap-55 < x < 0x1.b39dc41e48bfdp+4
    let (h, l, err) = cr_erfc_fast(x);

    let left = h + (l - err);
    let right = h + (l + err);
    if left == right {
        return left;
    }

    cr_erfc_accurate::<Nearest>(x)
}
