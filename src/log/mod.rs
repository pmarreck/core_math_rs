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
// Source map: `fast_two_sum` is lines 45-66; `cr_log_fast` is lines 516-631; `cr_log_tiny` is lines 652-697; `log` is `cr_log` (lines 699-749). The tables are in `tables.rs` and `log_tables.rs`; the accurate path (`cr_log_accurate`, lines 637-649, and the code from line 753 on (`p_2`, line 755)) is in `accurate.rs`, with `dint.h` in `dint.rs`, `dint_tables.rs` and `dint_log_tables.rs`.

//! Correctly rounded natural logarithm of a binary64 value: the fast path.

mod accurate;
mod dint;
mod dint_log_tables;
mod dint_tables;
mod directed;
mod log_tables;
mod status;
mod tables;

pub use status::log_status;

use crate::b;
use crate::fma::fma;
use crate::nan::{DEFAULT_NAN, quieted};
use crate::rounding::{Downward, Rounding, RoundingMode, TowardZero, Upward};
use accurate::cr_log_accurate;
use log_tables::LOG_INV;
use tables::{INVERSE, P};

/// `fast_two_sum` of CORE-MATH: `hi + lo` is `a + b` exactly, for |a| >= |b|.
fn fast_two_sum(a: f64, b: f64) -> (f64, f64) {
    let hi = a + b;
    let e = hi - a; // exact
    let lo = b - e; // exact
    (hi, lo)
}

/// The absolute error bound of `cr_log_fast`, as the C's `err` of `cr_log`.
const ERR: f64 = b(0x3bab600000000000); // 0x1.b6p-69

/// The relative error bound of `cr_log_tiny`, as the C's `eps` there.
const TINY_EPS: f64 = b(0x3c2d100000000000); // 0x1.d1p-61

/// `cr_log_fast`: given 1 <= x < 2, where x = `v` as a double, a
/// double-double approximation `(h, l)` of log(2^e*x), with absolute error
/// bounded by 2^-68.22.
///
/// The body is `fast_approximate`, which the directed modes call too: this
/// function keeps the inlining decision of the compiler (it was one function
/// with one caller), so `log` stays the code it was.
fn cr_log_fast(e: i32, v: u64) -> (f64, f64) {
    fast_approximate(e, v)
}

/// The body of `cr_log_fast`.
#[inline(always)]
fn fast_approximate(e: i32, v: u64) -> (f64, f64) {
    let m = 0x10000000000000 | (v & 0xfffffffffffff);
    // x = m/2^52
    // if x > sqrt(2), we divide it by 2 to avoid cancellation
    let c = (m >= 0x16a09e667f3bcd) as usize;
    let e = e + c as i32; // now -1074 <= e <= 1024
    // BEGIN GENERATED CY from log/log.c cy (tools/tables)
    const CY: [f64; 2] = [b(0x3ff0000000000000), b(0x3fe0000000000000)];
    // END GENERATED CY
    // BEGIN GENERATED CM from log/log.c cm (tools/tables)
    const CM: [u64; 2] = [43, 44];
    // END GENERATED CM

    let i = (m >> CM[c]) as usize;
    // we have i=511,512 for 0x1.ffp-1 <= x < 0x1.008p+0
    let y = b(v) * CY[c];
    const OFFSET: usize = 362;
    let r = INVERSE[i - OFFSET];
    let l1 = LOG_INV[i - OFFSET][0];
    let l2 = LOG_INV[i - OFFSET][1];
    let z = fma(r, y, -1.0); // exact
    // evaluate P(z), for |z| < 0.00212097167968735
    let z2 = z * z;
    let p45 = fma(P[5], z, P[4]);
    let p23 = fma(P[3], z, P[2]);
    // ph will hold the value of P(z)-z
    let mut ph = fma(p45, z2, p23);
    ph = fma(ph, z, P[1]);
    ph *= z2;

    // Add e*log(2) to (h,l), where -1074 <= e <= 1023, thus e has at most
    // 11 bits. log2_h is an integer multiple of 2^-42, so that e*log2_h
    // is exact.
    const LOG2_H: f64 = b(0x3fe62e42fefa3800); // 0x1.62e42fefa38p-1
    const LOG2_L: f64 = b(0x3d2ef35793c76730); // 0x1.ef35793c7673p-45

    let ee = e as f64;
    let (h, mut l) = fast_two_sum(fma(ee, LOG2_H, l1), z);
    // add ph + l2 to l
    l = ph + (l + l2);

    l = fma(ee, LOG2_L, l);

    (h, l)
}

/// `cr_log_tiny`: the fast path for 1-1/512 <= x < 1+1/512 (the cases i=511
/// and i=512 in `cr_log_fast`).
fn cr_log_tiny(x: f64) -> f64 {
    // IEEE 754 says that log(1) = +0 for all rounding modes, but the code
    // below yields -0 for rounding down, thus we have to deal with x=1
    // separately
    if x == 1.0 {
        return 0.0;
    }
    let (h, l, r) = tiny_approximate(x);
    let lb = h + (l - TINY_EPS * r);
    let ub = h + (l + TINY_EPS * r);
    if lb == ub {
        return lb;
    }
    cr_log_accurate(x)
}

