// Correctly-rounded power function for binary32 values.
//
// Copyright (c) 2022-2025 Alexei Sibidanov and Paul Zimmermann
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
// ExNative translated this file into Rust from src/binary32/pow/powf.c of CORE-MATH at the revision pinned in flake.nix.
// Source map: `accurate` is `as_powf_accurate2` of the C, with the mode of `fesetround` as the type `R` and the flags recorded in `F` (the C's `set_flag(flag)` of an exact result clears them); `is_exact` is the C's function of that name, with the integers as the C has them and the perfect-square test (the C's `roundf(sqrtf(m))` squared) done in integers. The tables are in accurate_tables.rs.

//! The accurate path of `powf` (`as_powf_accurate2`) and the test of the cases whose result is
//! exact (`is_exact`).

use super::accurate_tables::{CE2, CH, XMAX};
use super::{isint, isodd};
use crate::round_ties_even;
use crate::rounding::dd_pair::{muldd, mulddd, polydd};
use crate::rounding::ops::{add, div, fma, mul, sub};
use crate::rounding::record::{Flags, convert_flags};
use crate::rounding::{Rounding, to_f32};
use crate::status::Status;

/// The exponent and the (odd) significand of a float: `m * 2^e` with `m` odd, for a finite
/// nonzero float (the C's block of `is_exact`, which counts the subnormal exponent as -149).
fn odd_significand(bits: u32) -> (u32, i32) {
    let mut m = bits & 0x7f_ffff;
    let mut e = ((bits << 1) >> 24) as i32 - 0x96;
    if e >= -149 {
        m |= 0x80_0000;
    } else {
        // subnormal numbers
        e += 1;
    }
    let t = m.trailing_zeros();
    (m >> t, e + t as i32)
}

/// Whether `m * m` is `s * s` for an integer `s`, and that `s`: the perfect-square test of the
/// C (`s = roundf(sqrtf(m))`, then `s*s != m`). A perfect square gives its root in every
/// rounding mode (the root is exact); any other `m` fails the test in every mode.
pub(super) fn exact_root(m: u32) -> Option<u32> {
    let s = m.isqrt();
    (s * s == m).then_some(s)
}

/// `is_exact` of the C: whether `x^y` is exactly a float (called where the fast path cannot
/// decide, for `x` and `y` finite and nonzero, `x` not 1).
pub(super) fn is_exact(x: f32, y: f32) -> bool {
    let (v, w) = (x.to_bits(), y.to_bits());
    // All cases such that x^y might be exact are: |x| = 1, y an integer with 0 <= y <= 15,
    // y < 0 with x = 1 or x = 2^e and |y| = n*2^-k with 2^k dividing e, y > 0 with y = n*2^f,
    // -4 <= f <= -1 and 1 <= n <= 15: in the last three the low 16 bits of y are zero.
    if (v << 1) != 0x7f00_0000 && (w << 16) != 0 {
        return false;
    }
    if (v << 1) == 0x7f00_0000 {
        return true;
    }
    if y >= 0.0 && isint(y) {
        let (m, e) = odd_significand(v);
        if y == 0.0 || y == 1.0 {
            return true;
        }
        if m == 1 {
            // y * e in the C is a float product; the values near -149 and 128 are exact
            let product = f64::from(y) * f64::from(e);
            return (-149.0..128.0).contains(&product);
        }
        // now for 15 < y it cannot be exact
        if 15.0 < y {
            return false;
        }
        let y_int = y as i32;
        if m > XMAX[y_int as usize] {
            return false;
        }
        // |x^y| = m^y * 2^(e*y); the C counts the significant bits of m (not of m^y) here
        let t = 32 - m.leading_zeros() as i32;
        let ez = e.wrapping_mul(y_int).wrapping_add(t);
        if ez <= -149 || 128 < ez {
            return false;
        }
        // since m is odd, x^y is an odd multiple of 2^(e*y)
        return e.wrapping_mul(y_int) >= -149;
    }
    // |y| = n*2^f with n odd, |x| = m*2^e with m odd
    let (n, f) = odd_significand(w);
    let (mut m, mut e) = odd_significand(v);
    if y < 0.0 {
        // x^y might be exact only for y = -n*2^f with f >= 0, or f < 0 if x = 2^e with 2^(-f)
        // dividing e (the C's shifts by a count of 32 or more act as the hardware's: mod 32)
        if m != 1 {
            return false;
        }
        let ez = if f >= 0 {
            let shifted = if e >= 0 {
                -(e.wrapping_shl(f as u32))
            } else {
                (-e).wrapping_shl(f as u32)
            };
            shifted.wrapping_mul(n as i32)
        } else {
            // y = -n*2^f thus k = -f
            let t = (e as u32).trailing_zeros() as i32;
            if -f > t {
                return false; // 2^k does not divide e
            }
            ((-e) >> (-f)).wrapping_mul(n as i32)
        };
        return (-149..128).contains(&ez);
    }
    // now y > 0, y is not an integer, y = n*2^f with n odd and f < 0: x must be an exact
    // (2^k)th power with k = -f; try to extract a square from m*2^e, k times
    let mut f = f;
    while f != 0 {
        f += 1;
        if e & 1 != 0 {
            return false;
        }
        e /= 2;
        match exact_root(m) {
            Some(s) => m = s,
            None => return false,
        }
    }
    // Now |x^y| = (m*2^e)^n with m, n odd integers; for 15 < n it cannot be exact, unless m = 1
    if m > 1 {
        if 15 < n {
            return false;
        }
        if m > XMAX[n as usize] {
            return false;
        }
    }
    // |x^y| = m^n * 2^(e*n) with m odd
    let mut my = m;
    let mut n0 = n;
    while n0 > 1 {
        n0 -= 1;
        my = my.wrapping_mul(m);
    }
    let t = 32 - my.leading_zeros() as i32;
    let en = e.wrapping_mul(n as i32);
    // x^y is an odd multiple of 2^(e*n): e*n >= -149, and e*n + t <= 128
    -149 <= en && en.wrapping_add(t) <= 128
}

