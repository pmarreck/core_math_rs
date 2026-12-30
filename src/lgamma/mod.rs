// Correctly-rounded natural logarithm of the gamma function for binary64 value.
//
// Copyright (c) 2025 Alexei Sibidanov <sibid@uvic.ca>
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
// ExNative translated this file into Rust from src/binary64/lgamma/lgamma.c of CORE-MATH at the revision pinned in flake.nix.
// Source map: `lgamma_in` is `cr_lgamma` (lines 758-1030) with the mode of `fesetround` as the type `R`, without `errno` and without `signgam` (sign.rs); the exception flags are computed in `status.rs`. The fast path stays in round-to-nearest in every mode and decides its rounding test with `decide` of modefloat.rs (the C's own test in round-to-nearest, the shared `rounding::decide` in a directed mode); the accurate path (accurate.rs) does every operation in the mode. The operations the mode decides outside those are the overflow, the two special arguments near the overflow limit and the pole.

//! Correctly rounded natural logarithm of the gamma function of a binary64
//! value, in each rounding mode.

mod accurate;
mod accurate_helpers;
mod accurate_tables;
mod asym_tables;
mod ch_tables;
mod helpers;
mod log_acc_tables;
mod log_tables;
mod root_tables_a;
mod root_tables_b;
mod sign;
mod sinpi_tables;
pub(crate) mod status;
mod tables;

use crate::b;
use crate::fma::fma;
use crate::modefloat::{decide, f, fastsum, fasttwosum, muldd, mulddd, polydddfst, sumdd};
use crate::nan::quieted;
use crate::rounding::{Nearest, Rounding, round_product, round_sum};
use crate::status::Status;

use accurate::lgamma_accurate;
use ch_tables::CH;
use helpers::{N, as_logd, as_sinpipid};
use sign::lgamma_sign;
pub use status::lgamma_status;
use tables::{ASYM_C, ASYM_Q, C0_SMALL, CL, OFFS, Q_SMALL, UBRD};

/// A double of the fast path (round-to-nearest).
#[inline(always)]
fn n(x: f64) -> N {
    f::<Nearest>(x)
}

/// The correctly rounded natural logarithm of the absolute value of the gamma
/// function of `x` (`cr_lgamma` of CORE-MATH, in round-to-nearest).
pub fn lgamma(x: f64) -> f64 {
    lgamma_with::<Nearest>(x)
}

/// Returns the nearest value of `ln(|Γ(x)|)` and the sign of `Γ(x)`.
///
/// The sign is +1 or -1, even when the magnitude would overflow. At poles
/// and nonfinite inputs the second component follows CORE-MATH's `signgam`
/// convention. It is -1 at -0 and at negative integers whose magnitude bits
/// are below `0x7f57_54d9_278b_51a6`, and +1 at other poles, infinities
/// and NaNs. These conventions do not assign a mathematical sign at a pole.
/// Neither component depends on global state.
pub fn lgamma_r(x: f64) -> (f64, i32) {
    lgamma_r_with::<Nearest>(x)
}

/// Like [`lgamma_r`], rounding only the logarithm in mode `R`.
pub fn lgamma_r_with<R: Rounding>(x: f64) -> (f64, i32) {
    (lgamma_with::<R>(x), lgamma_sign(x))
}

/// Returns [`lgamma_r_with`]'s pair and the flags of [`lgamma_status`].
pub fn lgamma_r_status<R: Rounding>(x: f64) -> ((f64, i32), Status) {
    let (value, status) = lgamma_status::<R>(x);
    ((value, lgamma_sign(x)), status)
}

/// The correctly rounded natural logarithm of the absolute value of the gamma
/// function of `x` in the rounding mode `R`: the result of CORE-MATH's
/// `cr_lgamma` run under `fesetround` of that mode, bit for bit, with the mode
/// chosen by the type `R` ([`Nearest`](crate::Nearest),
/// [`Upward`](crate::Upward), [`Downward`](crate::Downward) or
/// [`TowardZero`](crate::TowardZero)) and never by the hardware.
///
/// `lgamma(1)` and `lgamma(2)` are +0, `lgamma(+-0)` and `lgamma` of a negative
/// integer are +inf (division by zero), `lgamma(+-inf)` is +inf, and the result
/// overflows for `x` above about 2.5e305 (and is +inf for a negative `x` of that
/// magnitude, an integer). The sign of the gamma function, which CORE-MATH
/// stores in `signgam`, is available from [`lgamma_r_with`].
#[inline]
pub fn lgamma_with<R: Rounding>(x: f64) -> f64 {
    lgamma_in::<R>(x, lgamma_accurate::<R>)
}