/// The approximation `h + l` of log(x) that `cr_log_tiny` tests, and
/// `r = x - 1`, for 1-1/512 <= x < 1+1/512, x != 1.
#[inline(always)]
fn tiny_approximate(x: f64) -> (f64, f64, f64) {
    // p(r) = r + c[0]*r^2 + ... + c[5]*r^7 is a degree-7 approximation of
    // log(1+r) for |r| <= 1/512 with relative error less than 2^-71.173
    // BEGIN GENERATED C from log/log.c c (tools/tables)
    const C: [f64; 6] = [
        b(0xbfe0000000000000),
        b(0x3fd5555555555555),
        b(0xbfcfffffffff7999),
        b(0x3fc9999999a0bbcf),
        b(0xbfc5555b5558ae30),
        b(0x3fc24915abb06a90),
    ];
    // END GENERATED C
    let r = x - 1.0;
    let r2 = r * r;
    let p6 = C[4] + r * C[5];
    let mut p4 = C[2] + r * C[3];
    let mut p2 = C[0] + r * C[1];
    p4 += r2 * p6;
    p2 += r2 * p4;
    // add x
    let (h, l) = fast_two_sum(r, r2 * p2);
    // The C's eps, TINY_EPS, fails when it is 0x1.30p-62, for
    // x=0x1.006b89404c919p+0 and rndz (without fma contraction).
    (h, l, r)
}

/// The correctly rounded natural logarithm of `x` (`cr_log` of CORE-MATH).
///
/// The C returns the platform's NaN for a negative `x`; this returns
/// `DEFAULT_NAN` (`nan.rs`), and a NaN argument quieted.
pub fn log(x: f64) -> f64 {
    let mut v = x.to_bits();
    // The C's `int e = (v.u >> 52) - 0x3ff`: the 64-bit difference truncated to int.
    let mut e = (v >> 52).wrapping_sub(0x3ff) as i32;
    if e >= 0x400 || e == -0x3ff {
        // x <= 0 or NaN/Inf or subnormal
        const MINF: u64 = 0xfffu64 << 52;
        if e == 0x400 || (e == 0xc00 && x != b(MINF)) {
            // +Inf or NaN
            return quieted(x);
        }
        if x <= 0.0 {
            // f(x<0) is NaN, f(+/-0) is -Inf and raises DivByZero
            if x < 0.0 {
                return DEFAULT_NAN;
            } else {
                // x=0
                return f64::NEG_INFINITY;
            }
        }
        // now e = -0x3ff (subnormal case)
        v = (x * b(0x4330000000000000)).to_bits(); // 0x1p52
        e = (v >> 52).wrapping_sub(0x3ff).wrapping_sub(52) as i32;
    }
    // now x > 0
    if (0x3feff00000000000u64..0x3ff0080000000000u64).contains(&v) {
        return cr_log_tiny(x);
    }
    // normalize v in [1,2)
    v = (0x3ffu64 << 52) | (v & 0xfffffffffffff);
    // now x = m*2^e with 1 <= m < 2 (m = v.f) and -1074 <= e <= 1023
    let (h, l) = cr_log_fast(e, v);

    // maximal absolute error from cr_log_fast: ERR

    // Note: the error analysis is quite tight since if we replace the
    // 0x1.b6p-69 bound by 0x1.3fp-69, it fails for x=0x1.71f7c59ede8ep+125
    // (rndz, no fma)

    let left = h + (l - ERR);
    let right = h + (l + ERR);
    if left == right {
        return left;
    }
    // the probability of failure of the fast path is about 2^-11.5
    cr_log_accurate(x)
}

/// The correctly rounded natural logarithm of `x` in the rounding mode `R`:
/// the result of CORE-MATH's `cr_log` run under `fesetround` of that mode, bit
/// for bit, with the mode chosen by the type `R` ([`Nearest`], [`Upward`],
/// [`Downward`] or [`TowardZero`]) and never by the hardware.
///
/// The result is the double that mode rounds the exact log(`x`) to: for
/// [`Upward`] the least double not below it, for [`Downward`] the greatest
/// double not above it, for [`TowardZero`] the one of those that is not
/// farther from zero. `log(1.0)` is +0 in every mode (never -0, even
/// downward), `log(+-0.0)` is -inf, the logarithm of a negative number or of
/// -inf is NaN, and `log(+inf)` is +inf, in every mode.
#[inline(always)]
pub fn log_with<R: Rounding>(x: f64) -> f64 {
    // One function for each mode, each a copy of the body with the mode
    // folded in; they are `#[inline(always)]`, so that a caller that uses one mode
    // gets the body in its own loop (a call costs a twentieth of the function,
    // and the constants stay in registers across calls), as it gets `log`
    // there. `log_with` must not hold the body itself: the nearest mode calls
    // `log`, which stays the code it was.
    match R::MODE {
        RoundingMode::Nearest => log(x),
        RoundingMode::Upward => log_upward(x),
        RoundingMode::Downward => log_downward(x),
        RoundingMode::TowardZero => log_toward_zero(x),
    }
}

#[inline(always)]
fn log_upward(x: f64) -> f64 {
    directed::log_in::<Upward>(x)
}

#[inline(always)]
fn log_downward(x: f64) -> f64 {
    directed::log_in::<Downward>(x)
}

#[inline(always)]
fn log_toward_zero(x: f64) -> f64 {
    directed::log_in::<TowardZero>(x)
}
