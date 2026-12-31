// Correctly-rounded compound function for binary32 values.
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
// ExNative translated this file into Rust from src/binary32/compound/compoundf.c of CORE-MATH at the revision pinned in flake.nix.
// Source map: `compoundf_in` is `cr_compoundf` (without `errno`, with the C's reads and restores of the status word replaced by the recorder of flags `F`: see `status.rs`), with the mode of `fesetround` as the type `R`; `special` is `as_compoundf_special`; `log2p1` is `_log2p1` and `p1` its polynomial; `exp2_1` and `q1` are the C's of those names. The accurate path (`accurate_path`, `exp2_2`, `log2p1_accurate`, `p2`, `q2`, `is_exact_or_midpoint` and the helpers `fast_two_sum`, `a_mul`, `s_mul` and `d_mul`) is in accurate.rs; the tables are in tables.rs and accurate_tables.rs. Rounding modes (`compoundf_with`): the C computes in double and returns a float, so every operation of it is directed under `fesetround`, and the port emulates each one in the mode (`src/rounding/ops.rs`: sums, products and fused multiply-adds), converts to float in the mode (`to_f32`) and does the C's float operations in the mode (`mul32`, `add32`); the only plain operations are the differences that the C's own comments show exact (`t - k` for k the nearest integer, `r - exp2_T[i]`), the product of a float by itself and by 0.5 (`xd*xd*0.5`), and the scalings by a power of two that stay in the normal range.

//! Correctly rounded `(1 + x)^y` of two binary32 values.

mod accurate;
mod accurate_tables;
mod status;
mod tables;

pub use status::compoundf_status;

use crate::nan::{DEFAULT_NAN32, quieted_of_two32};
use crate::round_ties_even;
use crate::rounding::ops::{add, fma, mul, sub};
use crate::rounding::record::{Flags, convert_flags};
use crate::rounding::{
    Downward, Nearest, Rounding, RoundingMode, TowardZero, Upward, add32, mul32, to_f32,
};
use crate::status::Status;
use tables::{EXP2_T, EXP2_U, INV, LOG2INV, P1, Q1};

/// `compoundf(x, y)` correctly rounded to nearest (`cr_compoundf` of CORE-MATH):
/// [`compoundf_with`] with [`Nearest`](crate::Nearest).
pub fn compoundf(x: f32, y: f32) -> f32 {
    compoundf_in::<Nearest, ()>(x, y, &mut ())
}

/// Compute `(1 + x)^y` in rounding mode `R` without changing the hardware mode.
/// Overflow gives positive infinity or the largest finite float. Tiny results
/// can round to zero, a subnormal or the least normal float.
///
/// For ten known pairs where the pinned C implementation exits in directed
/// modes, the port uses an exactly representable power to choose the result.
/// If the rounding test fails and that argument does not apply, the port
/// returns the lower endpoint. Correct rounding in that case is unproved.
/// No such pair is known. See [`compoundf_status`] for flags and special
/// cases.
pub fn compoundf_with<R: Rounding>(x: f32, y: f32) -> f32 {
    // One function for each mode, each a copy of the body with the mode folded
    // in, so that `compoundf` keeps the code of the C's round-to-nearest function.
    match R::MODE {
        RoundingMode::Nearest => compoundf(x, y),
        RoundingMode::Upward => compoundf_upward(x, y),
        RoundingMode::Downward => compoundf_downward(x, y),
        RoundingMode::TowardZero => compoundf_toward_zero(x, y),
    }
}

#[inline(never)]
fn compoundf_upward(x: f32, y: f32) -> f32 {
    compoundf_in::<Upward, ()>(x, y, &mut ())
}

#[inline(never)]
fn compoundf_downward(x: f32, y: f32) -> f32 {
    compoundf_in::<Downward, ()>(x, y, &mut ())
}

#[inline(never)]
fn compoundf_toward_zero(x: f32, y: f32) -> f32 {
    compoundf_in::<TowardZero, ()>(x, y, &mut ())
}

/// `INVLOG2` of the C: 1/log(2) rounded.
const INVLOG2: f64 = f64::from_bits(0x3ff7_1547_652b_82fe);

/// The 2^52 that the exponent field of a double steps by (`0x10000000000000ll` of the C).
const ONE_EXPONENT: i64 = 0x10_0000_0000_0000;

/// Whether the bits are those of a signaling NaN (`is_signalingf` of the C).
#[inline(always)]
fn is_signaling(x: f32) -> bool {
    let bits = x.to_bits();
    bits & 0x7fff_ffff > 0x7f80_0000 && bits & (1 << 22) == 0
}

