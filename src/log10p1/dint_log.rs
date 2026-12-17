// Correctly rounded log10(1+x) for binary64 values.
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
// ExNative translated this file into Rust from src/binary64/log10p1/log10p1.c of CORE-MATH at the pinned revision 2a0cf1c8ae22c36ac3e6877ecad88447d8b18b1d.
// Source map: `p_2` is lines 1478-1518, `log_2` is lines 1520-1548 and `dint_tod` is lines 1552-1577. The mode `R` decides the last sum of `dint_tod` (`r.f += rd`, with the C's hardware rounding), through `round_sum`.

//! The accurate logarithm of a `dint64_t` value, and its conversion to a
//! double: Tom Hubrecht's code of CORE-MATH, copied there from his correctly
//! rounded `pow`.

use super::dint::{Dint, add_dint, mul_dint, mul_dint_2};
use super::dint_log_tables::LOG_INV_2;
use super::dint_tables::{INVERSE_2, LOG2, M_ONE, P_2};
use crate::b;
use crate::rounding::{Rounding, round_sum};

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

/// `log_2`: the natural logarithm of a `dint64_t` value.
pub(super) fn log_2(x: &Dint) -> Dint {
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

/// `dint_tod`: a `dint64_t` value as a double, assuming the input is not in
/// the subnormal range, rounded in the mode `R`.
#[inline(always)]
pub(super) fn dint_tod<R: Rounding>(a: &Dint) -> f64 {
    let mut r = (a.hi >> 11) | (0x3ffu64 << 52);
    // r contains the upper 53 bits of a.hi, 1 <= r < 2

    let mut rd = 0.0;
    // if round bit is 1, add 2^-53
    if (a.hi >> 10) & 0x1 != 0 {
        rd += b(0x3ca0000000000000); // 0x1p-53
    }

    // if trailing bits after the rounding bit are non zero, add 2^-54
    if a.hi & 0x3ff != 0 || a.lo != 0 {
        rd += b(0x3c90000000000000); // 0x1p-54
    }

    r |= a.sgn << 63;
    let rf = round_sum::<R>(b(r), if a.sgn == 0 { rd } else { -rd });

    // For log, the result is always in the normal range, thus a.ex > -1023.
    // Similarly, we cannot have a.ex > 1023.
    let e = b((((a.ex.wrapping_add(1023)) & 0x7ff) as u64) << 52);

    rf * e
}
