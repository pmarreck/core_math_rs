// Correctly-rounded tangent function for binary64 value.
//
// Copyright (c) 2022-2025 Paul Zimmermann and Tom Hubrecht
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
// ExNative translated this file into Rust from src/binary64/tan/tan.c of CORE-MATH at the pinned revision 4531625f19bbc37c122cb3a6d3084c00db98a70a.
// Source map: `a_mul`, `s_mul`, `d_mul` and `fast_two_sum` are tan.c lines 1403-1437, `eval_ps_fast` is `evalPSfast` (lines 1439-1456), `eval_pc_fast` is `evalPCfast` (lines 1458-1471), `fast_div` is lines 1884-1942, `tan_fast` is lines 1944-2081 and `tan` is cr_tan (lines 2246-2298, without `errno`). The argument reduction of the fast path is in reduce.rs, the accurate path in accurate.rs and accurate_reduce.rs, the `dint64_t` arithmetic in dint.rs. Rounding modes (`tan_with`): `tan` and `tan_fast` are round-to-nearest and stay as they are; the directed modes' functions (modes.rs) call `tan_fast` and decide with the shared `decide`.

//! Correctly rounded tangent of a binary64 value: the fast path.

mod accurate;
mod accurate_reduce;
mod dint;
mod dint_tables;
mod modes;
mod reduce;
mod status;
mod tables;
mod tables_c;
mod tables_s;
mod tables_sc;
mod tables_sc_1;
mod tables_sc_2;
mod tables_sc_3;
mod tables_sc_4;

use crate::b;
use crate::fma::fma;
use crate::nan::{DEFAULT_NAN, quieted};
use crate::rounding::Nearest;
use accurate::tan_accurate;
pub use modes::tan_with;
use reduce::reduce_fast;
pub use status::tan_status;
use tables::{PCFAST, PSFAST};
use tables_sc::SC;

/// `a_mul` of CORE-MATH: `a * b` exactly as `hi + lo`.
#[inline(always)]
pub(super) fn a_mul(a: f64, b: f64) -> (f64, f64) {
    let hi = a * b;
    (hi, fma(a, b, -hi))
}

/// `s_mul` of CORE-MATH: a double times a double-double, `a * (bh + bl)`, with
/// error bounded by ulp(lo).
#[inline(always)]
fn s_mul(a: f64, bh: f64, bl: f64) -> (f64, f64) {
    let (hi, lo) = a_mul(a, bh); // exact
    (hi, fma(a, bl, lo))
}

/// `d_mul` of CORE-MATH: `(ah + al) * (bh + bl) - al * bl`, which is the product
/// when al <= ulp(ah) and bl <= ulp(bh).
#[inline(always)]
fn d_mul(ah: f64, al: f64, bh: f64, bl: f64) -> (f64, f64) {
    let (hi, s) = a_mul(ah, bh);
    let t = fma(al, bh, s);
    (hi, fma(ah, bl, t))
}

/// `fast_two_sum` of CORE-MATH: `a + b` exactly as `hi + lo`, for |a| >= |b|.
#[inline(always)]
pub(super) fn fast_two_sum(a: f64, b: f64) -> (f64, f64) {
    let hi = a + b;
    let e = hi - a; // exact
    (hi, b - e) // exact
}

/// `evalPSfast` of CORE-MATH: `h + l` approximates sin2pi(xh+xl) for
/// -2^-24 <= xh+xl < 2^-11 + 2^-24 and |xl| < 2^-52 |xh|, with relative error
/// < 2^-71.61; `uh + ul` approximates (xh+xl)^2.
#[inline(always)]
fn eval_ps_fast(xh: f64, xl: f64, uh: f64, ul: f64) -> (f64, f64) {
    let mut h = PSFAST[4]; // degree 7
    h = fma(h, uh, PSFAST[3]); // degree 5
    h = fma(h, uh, PSFAST[2]); // degree 3
    let (h, l) = s_mul(h, uh, ul);
    let (h, t) = fast_two_sum(PSFAST[0], h);
    let l = l + (PSFAST[1] + t);
    // Multiply by xh+xl.
    d_mul(h, l, xh, xl)
}

/// `evalPCfast` of CORE-MATH: `h + l` approximates cos2pi(xh+xl) for
/// -2^-24 <= xh+xl < 2^-11 + 2^-24 and |xl| < 2^-52.36, with relative error
/// < 2^-69.96; `uh + ul` approximates (xh+xl)^2.
#[inline(always)]
fn eval_pc_fast(uh: f64, ul: f64) -> (f64, f64) {
    let mut h = PCFAST[4]; // degree 6
    h = fma(h, uh, PCFAST[3]); // degree 4
    h = fma(h, uh, PCFAST[2]); // degree 2
    let (h, l) = s_mul(h, uh, ul);
    let (h, t) = fast_two_sum(PCFAST[0], h);
    (h, l + (PCFAST[1] + t))
}