/// `as_compoundf_special` of the C: called for `x <= -1`, or `x` a zero, an infinity or a NaN, or
/// `y` a zero, an infinity or a NaN.
#[cold]
#[inline(never)]
fn special<F: Flags>(x: f32, y: f32, flags: &mut F) -> f32 {
    let (nx, ny) = (x.to_bits(), y.to_bits());
    let (ax, ay) = (nx << 1, ny << 1);
    let mone = (-1.0f32).to_bits();
    if ax == 0 || ay == 0 {
        // x or y is 0
        if ax == 0 {
            // compound(0,y) = 1 except for y = sNaN
            if is_signaling(y) {
                flags.raise(Status::INVALID);
                return quieted_of_two32(x, y);
            }
            return 1.0;
        }
        // compound (x, 0)
        if is_signaling(x) {
            flags.raise(Status::INVALID);
            return quieted_of_two32(x, y);
        }
        if x < -1.0 {
            flags.raise(Status::INVALID);
            return DEFAULT_NAN32; // rule (g)
        }
        return 1.0; // rule (a)
    }
    if ay >= 0xff << 24 {
        // y = Inf/NaN (the case x = 0 was already checked above)
        if ax > 0xff << 24 {
            // x = NaN
            if is_signaling(x) || is_signaling(y) {
                flags.raise(Status::INVALID);
            }
            return quieted_of_two32(x, y);
        }
        if ay == 0xff << 24 {
            // y = +/-Inf
            if nx > mone {
                flags.raise(Status::INVALID);
                return DEFAULT_NAN32; // rule (g)
            }
            let sy = ny >> 31;
            if nx == mone {
                return if sy == 0 { 0.0 } else { -y }; // rules (c) and (b)
            }
            if x < 0.0 {
                return if sy == 0 { 0.0 } else { -y };
            }
            if x > 0.0 {
                return if sy != 0 { 0.0 } else { y };
            }
            return 1.0;
        }
        // y = NaN
        if is_signaling(y) {
            flags.raise(Status::INVALID);
        }
        return quieted_of_two32(x, y);
    }
    // since we can't have -1 < x < 0, the following test is enough
    if nx >= 0xff << 23 {
        // x is Inf, NaN or <= -1
        if ax == 0xff << 24 {
            // x is +Inf or -Inf
            if nx >> 31 != 0 {
                flags.raise(Status::INVALID);
                return DEFAULT_NAN32; // x = -Inf, rule (g)
            }
            // (1 + Inf)^y = +Inf for y > 0, +0 for y < 0 (1/x = +0, exact)
            return if ny >> 31 != 0 { 0.0 } else { x };
        }
        if ax > 0xff << 24 {
            // x is NaN
            if is_signaling(x) {
                flags.raise(Status::INVALID);
            }
            return quieted_of_two32(x, y);
        }
        if nx > mone {
            flags.raise(Status::INVALID);
            return DEFAULT_NAN32; // x < -1.0: rule (g)
        }
        // now x = -1
        if ny >> 31 != 0 {
            // y < 0: 1.0f/0.0f
            flags.raise(Status::DIVIDE_BY_ZERO);
            return f32::INFINITY;
        }
        return 0.0;
    }
    0.0
}

/// `p1` of the C: for |z| <= 1/64, an approximation of log2(1+z).
#[inline(always)]
fn p1<R: Rounding>(z: f64) -> f64 {
    let p = &P1;
    let z2 = mul::<R>(z, z);
    let mut c5 = fma::<R>(p[6], z, p[5]);
    let c3 = fma::<R>(p[4], z, p[3]);
    let mut c1 = fma::<R>(p[2], z, p[1]);
    let z4 = mul::<R>(z2, z2);
    c5 = fma::<R>(p[7], z2, c5);
    c1 = fma::<R>(c3, z2, c1);
    c1 = fma::<R>(c5, z4, c1);
    mul::<R>(z, c1)
}

/// `_log2p1` of the C: for -1 < x < 2^128, an approximation of log2(1+x) with relative error
/// bounded by 2^-47.997.
#[inline(always)]
fn log2p1<R: Rounding>(x: f64) -> f64 {
    // 1+x is exact for x < 2^53 here; for larger x the sum is rounded in the mode
    let u = add::<R>(1.0, x);
    let mut v = u.to_bits();
    let m = v & 0xf_ffff_ffff_ffff;
    let e = (v >> 52) as i64 - 0x3ff + i64::from(m >= 0x6a09e667f3bcd);
    // 2^e/sqrt(2) < u < 2^e*sqrt(2), with -29 <= e <= 128
    v = v.wrapping_sub((e * ONE_EXPONENT) as u64);
    let t = f64::from_bits(v);
    // u = 2^e*t with 1/sqrt(2) < t < sqrt(2); add 2 so that the sum is in the binade [2, 4)
    let v = add::<R>(t, 2.0).to_bits();
    let i = ((v >> 45) - 0x2002d) as usize; // 0 <= i <= 45
    let r = INV[i];
    let z = fma::<R>(r, t, -1.0); // exact, -1/64 <= z <= 1/64
    let p = p1::<R>(z);
    add::<R>(e as f64, add::<R>(LOG2INV[i][0], p))
}

/// `q1` of the C: for |z| <= 2^-6, an approximation of 2^z.
#[inline(always)]
fn q1<R: Rounding>(z: f64) -> f64 {
    let q = &Q1;
    let z2 = mul::<R>(z, z);
    let c3 = fma::<R>(q[4], z, q[3]);
    let c0 = fma::<R>(q[1], z, q[0]);
    let c2 = fma::<R>(c3, z, q[2]);
    fma::<R>(c2, z2, c0)
}

