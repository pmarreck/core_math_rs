//  Correctly rounded base-10 logarithm of binary64 values.
//
// Copyright (c) 2022-2025 INRIA and CERN.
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
// ExNative translated this file into Rust from src/binary64/log10/log10.c of CORE-MATH at the pinned revision 4531625f19bbc37c122cb3a6d3084c00db98a70a.
// Source map: `fast_two_sum` is lines 45-66; `a_mul` is lines 513-516 and `d_mul` is lines 520-527; `cr_log10_fast` is lines 533-668; `log10` is `cr_log10` (lines 689-749). The tables are in `tables.rs` and `log_tables.rs`; the accurate path (`cr_log10_accurate`, lines 677-687, and the code from line 755 on) is in `accurate.rs`, with `dint.h` in `dint.rs`, `dint_tables.rs` and `dint_log_tables.rs`.

//! Correctly rounded base-10 logarithm of a binary64 value: the fast path.

mod accurate;
mod dint;
mod dint_log_tables;
mod dint_tables;
mod log_tables;
mod modes;
mod status;
mod tables;

pub use status::log10_status;

use crate::b;
use crate::fma::fma;
use crate::nan::{DEFAULT_NAN, quieted};
use crate::rounding::{Downward, Rounding, RoundingMode, TowardZero, Upward};
use accurate::cr_log10_accurate;
use log_tables::LOG_INV;
use tables::{INVERSE, P};

/// `fast_two_sum` of CORE-MATH: `hi + lo` is `a + b` exactly, for |a| >= |b|.
fn fast_two_sum(a: f64, b: f64) -> (f64, f64) {
    let hi = a + b;
    let e = hi - a; // exact
    let lo = b - e; // exact
    (hi, lo)
}

/// `a_mul`: multiplies exactly a and b, such that `hi + lo = a * b`.
#[inline(always)]
fn a_mul(a: f64, b: f64) -> (f64, f64) {
    let hi = a * b;
    (hi, fma(a, b, -hi))
}

/// `d_mul`: returns (ah + al) * (bh + bl) - (al * bl). We can ignore
/// al * bl when assuming al <= ulp(ah) and bl <= ulp(bh).
#[inline(always)]
fn d_mul(ah: f64, al: f64, bh: f64, bl: f64) -> (f64, f64) {
    let (hi, s) = a_mul(ah, bh); // exact
    let t = fma(al, bh, s);
    (hi, fma(ah, bl, t))
}

/// `cr_log10_fast`: given 1 <= x < 2 (only the mantissa of `v` is used), a
/// double-double approximation `(h, l)` of log10(2^e*x), with absolute error
/// bounded by 2^-69.14.
fn cr_log10_fast(e: i32, v: u64) -> (f64, f64) {
    fast_approximate(e, v)
}

/// The body of `cr_log10_fast`, which the directed modes call too: the
/// wrapper keeps the inlining decision of the compiler (it was one function
/// with one caller), so `log10` stays the code it was.
#[inline(always)]
fn fast_approximate(e: i32, v: u64) -> (f64, f64) {
    let m = v & 0xfffffffffffff;
    let c = (m >= 0x6a09e667f3bcd) as u64;
    let v = ((0x3ffu64 - c) << 52) + m;
    let e = e + c as i32; // now -1074 <= e <= 1024
    let y = b(v);
    let em = 0x10000000000000 + m;
    let i = (em >> (43 + c)) as usize;
    const OFFSET: usize = 362;
    let r = INVERSE[i - OFFSET];
    let l1 = LOG_INV[i - OFFSET][0];
    let l2 = LOG_INV[i - OFFSET][1];
    let z = fma(r, y, -1.0); // exact
    let z2 = z * z;
    let p45 = fma(P[5], z, P[4]);
    let p23 = fma(P[3], z, P[2]);
    // ph will hold the value of P(z)-z
    let mut ph = fma(p45, z2, p23);
    ph = fma(ph, z, P[1]);
    ph *= z2;
    // Add e*log(2) to (h,l), where -1074 <= e <= 1023, thus e has at most
    // 11 bits. log2_h is exactly representable on 42 bits, so that e*log2_h
    // is exact.
    const LOG2_H: f64 = b(0x3fe62e42fefa3800); // 0x1.62e42fefa38p-1
    const LOG2_L: f64 = b(0x3d2ef35793c76730); // 0x1.ef35793c7673p-45
    let ee = e as f64;
    let (h, l) = fast_two_sum(fma(ee, LOG2_H, l1), z);
    let l = ph + (l + l2);
    let l = fma(ee, LOG2_L, l);
    const ONE_OVER_LOG10_H: f64 = b(0x3fdbcb7b1526e50e); // 0x1.bcb7b1526e50ep-2
    const ONE_OVER_LOG10_L: f64 = b(0x3c695355baaafad3); // 0x1.95355baaafad3p-57
    d_mul(h, l, ONE_OVER_LOG10_H, ONE_OVER_LOG10_L)
}