/// `fast_div` of CORE-MATH: `h + l` approximates `(bh + bl) / (ah + al)` for
/// |bl|, |al| < 2^-49.47, with relative error < 2^-96.99 (Karp-Markstein).
#[inline(always)]
fn fast_div(bh: f64, bl: f64, ah: f64, al: f64) -> (f64, f64) {
    let y = 1.0 / ah;
    let h = bh * y;
    let eh = fma(ah, -h, bh);
    let el = fma(al, -h, bl);
    (h, y * (eh + el))
}

/// `tan_fast` of CORE-MATH, for a finite `x` with |x| > 0x1.d12ed0af1a27ep-27:
/// `(h, l, err)` such that |h + l - tan(x)| < err.
#[inline(always)]
fn tan_fast(x: f64) -> (f64, f64, f64) {
    let mut neg = usize::from(x < 0.0);
    let mut is_tan = true;
    let absx = if neg != 0 { -x } else { x };

    // Now absx > 0x1.d12ed0af1a27ep-27.
    let (mut h, mut l, i) = reduce_fast(absx);
    // |i/2^11 + h + l - frac(x/(2pi))| < 2^-104.815
    // If i >= 2^10, pi <= x <= 2pi: tan(pi+x) = tan(x).
    let mut i = i & 0x3ff;
    // If i >= 2^9, pi/2 <= x <= pi: tan(pi/2+x) = -cot(x).
    is_tan ^= (i >> 9) != 0;
    neg ^= i >> 9;
    i &= 0x1ff;
    // Now 0 <= i < 2^9. If i >= 2^8, pi/4 <= x_red <= pi/2: tan(pi/2-x) = cot(x).
    if (i & 0x100) != 0 {
        is_tan = !is_tan;
        i = 0x1ff - i;
        // 0x1p-11 - h is exact (see the C).
        h = b(0x3f40000000000000) - h;
        l = -l;
    }

    // Except i=0 and h<2^-37, the relative error of reduce_fast() is bounded
    // by 2^-70.466; for i=0 and h<2^-37 the accurate path is used.
    if i == 0 && h < b(0x3da0000000000000) {
        return (h, l, 1.0);
    }

    // Now 0 <= i < 256 and 0 <= h+l < 2^-11. The table SC evaluates at
    // i/2^11 + SC[i][0] and not at i/2^11: subtract SC[i][0] from h+l (exact).
    h -= SC[i][0];
    // The fast_two_sum guarantees |l| <= ulp(h).
    (h, l) = fast_two_sum(h, l);
    // Now -2^-24 < h < 2^-11+2^-24, and |l| < 2^-52.36.
    let (uh, ul) = a_mul(h, h);
    let ul = fma(h + h, l, ul);
    // uh+ul approximates (h+l)^2.
    let (sh, sl) = eval_ps_fast(h, l, uh, ul);
    let (ch, cl) = eval_pc_fast(uh, ul);

    let (sh0, sl0) = s_mul(SC[i][2], sh, sl);
    let (ch0, cl0) = s_mul(SC[i][1], ch, cl);
    let (h1, l1) = fast_two_sum(ch0, sh0);
    let l1 = l1 + (sl0 + cl0);
    // | h1 + l1 - sin2pi(R) | < 2^-67.777 |sin2pi(R)|, |l1| < 2^-49.47.

    let (ch, cl) = s_mul(SC[i][2], ch, cl);
    let (sh, sl) = s_mul(SC[i][1], sh, sl);
    let (h2, l2) = fast_two_sum(ch, -sh);
    let l2 = l2 + (cl - sl);
    // | h2 + l2 - cos2pi(R) | < 2^-68.073 |cos2pi(R)|, |l2| < 2^-49.62.

    (h, l) = if is_tan {
        fast_div(h1, l1, h2, l2)
    } else {
        fast_div(h2, l2, h1, l1)
    };
    // The relative error is < 2^-65.864.

    // BEGIN GENERATED SGN from tan/tan.c sgn (tools/tables)
    const SGN: [f64; 2] = [b(0x3ff0000000000000), b(0xbff0000000000000)];
    // END GENERATED SGN
    h *= SGN[neg];
    l *= SGN[neg];
    (h, l, h * b(0x3bd1a00000000000)) // 2^-65.864 < 0x1.1ap-66
}

/// The correctly rounded tangent of `x` (`cr_tan` of CORE-MATH).
pub fn tan(x: f64) -> f64 {
    // x and |x| are compared as doubles where the C compares their bits (see
    // "Comparing as doubles" in lib.rs).
    if !x.is_finite() {
        // NaN, +Inf and -Inf.
        if x.is_infinite() {
            return DEFAULT_NAN; // `x - x` of the C: the invalid exception is dropped
        }
        return quieted(x); // NaN
    }

    // Now x is a regular number. For |x| <= 0x1.d12ed0af1a27ep-27, tan(x)
    // rounds to x (to nearest).
    if x.abs() <= b(0x3e4d12ed0af1a27e) {
        if x == 0.0 {
            return x;
        }
        // Taylor expansion of tan(x) is x + x^3/3 around zero.
        return fma(x, b(0x3c90000000000000), x); // 0x1p-54
    }

    let (h, l, err) = tan_fast(x);
    let left = h + (l - err);
    let right = h + (l + err);
    if left == right {
        return left;
    }
    tan_accurate::<Nearest>(x)
}
