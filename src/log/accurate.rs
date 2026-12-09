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
// Source map: `cr_log_accurate` is log.c lines 637-649; `p_2` is lines 755-795; `log_2` is lines 797-825; `fast_extract` is lines 833-839 and `dint_fromd` is lines 842-851 (`fast_extract` inlined); `dint_tod` is lines 855-879.

//! The accurate path of `cr_log`: Tom Hubrecht's `dint64_t` code of CORE-MATH.

use super::dint::{Dint, add_dint, mul_dint, mul_dint_2};
use super::dint_log_tables::LOG_INV_2;
use super::dint_tables::{INVERSE_2, LOG2, M_ONE, P_2};
use crate::b;
use crate::rounding::{Nearest, Rounding, round_sum};

/// `p_2`: the approximation for the second iteration.
#[inline(always)]
fn p_2(z: &Dint) -> Dint {
    let mut r = P_2[0];

    let mut k = 1;
    while k < P_2.len() {
        r = mul_dint(z, &r);
        r = add_dint(&P_2[k], &r);
        k += 1;
    }

    mul_dint(z, &r)
}

/// `log_2`: the logarithm of a `dint64_t` value.
#[inline(always)]
fn log_2(x: &Dint) -> Dint {
    let mut x = *x;
    let mut e = x.ex;

    // Find the lookup index
    let mut i = (x.hi >> 55) as u16;

    if x.hi > 0xb504f333f9de6484 {
        e = e.wrapping_add(1);
        i >>= 1;
    }

    x.ex = x.ex.wrapping_sub(e);

    let z = mul_dint(&x, &INVERSE_2[(i - 128) as usize]);

    let z = add_dint(&M_ONE, &z);

    // E*log(2)
    let r = mul_dint_2(e, &LOG2);

    let p = p_2(&z);

    let p = add_dint(&LOG_INV_2[(i - 128) as usize], &p);

    add_dint(&p, &r)
}

/// `dint_fromd`: a `dint64_t` value from a double (`fast_extract` inlined).
#[inline(always)]
fn dint_fromd(x: f64) -> Dint {
    let bits = x.to_bits();
    let mut ex = ((bits >> 52) & 0x7ff) as i64;
    let mut hi = (bits & (!0u64 >> 12)).wrapping_add(if ex != 0 { 1u64 << 52 } else { 0 });
    ex -= 0x3ff;

    let t = hi.leading_zeros();

    let sgn = (x < 0.0) as u64;
    hi <<= t;
    ex -= if t > 11 { t - 12 } else { 0 } as i64;
    Dint { hi, lo: 0, ex, sgn }
}

/// `dint_tod`: a `dint64_t` value as a double, assuming the input is not in
/// the subnormal range.
#[inline(always)]
fn dint_tod<R: Rounding>(a: &Dint) -> f64 {
    let mut r = (a.hi >> 11) | (0x3ffu64 << 52);
    // r contains the upper 53 bits of a.hi, 1 <= r < 2

    // If trailing bits after the rounding bit are non zero, add 2^-54.
    // However, this always happens, since the hardest-to-round input has
    // 64 identical bits after the round bit (0x1.62a88613629b6p+678).
    let mut rd = b(0x3c90000000000000); // 0x1p-54
    // if round bit is 1, add 2^-53
    if (a.hi >> 10) & 0x1 != 0 {
        rd += b(0x3ca0000000000000); // 0x1p-53
    }

    r |= a.sgn << 63;
    // The one operation of the accurate path whose result depends on the
    // rounding mode (everything before it is integer arithmetic): `rd` is
    // always taken to be inexact, as the C does, so in a directed mode the sum
    // rounds the truncated significand `r` away from zero or not by the sign.
    let rf = round_sum::<R>(b(r), if a.sgn == 0 { rd } else { -rd });

    // For log, the result is always in the normal range, thus a.ex > -1023.
    // Similarly, we cannot have a.ex > 1023.
    let e = b((((a.ex.wrapping_add(1023)) & 0x7ff) as u64) << 52);

    rf * e
}

/// `cr_log_accurate`: the accurate path, for the positive `x` other than 1.
#[inline(never)]
pub(super) fn cr_log_accurate(x: f64) -> f64 {
    accurate_in::<Nearest>(x)
}

/// `cr_log_accurate` for the other rounding modes: a function of its own, so
/// that the round-to-nearest one stays as it was.
#[inline(never)]
pub(super) fn cr_log_accurate_with<R: Rounding>(x: f64) -> f64 {
    accurate_in::<R>(x)
}

/// The body of both, with the rounding mode `R`.
#[inline(always)]
fn accurate_in<R: Rounding>(x: f64) -> f64 {
    // the case x=1 was already checked in the fast path

    let xd = dint_fromd(x);
    // x = (-1)^sgn*2^ex*(hi/2^63+lo/2^127)
    let y = log_2(&xd);
    dint_tod::<R>(&y)
}