/// `as_powf_accurate2` of the C: the double-double evaluation, for the arguments whose result
/// the fast path cannot decide. Clears the flags where the result is exact.
#[cold]
#[inline(never)]
pub(super) fn accurate<R: Rounding, F: Flags>(x0: f32, y0: f32, flags: &mut F) -> f32 {
    let exact = is_exact(x0, y0);
    let y = f64::from(y0);
    let t = f64::from(x0).to_bits();
    let mut e = ((t >> 52) & 0x7ff) as i32 - 0x3ff;
    let xsgn = t >> 63 != 0;
    let mut t = t & (!0u64 >> 12);
    let k = t > 0x6a09e667f3bcd;
    e += i32::from(k);
    t |= 0x3ffu64 << 52;
    let x = f64::from_bits(t);
    let o = if k { 2.0 } else { 1.0 };
    let xm = sub::<R>(x, o);
    let xp = add::<R>(x, o);
    let mut zh = div::<R>(xm, xp);
    let mut zl = div::<R>(fma::<R>(zh, -xp, xm), xp);
    let (z2h, z2l) = muldd::<R>(zh, zl, zh, zl);
    let (z2h, z2l) = polydd::<R>(z2h, z2l, &CH);
    (zh, zl) = muldd::<R>(zh, zl, z2h, z2l);
    (zh, zl) = mulddd::<R>(zh, zl, y);
    let ey = mul::<R>(f64::from(e), y);
    let eh = add::<R>(ey, zh);
    let el = add::<R>(add::<R>(sub::<R>(ey, eh), zh), zl);
    let ee = round_ties_even(eh);
    let eh = sub::<R>(eh, ee);
    let (mut eh, el) = polydd::<R>(eh, el, &CE2);
    let r = f64::from_bits(((0x3ff + ee as i64) as u64) << 52);
    let mut lh = eh.to_bits();
    if ((!exact && lh & 0xfff_ffff == 0) || (exact && (lh.wrapping_add(1) & 0xfff_ffff) <= 2))
        && el.abs() > f64::from_bits(0x3a40_0000_0000_0000)
    {
        // 0x1p-91
        if el < 0.0 {
            lh = lh.wrapping_sub(1);
        } else {
            lh = lh.wrapping_add(1);
        }
        eh = f64::from_bits(lh);
    }
    // eh*r.f: a power of two in the normal range, exact
    eh *= r;
    if xsgn && isodd(y0) {
        eh = -eh;
    }
    if exact {
        // set_flag(flag): the flags of the entry of the call, none raised by it
        flags.clear();
    } else if F::ON {
        flags.raise(Status::INEXACT | convert_flags::<R>(eh));
    }
    to_f32::<R>(eh)
}