/// The error bound of the fast path, the C's `err` of `cr_log10`: the maximal
/// absolute error from `cr_log10_fast` is 2^-68.98 < 1.04p-69. The bound is
/// relatively tight, since for 0x1.59p-70 it fails for x=0x1.8301ae420f027p+864
/// (rndz).
const ERR: f64 = b(0x3ba0400000000000); // 0x1.04p-69

/// The exact case of `cr_log10`: `Some(n)` when `v` is the bits of 10^n for
/// 0 <= n <= 22, whose logarithm is exact and must be returned without a
/// spurious inexact exception. `e` is the exponent of `v`.
#[inline(always)]
fn exact_power_of_ten(e: i32, v: u64) -> Option<f64> {
    // The bits of 10^n for 0 <= n <= 22 and zeros. For x = 10^n for
    // 0 <= n <= 22 we should return n without a spurious inexact exception.
    // BEGIN GENERATED POW10 from log10/log10.c pow10 (tools/tables)
    const POW10: [u64; 32] = [
        0x3ff0000000000000,
        0x4024000000000000,
        0x4059000000000000,
        0x408f400000000000,
        0x40c3880000000000,
        0x40f86a0000000000,
        0x412e848000000000,
        0x416312d000000000,
        0x4197d78400000000,
        0x41cdcd6500000000,
        0x4202a05f20000000,
        0x42374876e8000000,
        0x426d1a94a2000000,
        0x42a2309ce5400000,
        0x42d6bcc41e900000,
        0x430c6bf526340000,
        0x4341c37937e08000,
        0x4376345785d8a000,
        0x43abc16d674ec800,
        0x43e158e460913d00,
        0x4415af1d78b58c40,
        0x444b1ae4d6e2ef50,
        0x4480f0cf064dd592,
        0x0000000000000000,
        0x0000000000000000,
        0x0000000000000000,
        0x0000000000000000,
        0x0000000000000000,
        0x0000000000000000,
        0x0000000000000000,
        0x0000000000000000,
        0x0000000000000000,
    ];
    // END GENERATED POW10
    let n = (0x267cfa2u32.wrapping_mul((e as u32).wrapping_add(1)) >> 27) as usize;
    if v == POW10[n] {
        return Some(n as f64);
    }
    None
}

/// The correctly rounded base-10 logarithm of `x` (`cr_log10` of CORE-MATH).
///
/// The C returns the platform's NaN for a negative `x`; this returns
/// `DEFAULT_NAN` (`nan.rs`), and a NaN argument quieted.
pub fn log10(x: f64) -> f64 {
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
            if x < 0.0 {
                return DEFAULT_NAN;
            } else {
                return f64::NEG_INFINITY;
            }
        }
        // e is always -0x3ff here (subnormal case)
        v = (x * b(0x4330000000000000)).to_bits(); // 0x1p52
        e = (v >> 52).wrapping_sub(0x3ff).wrapping_sub(52) as i32;
    }
    if let Some(n) = exact_power_of_ten(e, v) {
        return n;
    }
    let (h, l) = cr_log10_fast(e, v);
    // Maximal absolute error from cr_log10_fast: 2^-68.98 < 1.04p-69.
    // This bound is relatively tight, since for 0x1.59p-70 it fails
    // for x=0x1.8301ae420f027p+864 (rndz).
    let left = h + (l - ERR);
    let right = h + (l + ERR);
    if left == right {
        return left;
    }
    cr_log10_accurate(x)
}

/// The correctly rounded base-10 logarithm of `x` in the rounding mode `R`:
/// the result of CORE-MATH's `cr_log10` run under `fesetround` of that mode,
/// bit for bit, with the mode chosen by the type `R` ([`Nearest`], [`Upward`],
/// [`Downward`] or [`TowardZero`]) and never by the hardware.
///
/// The result is the double that mode rounds the exact log10(`x`) to. It is
/// exact, in every mode, for 10^n with 0 <= n <= 22 (the integer n; +0 for
/// `x = 1`, never -0). `log10(+-0)` is -inf, the logarithm of a negative
/// number or of -inf is NaN, and `log10(+inf)` is +inf, in every mode.
pub fn log10_with<R: Rounding>(x: f64) -> f64 {
    // One function for each mode (see `log_with`): `log10` stays the code it was.
    match R::MODE {
        RoundingMode::Nearest => log10(x),
        RoundingMode::Upward => log10_upward(x),
        RoundingMode::Downward => log10_downward(x),
        RoundingMode::TowardZero => log10_toward_zero(x),
    }
}

#[inline]
fn log10_upward(x: f64) -> f64 {
    modes::log10_in::<Upward>(x)
}

#[inline]
fn log10_downward(x: f64) -> f64 {
    modes::log10_in::<Downward>(x)
}

#[inline]
fn log10_toward_zero(x: f64) -> f64 {
    modes::log10_in::<TowardZero>(x)
}
