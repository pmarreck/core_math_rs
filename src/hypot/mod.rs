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
// Source map: `fasttwosum` is hypot.c lines 74-79 (inline); `cr_hypot` is lines 221-288, here `hypot_in`, with `get_flags` and `set_flags` (lines 41-56, 85-139) replaced by the flags of `status.rs`, and `errno` dropped; the cold paths are in `accurate.rs`. Rounding modes (`hypot_with`): the fast path stays in round-to-nearest; where the C computes `fma(0x1p-27, v, u)` for a far smaller `v` (line 256) the result is `u` or, upward, the double after it (the product is less than half an ulp of `u`; tests/proofs/hypot_far); its final sum (line 277) is rounded in the mode from the round-to-nearest pair (`th`, `tl`) where `round_pair_scaled` settles it, and by the C's own test (`fasttwosum` and the tests of line 281, each operation in the mode, `c_test`) where it does not; the overflow (line 212) is `overflow`.

//! Correctly rounded Euclidean distance `sqrt(x^2 + y^2)` of two binary64
//! values.

mod accurate;
mod status;

pub use status::{hypot_status, hypot_with};

use crate::fma::fma;
use crate::nan::quieted_of_two;
use crate::rounding::{Nearest, Rounding, RoundingMode, overflow, round_pair_scaled, round_sum};
use crate::status::Status;
use accurate::{as_hypot_denorm, as_hypot_hard};
use status::Flags;

/// The correctly rounded `sqrt(x^2 + y^2)` (`cr_hypot` of CORE-MATH) of two
/// binary64 values, rounded to nearest: [`hypot_with`] with [`Nearest`].
///
/// An infinity gives `+inf` even with a quiet NaN as the other argument; a
/// NaN gives a NaN otherwise; the exact results (`hypot(3, 4) = 5`) are the
/// doubles themselves, and a result beyond the largest double is `+inf`.
pub fn hypot(x: f64, y: f64) -> f64 {
    hypot_in::<Nearest, ()>(x, y, &mut ())
}

/// The bits of the exponent field of a double.
const EXPONENT: u64 = 0x7ff << 52;

/// Whether the bits are those of a signaling NaN.
#[inline(always)]
fn is_signaling(bits: u64) -> bool {
    bits & EXPONENT == EXPONENT && bits & (!0u64 >> 12) != 0 && bits & (1 << 51) == 0
}

/// The double after `s` toward positive infinity, for a positive finite `s`.
#[inline(always)]
fn next_up(s: f64) -> f64 {
    f64::from_bits(s.to_bits() + 1)
}

/// The C's rounding test on the sum of `th` and `tl`, each operation rounded in
/// the mode `R` as the C's under `fesetround`: `fasttwosum(th, tl)`, then the
/// tests of the exponent of the remainder against that of the sum. The
/// result is the sum when the C does not call its exact path.
#[inline(always)]
fn c_test<R: Rounding>(th: f64, tl: f64) -> Option<f64> {
    // fasttwosum(th, tl)
    let s = round_sum::<R>(th, tl);
    let z = round_sum::<R>(s, -th);
    let tl = round_sum::<R>(tl, -z);
    let ex = s.to_bits() & EXPONENT;
    let ey = tl.abs().to_bits();
    let aidr = ey.wrapping_add(0x3fe << 52).wrapping_sub(ex);
    let mid = aidr.wrapping_sub(0x3c90000000000000).wrapping_add(16) >> 5;
    let midm = aidr.wrapping_sub(0x3c80000000000000).wrapping_add(16) >> 5;
    let hard = mid == 0 || midm == 0 || !(0x39b0000000000000..=0x3c9fffffffffff80).contains(&aidr);
    (!hard).then_some(s)
}

/// The C's own test in a directed mode, where the fast test declined: out of
/// line and cold, as it is run for a few results in a thousand.
#[inline(never)]
#[cold]
fn declined<R: Rounding>(th: f64, tl: f64) -> Option<f64> {
    c_test::<R>(th, tl)
}

/// `x + y` of the C for absolute values of which one is an infinity or a NaN:
/// a NaN argument is the result with the NaN bits of the NaN rule (a
/// signaling NaN before a quiet one, else the first, quieted: src/nan.rs); two
/// infinities, and an infinity beside a number, give `+inf`.
#[inline(never)]
#[cold]
fn infinity_or_nan(x: f64, y: f64) -> f64 {
    let nan = |value: f64| value.to_bits() & !(1 << 63) > EXPONENT;
    if nan(x) || nan(y) {
        quieted_of_two(x, y)
    } else {
        x.abs() + y.abs()
    }
}

/// The C's `fma(0x1p-27, v, u)` where the exponents of `u >= v > 0` differ by
/// more than 27: `v` is less than 2^-27 `u`, so the product is positive and
/// less than half an ulp of `u`, and the sum is `u`, or upward the double
/// after it (the infinity after the largest finite one). The lemmas
/// tests/proofs/hypot_far_*.smt2 prove it, in each directed mode, against the
/// fused multiply-add for every such pair.
#[inline(always)]
pub(crate) fn far<R: Rounding>(u: f64, v: f64) -> f64 {
    match R::MODE {
        RoundingMode::Nearest => fma(f64::from_bits(0x3e40000000000000), v, u),
        RoundingMode::Upward => next_up(u),
        RoundingMode::Downward | RoundingMode::TowardZero => u,
    }
}