/// `exp2_1` of the C: the correct rounding of 2^t in the mode if the rounding test of the fast
/// path decides it, with the double whose conversion raised the flags of the call, and `None`
/// otherwise. `t` approximates `y*log2(1+x)` with absolute error < 2^-40.680, with
/// 0x1.7154759a0df53p-24 <= |t| <= 150.
#[inline(always)]
fn exp2_1<R: Rounding>(t: f64) -> Option<(f32, f64, f64)> {
    let k = round_ties_even(t); // 0 <= |k| <= 150
    // r = t - k: the difference of a double and the integer nearest to it, exact
    let mut r = t - k;
    // add 2^-6 (3.015625 = 3 + 2^-6) so that i is rounded to nearest
    let v = add::<R>(3.015625, r).to_bits(); // 2.5 <= v <= 3.5015625
    let i = ((v >> 46) - 0x10010) as usize; // 0 <= i <= 32
    // r is near (i-16)/2^5: the difference is exact
    r -= EXP2_T[i];
    // now |r| <= 2^-6: 2^t = 2^k * exp2_U[i][0] * 2^r
    let scaled = mul::<R>(EXP2_U[i][0], q1::<R>(r)).to_bits();
    // scale v by 2^k
    let v = f64::from_bits(scaled.wrapping_add((k as i64 * ONE_EXPONENT) as u64));
    // in case of potential underflow, we defer to the accurate path
    if v < f64::from_bits(0x3810_0000_0000_08e2) {
        return None;
    }
    // err = 0x1.1dp-41 scaled by 2^k too
    let err =
        f64::from_bits(0x3d61_d000_0000_0000u64.wrapping_add((k as i64 * ONE_EXPONENT) as u64));
    let (low, high) = (sub::<R>(v, err), add::<R>(v, err));
    let (lb, rb) = (to_f32::<R>(low), to_f32::<R>(high));
    if lb != rb {
        return None; // rounding test failed
    }
    Some((lb, low, high))
}

/// The body of `cr_compoundf` with the rounding mode `R`, recording the flags the C raises in
/// `flags`.
#[inline(always)]
fn compoundf_in<R: Rounding, F: Flags>(x: f32, y: f32, flags: &mut F) -> f32 {
    let mone = (-1.0f32).to_bits();
    let (nx, ny) = (x.to_bits(), y.to_bits());
    if nx >= mone {
        return special(x, y, flags); // x <= -1
    }
    // now x > -1
    let (ax, ay) = (nx << 1, ny << 1);
    if ax == 0 || ax >= 0xff << 24 || ay == 0 || ay >= 0xff << 24 {
        // x = +-0 || x = +-inf/nan || y = +-0 || y = +-inf/nan
        return special(x, y, flags);
    }
    let (xd, yd) = (f64::from(x), f64::from(y));
    let l = if ax < 0x6200_0000 {
        // |x| < 2^-29: x - x^2/2, where x*x is exact (a float's square) and so is (x*x)*0.5
        let t = sub::<R>(xd, xd * xd * 0.5);
        mul::<R>(INVLOG2, t)
    } else {
        log2p1::<R>(xd)
    };
    // l approximates log2(1+x) with relative error < 2^-47.997, and 2^-149 <= |l| < 128
    let t = mul::<R>(l, yd);
    let tb = t.to_bits();
    // detect overflow/underflow
    if tb << 1 >= 0x406u64 << 53 {
        // |t| >= 128
        if tb >= 0x3018bu64 << 46 {
            // t <= -150
            flags.raise(Status::UNDERFLOW | Status::INEXACT);
            let small = f32::from_bits(0x0080_0000);
            return mul32::<R>(small, small);
        } else if tb >> 63 == 0 {
            // t >= 128: overflow
            flags.raise(Status::OVERFLOW | Status::INEXACT);
            let big = f32::from_bits(0x7e80_0000);
            return mul32::<R>(big, big);
        }
    }
    // 2^t rounds to 1 to nearest when |t| <= 0x1.715476af0d4d9p-25
    if tb << 1 <= 0x7cce_2a8e_d5e1_a9b2 {
        flags.raise(Status::INEXACT);
        let tiny = f32::from_bits(0x3280_0000); // 0x1p-26f
        return if tb >> 63 != 0 {
            add32::<R>(1.0, -tiny) // 1.0f - 0x1p-26f
        } else {
            add32::<R>(1.0, tiny)
        };
    }
    let mut midpoint = false;
    let exact = accurate::is_exact_or_midpoint::<R>(x, y, &mut midpoint);
    if let Some((res, low, high)) = exp2_1::<R>(t) {
        if exact && !midpoint {
            flags.clear(); // restore flags
        } else if F::ON {
            flags.raise(Status::INEXACT | convert_flags::<R>(low) | convert_flags::<R>(high));
        }
        return res;
    }
    // the flags are restored: exp2_1 might yield a spurious overflow; fast path failed
    accurate::accurate_path::<R, F>(x, y, exact, flags)
}

#[cfg(test)]
mod tests;
