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
// Source map: `powf_in` is `cr_powf` (without `errno`, with the C's reads and restores of the status word replaced by the recorder of flags `F`: see `status.rs`), with the mode of `fesetround` as the type `R`; `special` is its branches for the special values of the arguments, `isint` and `isodd` are the C's; `accurate` (accurate.rs) is `as_powf_accurate2`, `is_exact` (accurate.rs) is the C's of that name (its `sqrtf` and `roundf` of a perfect-square test are an integer square root: they give the same answer in every mode); `muldd`, `mulddd` and `polydd` are in `src/rounding/dd_pair.rs`. The tables are in tables.rs and accurate_tables.rs. Rounding modes (`powf_with`): the C computes in double and returns a float, so every operation of it is directed under `fesetround`, and the port emulates each one in the mode (`src/rounding/ops.rs`: sums, products, quotients and fused multiply-adds) and converts to float in the mode (`to_f32`, `mul32` for the C's float products of the overflow and underflow branches); the only plain operations are the scalings by a power of two that stay in the normal range (`y *= 16`, `s *= su.f`, `eh *= r.f`), exact in every mode.

//! Correctly rounded power `x^y` of two binary32 values.

mod accurate;
mod accurate_tables;
mod status;
mod tables;

pub(crate) use accurate::is_exact;
pub use status::powf_status;

use crate::nan::{DEFAULT_NAN32, quieted_of_two32};
use crate::rounding::ops::{add, fma, mul, sub};
use crate::rounding::record::{Flags, convert_flags};
use crate::rounding::{
    Downward, Nearest, Rounding, RoundingMode, TowardZero, Upward, mul32, to_f32,
};
use crate::status::Status;
use tables::{C, CE, IX, LIX, TB};

/// `powf(x, y)` correctly rounded to nearest (`cr_powf` of CORE-MATH):
/// [`powf_with`] with [`Nearest`](crate::Nearest).
pub fn powf(x: f32, y: f32) -> f32 {
    powf_in::<Nearest, ()>(x, y, &mut ())
}

/// `powf(x, y)` correctly rounded in the rounding mode `R`: the result of
/// CORE-MATH's `cr_powf` run under `fesetround` of that mode, bit for bit,
/// with the mode chosen by the type `R` and never by the hardware.
///
/// Overflow gives an infinity or the largest finite magnitude, depending
/// on the sign and rounding mode. Tiny results can round to signed zero,
/// a subnormal or the least normal magnitude. A finite negative base and
/// a finite noninteger exponent give the default NaN. See [`powf_status`]
/// for the flags and the special cases involving NaNs, zeros and
/// infinities.
pub fn powf_with<R: Rounding>(x: f32, y: f32) -> f32 {
    // One function for each mode, each a copy of the body with the mode folded
    // in, so that `powf` keeps the code of the C's round-to-nearest function.
    match R::MODE {
        RoundingMode::Nearest => powf(x, y),
        RoundingMode::Upward => powf_upward(x, y),
        RoundingMode::Downward => powf_downward(x, y),
        RoundingMode::TowardZero => powf_toward_zero(x, y),
    }
}

#[inline(never)]
fn powf_upward(x: f32, y: f32) -> f32 {
    powf_in::<Upward, ()>(x, y, &mut ())
}

#[inline(never)]
fn powf_downward(x: f32, y: f32) -> f32 {
    powf_in::<Downward, ()>(x, y, &mut ())
}

#[inline(never)]
fn powf_toward_zero(x: f32, y: f32) -> f32 {
    powf_in::<TowardZero, ()>(x, y, &mut ())
}

/// `isint` of the C: whether the float is an integer.
#[inline(always)]
pub(crate) fn isint(y: f32) -> bool {
    let wy = y.to_bits();
    let ey = ((wy >> 23) & 0xff) as i32 - 127;
    let s = ey + 9;
    if ey >= 0 {
        if s >= 32 {
            return true;
        }
        return wy << s == 0;
    }
    wy << 1 == 0
}

/// `isodd` of the C: whether the float is an odd integer.
#[inline(always)]
pub(crate) fn isodd(y: f32) -> bool {
    let wy = y.to_bits();
    let ey = ((wy >> 23) & 0xff) as i32 - 127;
    let s = ey + 9;
    let mut odd = false;
    if ey >= 0 {
        if s < 32 && wy << s == 0 {
            odd = (wy >> (32 - s)) & 1 != 0;
        }
        if s == 32 {
            odd = wy & 1 != 0;
        }
    }
    odd
}