/// The body of `cr_hypot` for the rounding mode `R`, recording its flags
/// in `flags` (`()` records nothing).
#[inline(always)]
fn hypot_in<R: Rounding, F: Flags>(x: f64, y: f64, flags: &mut F) -> f64 {
    let (xi, yi) = (x.to_bits(), y.to_bits());
    let (x_argument, y_argument) = (x, y);
    let mut ex = xi & EXPONENT;
    let mut ey = yi & EXPONENT;
    let (x, y) = (x.abs(), y.abs());
    if ex == EXPONENT || ey == EXPONENT {
        // Either x or y is NaN or Inf
        let (wx, wy, wm) = (xi << 1, yi << 1, EXPONENT << 1);
        let ninf = (wx == wm) ^ (wy == wm);
        let nqnn = ((wx >> 52) == 0xfff) ^ ((wy >> 52) == 0xfff);
        // ninf is 1 when only one of x and y is +/-Inf, nqnn when only one of
        // them is a quiet NaN. IEEE 754 says that hypot(+/-Inf, qNaN) =
        // hypot(qNaN, +/-Inf) = +Inf.
        if ninf && nqnn {
            return if wx == wm { x * x } else { y * y };
        }
        if F::ON && (is_signaling(xi) || is_signaling(yi)) {
            flags.raise(Status::INVALID);
        }
        return infinity_or_nan(x_argument, y_argument);
    }
    // now both x and y are finite (neither NaN nor Inf)
    let (u, v) = if x > y { (x, y) } else { (y, x) };
    let mut xd = u.to_bits();
    let mut yd = v.to_bits();
    ey = yd;
    if ey >> 52 == 0 {
        // y is subnormal
        if ey == 0 {
            return f64::from_bits(xd);
        }
        ex = xd;
        if ex >> 52 == 0 {
            // x is subnormal too: we can't have x = 0 here since then y = 0
            // because 0 <= y <= x, and the case y = 0 was tested above
            return as_hypot_denorm::<R, F>(ex, ey, flags);
        }
        let nz = ey.leading_zeros();
        ey <<= nz - 11;
        ey &= !0u64 >> 12;
        ey = ey.wrapping_sub(u64::from(nz - 12) << 52);
        yd = ey;
    }
    let de = xd.wrapping_sub(yd);
    if de > (27u64 << 52) {
        let r = far::<R>(u, v);
        if F::ON {
            flags.raise(Status::INEXACT);
            if r.is_infinite() {
                flags.raise(Status::OVERFLOW);
            }
        }
        return r;
    }
    let off = (0x3ffu64 << 52).wrapping_sub(xd & EXPONENT);
    xd = xd.wrapping_add(off);
    yd = yd.wrapping_add(off);
    let (x, y) = (f64::from_bits(xd), f64::from_bits(yd));
    let x2 = x * x;
    let dx2 = fma(x, x, -x2);
    let y2 = y * y;
    let dy2 = fma(y, y, -y2);
    let r2 = x2 + y2;
    let ir2 = 0.5 / r2;
    let dr2 = ((x2 - r2) + y2) + (dx2 + dy2);
    let th = r2.sqrt();
    let rsqrt = th * ir2;
    let dz = dr2 - fma(th, th, -r2);
    let tl = rsqrt * dz;
    // The C's rounding test decides whether th + tl is too close to a midpoint
    // of two doubles (`mid`, `midm`: the midpoint above and below a power of
    // two), to a double (`aidr < ...`), or off the range (`aidr > ...`).
    // The exact path takes those results.
    let fast = if R::MODE == RoundingMode::Nearest {
        c_test::<R>(th, tl)
    } else {
        // In a directed mode first the fast test (`round_pair_scaled`): the sum
        // th + tl, which is where the C's chain ends, rounded in the mode,
        // where it is farther than 2^-99 th from every double (the C's own
        // bound is 2^-100 for th below 2: CORE-MATH's analysis, for
        // round-to-nearest arithmetic, which th and tl are computed in). The
        // C's own test, run in the mode, settles the rest.
        round_pair_scaled::<R>(th, tl, th * f64::from_bits(0x39c0000000000000))
            .or_else(|| declined::<R>(th, tl))
    };
    let thd = match fast {
        Some(r) => {
            if F::ON {
                flags.raise(Status::INEXACT);
            }
            r
        }
        None => as_hypot_hard::<R, F>(x, y, flags),
    };
    let bits = thd.to_bits().wrapping_sub(off);
    if bits >= EXPONENT {
        // as_hypot_overflow: hypot(x, y) >= 2^1024
        if F::ON {
            flags.raise(Status::OVERFLOW | Status::INEXACT);
        }
        return overflow::<R>(false);
    }
    f64::from_bits(bits)
}