/// The interval of the piecewise approximation that `au` (the bits of |x| shifted)
/// falls in: the C's fit `((0x157ced865 - ou*0x150d)*ou + 0x128000000000) >> 45`
/// of the index, corrected where it is one too high.
#[inline(always)]
fn interval(au: u32) -> usize {
    let ou = u64::from(au - UBRD[0]);
    let j = (((0x157ced865u64 - ou * 0x150d) * ou + 0x128000000000) >> 45) as usize;
    j - usize::from(au < UBRD[j])
}

/// `cr_lgamma` (lines 758-1030), without `signgam` and `errno`.
#[inline(always)]
fn lgamma_in<R: Rounding>(x: f64, accurate: impl FnOnce(f64) -> f64) -> f64 {
    let mut t = x.to_bits();
    let nx = t << 1;
    if nx >= 0xfeaea9b24f16a34c {
        // |x| >= 2^1014.5
        if t == 0x7f5754d9278b51a6 {
            return round_sum::<R>(b(0x7feffffffffffffe), -b(0x7c80000000000000));
        }
        if t == 0x7f5754d9278b51a7 {
            return round_sum::<R>(b(0x7fefffffffffffff), -b(0x7c80000000000000));
        }
        if nx >= 0x7ffu64 << 53 {
            // x is NaN or an infinity
            if nx == 0x7ffu64 << 53 {
                return x.abs();
            }
            return quieted(x);
        }
        if t >> 63 != 0 {
            return f64::INFINITY; // huge negative integer
        }
        return round_product::<R>(b(0x7fef000000000000), b(0x7fef000000000000));
    }
    let fx = x.floor();
    if fx == x {
        // x is an integer
        if x <= 0.0 {
            return f64::INFINITY;
        }
        if x == 1.0 || x == 2.0 {
            return 0.0;
        }
    }
    let mut au = (nx >> 38) as u32;
    let (mut fh, mut fl, mut eps);
    if au < UBRD[0] {
        // |x| < 0.5
        let (lh, ll) = as_logd(n(x.abs()));
        if au < 0x1da0000 {
            // |x| < 2^-75
            fh = -lh;
            fl = -ll;
            eps = 1.5e-22;
        } else if au < 0x1fd0000 {
            // |x| < 0.03125
            let q = &Q_SMALL;
            let z = n(x);
            let z2 = z * z;
            let z4 = z2 * z2;
            let q0 = q[0] + z * q[1];
            let q2 = q[2] + z * q[3];
            let q4 = q[4] + z * q[5];
            let q6 = q[6] + z * q[7];
            let l = z * ((q0 + z2 * q2) + z4 * (q4 + z2 * q6));
            let (h, l) = polydddfst(z, &C0_SMALL, l);
            let (h, l) = mulddd(n(x), h, l);
            (fh, fl) = sumdd(-lh, -ll, h, l);
            eps = 1.5e-22;
        } else {
            // -0.5 < x < -0.03125 or 0.03125 < x < 0.5, so that x + 1 is in
            // [0.5, 0.96875] or [1.03125, 1.5], covered by the piecewise
            // approximation
            let (s, xl) = fasttwosum(n(1.0), n(x));
            t = s.v().to_bits();
            au = (t >> 37) as u32;
            let j = interval(au);
            let z = (s - OFFS[j]) + xl;
            let z2 = z * z;
            let z4 = z2 * z2;
            let q = &CL[j];
            let q0 = q[0] + z * q[1];
            let q2 = q[2] + z * q[3];
            let q4 = q[4] + z * q[5];
            let q6 = q[6] + z * q[7];
            let l = z * ((q0 + z2 * q2) + z4 * (q4 + z2 * q6));
            let (mut h, mut l) = polydddfst(z, &CH[j][..5], l);
            if j == 4 {
                // the region around the root at 1
                (h, l) = mulddd(-n(x), h, l);
            }
            eps = h.v().abs() * 8.3e-20;
            (fh, fl) = sumdd(-lh, -ll, h, l);
            eps += lh.v().abs() * 5e-22;
        }
    } else {
        // |x| >= 0.5
        let ax = n(x.abs());
        if au >= UBRD[19] {
            // |x| >= 8.29541: the asymptotic expansion or Stirling's formula
            let (lh, ll) = as_logd(ax);
            let mut lh = lh - 1.0;
            let mut ll = ll;
            // (x - 0.5) * ln(x) = (x - 0.5) * (lh + ll)
            if au >= 0x2198000 {
                // x >= 2^52: for a large |x| use the expansion
                if au >= 0x3fabaa6 {
                    (lh, ll) = fasttwosum(lh, ll); // x >= 0x1.754cp+1014
                }
                let hlh = lh * 0.5;
                (lh, ll) = mulddd(ax, lh, ll);
                ll = ll - hlh;
            } else {
                // for other |x| use a simple product
                (lh, ll) = mulddd(ax - 0.5, lh, ll);
            }
            let c = &ASYM_C;
            let q = &ASYM_Q;
            (lh, ll) = fastsum(lh, ll, n(c[0][0]), n(c[0][1]));
            let (h, l);
            if ax.v() < b(0x4630000000000000) {
                // |x| < 2^100
                let zh = 1.0 / ax;
                let zl = n(fma(zh.v(), -ax.v(), 1.0)) * zh;
                let z2h = zh * zh;
                let z4h = z2h * z2h;
                let q0 = q[0] + z2h * q[1];
                let q2 = q[2] + z2h * q[3];
                let q4 = q[4];
                let l0 = z2h * (q0 + z4h * (q2 + z4h * q4));
                let (h0, l0) = fasttwosum(n(c[1][0]), l0);
                let l0 = l0 + c[1][1];
                (h, l) = muldd(h0, l0, zh, zl);
            } else {
                h = n(0.0);
                l = n(0.0);
            }
            (fh, fl) = fastsum(lh, ll, h, l);
            eps = fh.v().abs() * 4.5e-20;
        } else {
            // x in [0.5, 8.29541]
            let j = interval(au);
            let mut z = ax - OFFS[j];
            let z2 = z * z;
            let z4 = z2 * z2;
            let q = &CL[j];
            let q0 = q[0] + z * q[1];
            let q2 = q[2] + z * q[3];
            let q4 = q[4] + z * q[5];
            let q6 = q[6] + z * q[7];
            let l = z * ((q0 + z2 * q2) + z4 * (q4 + z2 * q6));
            let (mut h, mut l) = polydddfst(z, &CH[j][..5], l);
            if j == 4 {
                // the region around the root at 1
                z = 1.0 - ax;
                (h, l) = mulddd(z, h, l);
            }
            if j == 10 {
                // the region around the root at 2
                z = ax - 2.0;
                (h, l) = mulddd(z, h, l);
            }
            // CORE-MATH 940a911b widened the central bound after a
            // toward-zero misrounding at 0x1.06200cb0ce568p+0.
            eps = h.v().abs() * b(0x3bfc600000000000) + b(0x3af3600000000000);
            (fh, fl) = (h, l);
        }
        if t >> 63 != 0 {
            // x < 0 so use the reflection formula
            let (sh, sl) = as_sinpipid(n(x - fx));
            let (sh, sl) = mulddd(-n(x), sh, sl);
            let (lh, ll) = as_logd(sh);
            let ll = ll + sl / sh;
            let (h, l) = sumdd(fh, fl, lh, ll);
            (fh, fl) = (-h, -l);
            eps += lh.v().abs() * 8e-22;
        }
    }
    // revision 221543c: fails with 0.965*eps and x=0x1.0ff6b5de60c12p+3 (rndz)
    match decide::<R>(fh.v(), fl.v(), eps) {
        Some(ub) => ub,
        None => accurate(x),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rounding::{Downward, TowardZero, Upward};

    // The original C witness rounds correctly in Rust even with the old
    // bound. These nearby inputs distinguish the two bounds by dispatch.
    #[test]
    fn central_interval_dispatch() {
        fn falls_back<R: Rounding>(bits: u64) -> bool {
            let mut called = false;
            lgamma_in::<R>(f64::from_bits(bits), |x| {
                called = true;
                lgamma_accurate::<R>(x)
            });
            called
        }
        let directed = 0x3ff0_6c81_47ae_147a;
        assert!(falls_back::<Nearest>(0x3ff0_6200_7c8b_63cb));
        assert!(falls_back::<Upward>(directed));
        assert!(falls_back::<Downward>(directed));
        assert!(falls_back::<TowardZero>(directed));

        let fast = 0x3ff0_6200_7c8b_62bc;
        assert!(!falls_back::<Nearest>(fast));
        assert!(!falls_back::<Upward>(fast));
        assert!(!falls_back::<Downward>(fast));
        assert!(!falls_back::<TowardZero>(fast));
    }

    /// The NaN rule (src/nan.rs): a NaN argument returns itself, quieted, in every mode, with its
    /// sign and payload. (lgamma has no invalid operation: its poles are divisions by zero.)
    #[test]
    fn a_nan_argument_returns_it_quieted_in_every_mode() {
        for bits in [
            0x7ff0_0000_0000_0001u64,
            0xfff0_0000_0000_0001,
            0x7ff4_0000_0000_0000,
            0xfff7_ffff_ffff_ffff,
            0x7ff8_0000_0000_0000,
            0xfff8_0000_0000_1234,
            0x7fff_ffff_ffff_ffff,
        ] {
            let nan = f64::from_bits(bits);
            let want = bits | 1 << 51;
            assert_eq!(lgamma_with::<Nearest>(nan).to_bits(), want);
            assert_eq!(lgamma_with::<Upward>(nan).to_bits(), want);
            assert_eq!(lgamma_with::<Downward>(nan).to_bits(), want);
            assert_eq!(lgamma_with::<TowardZero>(nan).to_bits(), want);
        }
    }
}