/// Whether the bits are those of a signaling NaN (`is_signalingf` of the C).
#[inline(always)]
fn is_signaling(x: f32) -> bool {
    let bits = x.to_bits();
    bits & 0x7fff_ffff > 0x7f80_0000 && bits & (1 << 22) == 0
}

/// The branches of the C for the special values of the arguments: `Some(result)` when the
/// result is one of them, with the flags the C raises. `x` and `y` are the float arguments
/// (the C reads them as doubles for the tests: `|x| = 1`, `y = +-0`, `y = 1`, `y` and `x`
/// infinite or NaN, `x` negative or zero).
#[inline(never)]
fn special<F: Flags>(x0: f32, y0: f32, flags: &mut F) -> Option<f32> {
    let (tx, ty) = (x0.to_bits(), y0.to_bits());
    let nan = |bits: u32| bits & 0x7fff_ffff > 0x7f80_0000;
    if tx & 0x7fff_ffff == 0x3f80_0000 {
        // |x| = 1
        if tx >> 31 != 0 {
            // x = -1
            if nan(ty) {
                if is_signaling(y0) {
                    flags.raise(Status::INVALID);
                }
                return Some(quieted_of_two32(y0, y0));
            }
            if isint(y0) {
                return Some(if isodd(y0) { x0 } else { -x0 });
            }
            // (x - x) / (x - x): a NaN, with the exception flag of an invalid operation.
            flags.raise(Status::INVALID);
            return Some(DEFAULT_NAN32);
        }
        if is_signaling(y0) {
            flags.raise(Status::INVALID);
            return Some(quieted_of_two32(x0, y0));
        }
        return Some(x0);
    }
    if ty << 1 == 0 {
        // x^0 = 1 except for x = sNaN
        if is_signaling(x0) {
            flags.raise(Status::INVALID);
            return Some(quieted_of_two32(x0, y0));
        }
        return Some(1.0);
    }
    if ty == 0x3f80_0000 {
        // x^1 = x except for x = sNaN
        if is_signaling(x0) {
            flags.raise(Status::INVALID);
            return Some(quieted_of_two32(x0, y0));
        }
        return Some(x0);
    }
    if ty << 1 >= 0xff << 24 {
        // y is an infinity or a NaN (the case |x| = 1 was already checked)
        if nan(tx) {
            if is_signaling(x0) || is_signaling(y0) {
                flags.raise(Status::INVALID);
            }
            return Some(quieted_of_two32(x0, y0));
        }
        if ty << 1 == 0xff << 24 {
            return Some(if ((tx << 1) < (0x7f << 24)) ^ (ty >> 31 != 0) {
                0.0
            } else {
                f32::INFINITY
            });
        }
        if is_signaling(y0) {
            flags.raise(Status::INVALID);
        }
        return Some(quieted_of_two32(x0, y0));
    }
    if tx >= 0x7f80_0000 {
        // x is an infinity, a NaN or negative
        if tx << 1 == 0xff << 24 {
            // x = +-inf: 1/x0 is +-0, exact
            let x = if isodd(y0) { x0 } else { x0.abs() };
            return Some(if ty >> 31 != 0 {
                if x < 0.0 { -0.0 } else { 0.0 }
            } else {
                x
            });
        }
        if tx << 1 > 0xff << 24 {
            if is_signaling(x0) {
                flags.raise(Status::INVALID);
            }
            return Some(quieted_of_two32(x0, x0));
        }
        if tx > 0x7f80_0000 && !isint(y0) && tx << 1 != 0 {
            // (x - x) / (x - x): a NaN, with the exception flag of an invalid operation.
            flags.raise(Status::INVALID);
            return Some(DEFAULT_NAN32);
        }
    }
    if tx << 1 == 0 {
        // x = +0 or -0
        if ty >> 31 != 0 {
            // y < 0: 1/(+-0) is an infinity, with the flag of a division by zero
            flags.raise(Status::DIVIDE_BY_ZERO);
            return Some(if isodd(y0) && tx >> 31 != 0 {
                f32::NEG_INFINITY
            } else {
                f32::INFINITY
            });
        }
        return Some(if isodd(y0) && tx >> 31 != 0 {
            -0.0
        } else {
            0.0
        });
    }
    None
}

