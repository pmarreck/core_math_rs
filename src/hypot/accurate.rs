// Correctly-rounded Euclidean distance function (hypot) for binary64 values.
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
// ExNative translated this file into Rust from src/binary64/hypot/hypot.c of CORE-MATH at the pinned revision 2a0cf1c8ae22c36ac3e6877ecad88447d8b18b1d.
// Source map: `as_hypot_denorm` is hypot.c lines 81-146 and `as_hypot_hard` lines 148-209, with `get_flags`/`set_flags` and the volatile product that raises underflow replaced by the flags of `status.rs`, and the hardware rounding mode the C reads from `1.0 + 0x1p-54` (`op == om`: to nearest; `op > 1.0`: upward; else downward or toward zero) replaced by the type of the mode.

//! The cold paths of `cr_hypot`: two subnormal arguments, and the arguments
//! whose result the double-double of the fast path cannot round.

use super::status::Flags;
use crate::rounding::{Rounding, RoundingMode};
use crate::status::Status;

/// `as_hypot_denorm` of CORE-MATH: the case where both arguments are
/// subnormal. `a` is the encoding of x, and `b` the encoding of y, with x >=
/// y > 0, thus 2^52 > a >= b > 0. The result is rounded in the mode `R`.
#[inline(never)]
pub(super) fn as_hypot_denorm<R: Rounding, F: Flags>(a: u64, b: u64, flags: &mut F) -> f64 {
    let af = (a as i64) as f64;
    let bf = (b as i64) as f64;
    // af and bf are x and y multiplied by 2^1074, thus integers
    let a = a << 1;
    let b = b << 1;
    let rm = (af * af + bf * bf).sqrt() as u64;
    let mut tm = (rm << 1) as i64;
    // D = a^2 + b^2 - tm^2, modulo 2^64 as the C's unsigned arithmetic
    let mut d = a
        .wrapping_mul(a)
        .wrapping_add(b.wrapping_mul(b))
        .wrapping_sub((tm as u64).wrapping_mul(tm as u64)) as i64;
    while d > 2 * tm {
        // tm too small
        d -= 2 * tm + 1; // (tm+1)^2 = tm^2 + 2*tm + 1
        tm += 1;
    }
    while d < 0 {
        // tm too large
        d += 2 * tm - 1; // (tm-1)^2 = tm^2 - 2*tm + 1
        tm -= 1;
    }
    // tm = floor(sqrt(a^2+b^2)) and 0 <= D = a^2+b^2 - tm^2 < 2*tm+1
    // if D=0 and tm is even, the result is exact
    // if D=0 and tm is odd, the result is a midpoint
    let rb = (tm & 1) as u64; // round bit for rm
    let rb2 = d >= tm; // round bit for tm
    let sb = d != 0; // sticky bit for rm
    // We cannot have rb=1 and sb=0 (midpoint case) in the subnormal range:
    // x^2+y^2=z^2 with z=(k+1/2)*2^-1074 would give a^2+b^2=(k+1/2)^2, an
    // integer equal to a number that is 1/4 mod 1.
    let mut rm = (tm >> 1) as u64; // truncate the low bit
    let mut underflow = rm < 0x10000000000000;
    if sb {
        // non-exact case
        if F::ON {
            flags.raise(Status::INEXACT);
        }
        match R::MODE {
            RoundingMode::Nearest => {
                rm += rb;
                // we have no underflow when rm is now 2^52 and rb2 != 0
                if rm >> 52 != 0 && rb2 {
                    underflow = false;
                }
            }
            RoundingMode::Upward => {
                rm += 1;
                // we have no underflow when rm is now 2^52 and tm was odd
                if rm >> 52 != 0 && tm & 1 != 0 {
                    underflow = false;
                }
            }
            RoundingMode::Downward | RoundingMode::TowardZero => {}
        }
        if underflow && F::ON {
            // underflow _after_ rounding for inexact results
            flags.raise(Status::UNDERFLOW);
        }
    }
    // else the result is exact, and we have no underflow
    f64::from_bits(rm)
}

/// `as_hypot_hard` of CORE-MATH, for `x` and `y` scaled so that `x` is in
/// [1, 2): the square root is refined by Newton iterations, x^2+y^2 being
/// exact and fitting in a 128-bit integer, so the approximation is squared
/// (which also fits in a 128-bit integer), compared and adjusted if necessary
/// using the exact value of x^2+y^2. The result is rounded in the mode `R`.
#[inline(never)]
pub(super) fn as_hypot_hard<R: Rounding, F: Flags>(x: f64, y: f64, flags: &mut F) -> f64 {
    let (xi, yi) = (x.to_bits(), y.to_bits());
    let mut bm = (xi & (!0u64 >> 12)) | 1 << 52;
    let mut lm = (yi & (!0u64 >> 12)) | 1 << 52;
    let be = (xi >> 52) as i32;
    let le = (yi >> 52) as i32;
    let ri = (x * x + y * y).sqrt().to_bits();
    const BS: i32 = 2;
    let mut rm = ri & (!0u64 >> 12);
    let mut re = (ri >> 52) as i32 - 0x3ff;
    rm |= 1 << 52;
    for _ in 0..3 {
        if rm == 1 << 52 {
            rm = !0u64 >> 11;
            re -= 1;
        } else {
            rm -= 1;
        }
    }
    bm <<= BS;
    let mut m2 = bm.wrapping_mul(bm);
    let de = be - le;
    let ls = BS - de;
    if ls >= 0 {
        lm <<= ls;
        m2 = m2.wrapping_add(lm.wrapping_mul(lm));
    } else {
        let lm2 = u128::from(lm) * u128::from(lm);
        let ls = ls * 2;
        // since ls < 0, the shift by -ls is legitimate
        m2 = m2.wrapping_add((lm2 >> -ls) as u64);
        m2 |= u64::from(lm2 << (128 + ls) != 0);
    }
    let k = (BS + re) as u32;
    let mut d: i64;
    loop {
        rm += 1 + u64::from(rm >= 1 << 53);
        let tm = rm << k;
        let rm2 = tm.wrapping_mul(tm);
        d = m2.wrapping_sub(rm2) as i64;
        if d <= 0 {
            break;
        }
    }
    // the C restores the flags of its square root where the result is exact
    if F::ON && d != 0 {
        flags.raise(Status::INEXACT);
    }
    if d != 0 {
        match R::MODE {
            RoundingMode::Nearest => {
                let tm = (rm << k) - (1u64 << (k - u32::from(rm <= 1 << 53)));
                d = m2.wrapping_sub(tm.wrapping_mul(tm)) as i64;
                if d != 0 {
                    rm = rm.wrapping_add((d >> 63) as u64);
                } else {
                    rm -= rm & (1u64 << (1 - u32::from(rm <= 1 << 53)));
                }
            }
            // rm is the least candidate above the root: upward keeps it
            RoundingMode::Upward => {}
            RoundingMode::Downward | RoundingMode::TowardZero => {
                rm -= 1u64 << u32::from(rm > 1 << 53);
            }
        }
    }
    if rm >= 1 << 53 {
        rm >>= 1;
        re += 1;
    }
    let e = (be - 1 + re) as i64;
    f64::from_bits(((e << 52) as u64).wrapping_add(rm))
}

#[cfg(test)]
mod tests;
