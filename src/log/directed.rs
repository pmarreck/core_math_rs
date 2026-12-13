//  Correctly rounded logarithm of binary64 values.
//
// Copyright (c) 2022-2026 INRIA and CERN.
// Authors: Paul Zimmermann and Tom Hubrecht.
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
// ExNative translated this file into Rust from src/binary64/log/log.c of CORE-MATH at the pinned revision 4531625f19bbc37c122cb3a6d3084c00db98a70a.
// Source map: `log_in` is `cr_log` (lines 699-749) with the mode of `fesetround` as the type `R`; its tiny-argument branch is `cr_log_tiny` (lines 652-697) and its fast path `cr_log_fast` (lines 516-631), both called as in `mod.rs`. Rounding modes: the operations of those functions whose result depends on the hardware mode are the rounding test of the two fast paths (the sums of `h`, `l` and the error bound) and the final sum of `dint_tod`, in `accurate.rs`; everything else the C computes stays in round-to-nearest here.

//! `log` in the directed rounding modes (and the generic body for any mode):
//! the fast path in round-to-nearest, with its rounding test in the mode.

use super::accurate::cr_log_accurate_with;
use super::{ERR, TINY_EPS, fast_approximate, tiny_approximate};
use crate::b;
use crate::nan::{DEFAULT_NAN, quieted};
use crate::rounding::{Rounding, round_pair_scaled, round_product, round_sum};

/// The cases of `cr_log` that are not a positive normal argument: a NaN or an
/// infinity, a negative argument, a zero. `None` for a positive subnormal.
/// The same in every mode (exact results, or no result).
#[inline(always)]
fn special(x: f64, e: i32) -> Option<f64> {
    const MINF: u64 = 0xfffu64 << 52;
    if e == 0x400 || (e == 0xc00 && x != b(MINF)) {
        // +Inf or NaN
        return Some(quieted(x));
    }
    if x <= 0.0 {
        // f(x<0) is NaN, f(+/-0) is -Inf and raises DivByZero
        if x < 0.0 {
            return Some(DEFAULT_NAN); // x < 0
        }
        return Some(f64::NEG_INFINITY);
    }
    None
}

/// The body of `cr_log` in the mode `R`, with the mode folded away.
///
/// The fast paths compute `h + l` in round-to-nearest, as in the plain
/// function: CORE-MATH's error bounds for them hold in every mode, so they
/// hold there. The C's rounding test, which rounds `h + (l - err)` and `h +
/// (l + err)` in the mode and returns the result when they agree, is
/// `round_pair_scaled`, and where that cannot tell, the C's own test with the
/// mode's sums. The accurate path is exact integer arithmetic but for its last
/// sum (`cr_log_accurate_with`).
#[inline(always)]
pub(super) fn log_in<R: Rounding>(x: f64) -> f64 {
    let mut v = x.to_bits();
    // The C's `int e = (v.u >> 52) - 0x3ff`: the 64-bit difference truncated to int.
    let mut e = (v >> 52).wrapping_sub(0x3ff) as i32;
    if e >= 0x400 || e == -0x3ff {
        // x <= 0 or NaN/Inf or subnormal
        if let Some(result) = special(x, e) {
            return result;
        }
        // now e = -0x3ff (subnormal case)
        v = (x * b(0x4330000000000000)).to_bits(); // 0x1p52
        e = (v >> 52).wrapping_sub(0x3ff).wrapping_sub(52) as i32;
    }
    // now x > 0
    if (0x3feff00000000000u64..0x3ff0080000000000u64).contains(&v) {
        return tiny::<R>(x);
    }
    // normalize v in [1,2)
    v = (0x3ffu64 << 52) | (v & 0xfffffffffffff);
    let (h, l) = fast_approximate(e, v);
    if let Some(result) = round_pair_scaled::<R>(h, l, ERR) {
        return result;
    }
    c_test::<R>(x, h, l)
}

/// The C's own test of the fast path in the mode, and the accurate path: what
/// `round_pair_scaled` could not settle (about 1 call in 1000). Out of line,
/// so that the code of the common case stays small.
#[inline(never)]
#[cold]
fn c_test<R: Rounding>(x: f64, h: f64, l: f64) -> f64 {
    let left = round_sum::<R>(h, round_sum::<R>(l, -ERR));
    let right = round_sum::<R>(h, round_sum::<R>(l, ERR));
    if left == right {
        return left;
    }
    cr_log_accurate_with::<R>(x)
}

/// `cr_log_tiny` in the mode `R`, for 1-1/512 <= x < 1+1/512. Out of line
/// like the plain function's.
#[inline(never)]
fn tiny<R: Rounding>(x: f64) -> f64 {
    // log(1) = +0 in every mode.
    if x == 1.0 {
        return 0.0;
    }
    let (h, l, r) = tiny_approximate(x);
    // The C's `eps*r`: the rounding test's half width, relative to r.
    let width = (TINY_EPS * r).abs();
    if let Some(result) = round_pair_scaled::<R>(h, l, width) {
        return result;
    }
    let t = round_product::<R>(TINY_EPS, r);
    let lb = round_sum::<R>(h, round_sum::<R>(l, -t));
    let ub = round_sum::<R>(h, round_sum::<R>(l, t));
    if lb == ub {
        return lb;
    }
    cr_log_accurate_with::<R>(x)
}