/// The body of `cr_powf` with the rounding mode `R`, recording the flags the C raises in `flags`.
#[inline(always)]
fn powf_in<R: Rounding, F: Flags>(x0: f32, y0: f32, flags: &mut F) -> f32 {
    let (tx, ty) = (x0.to_bits(), y0.to_bits());
    // The arguments that are not finite and positive normal-range numbers: |x| = 1, y = 0, y = 1,
    // an infinity or a NaN, a zero or a negative x.
    if (tx & 0x7fff_ffff == 0x3f80_0000
        || ty << 1 == 0
        || ty == 0x3f80_0000
        || ty << 1 >= 0xff << 24
        || tx >= 0x7f80_0000
        || tx << 1 == 0)
        && let Some(result) = special::<F>(x0, y0, flags)
    {
        return result;
    }
    let xsgn = tx >> 31 != 0;
    let (x, mut y) = (f64::from(x0), f64::from(y0));
    let tx = x.to_bits();
    let m = tx & (!0u64 >> 12);
    let mut e = ((tx >> 52) & 0x7ff) as i32 - 0x3ff;
    let j = ((m + (1u64 << 46)) >> 47) as usize;
    e += i32::from(j > 13);
    let xd = f64::from_bits(m | 0x3ffu64 << 52);
    let mut z = fma::<R>(xd, IX[j], -1.0);
    let z2 = mul::<R>(z, z);
    let z4 = mul::<R>(z2, z2);
    let c6 = add::<R>(C[6], mul::<R>(z, C[7]));
    let mut c4 = add::<R>(C[4], mul::<R>(z, C[5]));
    let c2 = add::<R>(C[2], mul::<R>(z, C[3]));
    let mut c0 = add::<R>(C[0], mul::<R>(z, C[1]));
    c0 = add::<R>(c0, mul::<R>(z2, c2));
    c4 = add::<R>(c4, mul::<R>(z2, c6));
    c0 = add::<R>(c0, mul::<R>(z4, c4));
    let l = sub::<R>(mul::<R>(z, c0), LIX[j][1]);
    // y*16: a power of two on a float, exact
    y *= 16.0;
    let zt = mul::<R>(sub::<R>(f64::from(e), LIX[j][0]), y);
    z = add::<R>(mul::<R>(l, y), zt);
    if z > 2048.0 {
        // the C's `copysignf(0x1p127f, x0)*0x1p127f` for an odd y, else `0x1p127f*0x1p127f`
        flags.raise(Status::OVERFLOW | Status::INEXACT);
        let big = f32::from_bits(0x7f00_0000);
        return mul32::<R>(if isodd(y0) { big.copysign(x0) } else { big }, big);
    }
    if z < -2400.0 {
        flags.raise(Status::UNDERFLOW | Status::INEXACT);
        let small = f32::from_bits(0x0080_0000);
        return mul32::<R>(if isodd(y0) { small.copysign(x0) } else { small }, small);
    }
    if z.abs() < f64::from_bits(0x3e50_0000_0000_0000) {
        // |z| < 0x1p-26
        flags.raise(Status::INEXACT);
        return to_f32::<R>(add::<R>(1.0, z));
    }
    let ia = z.floor();
    let h = fma::<R>(l, y, sub::<R>(zt, ia));
    let il = ia as i64;
    let jl = il & 0xf;
    let el = (il - jl) >> 4;
    // s*2^el: a power of two scaling in the normal range (el >= -150), exact
    let s = TB[jl as usize] * f64::from_bits(((el + 0x3ff) as u64) << 52);
    let h2 = mul::<R>(h, h);
    let mut c0 = add::<R>(CE[0], mul::<R>(h, CE[1]));
    let c2 = add::<R>(CE[2], mul::<R>(h, CE[3]));
    let c4 = add::<R>(CE[4], mul::<R>(h, CE[5]));
    c0 = add::<R>(c0, mul::<R>(h2, add::<R>(c2, mul::<R>(h2, c4))));
    let w = mul::<R>(s, h);
    let rr = add::<R>(s, mul::<R>(w, c0));
    // with off=467, fails for x,y=0x1.fd12b4p-1,-0x1.d0b058p+13 and RNDZ
    const OFF: u64 = 468;
    if (rr.to_bits().wrapping_add(OFF) & 0xfff_ffff) <= 2 * OFF {
        return accurate::accurate::<R, F>(x0, y0, flags);
    }
    let rr = if xsgn && isodd(y0) { -rr } else { rr };
    if F::ON {
        flags.raise(Status::INEXACT | convert_flags::<R>(rr));
    }
    to_f32::<R>(rr)
}

#[cfg(test)]
mod tests;
