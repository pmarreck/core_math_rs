// Correctly-rounded true gamma function for binary64 value.
//
// Copyright (c) 2024 Alexei Sibidanov <sibid@uvic.ca>.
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
// ExNative translated this file into Rust from src/binary64/tgamma/tgamma.c of CORE-MATH at the revision pinned in flake.nix.
// Source map: `tgamma_in` is `cr_tgamma` (lines 631-856, without `errno` and the exception flags: they are computed in `status.rs`), with the mode of `fesetround` as the type `R`; `negative` is its branch for -184 < x < -3 (lines 748-806). The fast path stays in round-to-nearest in every mode and decides its rounding test with `decide` of modefloat.rs (the C's own test in round-to-nearest, the shared `rounding::decide` in a directed mode); the accurate path (accurate.rs) does every operation in the mode; the operations the mode decides outside those are the overflow and the tiny cases (lines 641-668, 738-746).

//! Correctly rounded gamma function of a binary64 value, in each rounding mode.

pub(crate) mod accurate;
mod accurate_tables;
mod accurate_tables_a;
mod accurate_tables_b;
mod accurate_tables_c;
mod asym;
mod asym_tables;
pub(crate) mod status;
mod tables;

use crate::b;
use crate::fma::fma;
use crate::modefloat::{decide, f, fastsum, fasttwosum, fm, muldd, mulddd, polyddd};
use crate::nan::{DEFAULT_NAN, quieted};
use crate::rounding::{Nearest, Rounding, round_sum, underflow};

use accurate::tgamma_accurate;
use asym::{N, as_expd, as_lgamma_asym, as_sinpid};
pub use status::tgamma_status;
use tables::{C_FAST, C_MID, CC_FAST, CC_MID, SGN};

/// A double of the fast path (round-to-nearest).
#[inline(always)]
fn n(x: f64) -> N {
    f::<Nearest>(x)
}

/// The correctly rounded gamma function of `x` (`cr_tgamma` of CORE-MATH, in
/// round-to-nearest).
pub fn tgamma(x: f64) -> f64 {
    tgamma_with::<Nearest>(x)
}

/// The correctly rounded gamma function of `x` in the rounding mode `R`: the
/// result of CORE-MATH's `cr_tgamma` run under `fesetround` of that mode, bit
/// for bit, with the mode chosen by the type `R` ([`Nearest`](crate::Nearest),
/// [`Upward`](crate::Upward), [`Downward`](crate::Downward) or
/// [`TowardZero`](crate::TowardZero)) and never by the hardware.
///
/// `tgamma(+-0)` is `+-inf` (division by zero), the gamma function of a
/// negative integer or of -inf is NaN (invalid), `tgamma(+inf)` is +inf, and
/// a positive integer `n` gives `(n - 1)!` (exact up to 23, where the result
/// is 22!). The result overflows for `x` of about 171.62 and above, and
/// underflows, with the sign alternating between the negative integers, below
/// about -170.6 (a zero or the least subnormal of its sign for `x` of -184 and
/// below).
#[inline]
pub fn tgamma_with<R: Rounding>(x: f64) -> f64 {
    tgamma_in::<R>(x)
}

/// The NaN the C returns where it raises the invalid exception.
const NAN: f64 = DEFAULT_NAN;

/// `cr_tgamma` (lines 631-856).
#[inline(always)]
fn tgamma_in<R: Rounding>(x: f64) -> f64 {
    let t = x.to_bits();
    let ax = t << 1;
    if ax >= 0x7ffu64 << 53 {
        // x is NaN or an infinity
        if ax == 0x7ffu64 << 53 {
            if t >> 63 != 0 {
                return NAN; // -inf: invalid
            }
            return x;
        }
        return quieted(x);
    }

    let z = x;
    if x.abs() < 0.25 {
        if ax < 0x71e0000000000000 {
            // |x| < 2^-112
            // deal separately with x = 2^-1024 to avoid a spurious overflow in 1/x
            if x == b(0x0004000000000000) {
                return round_sum::<R>(b(0x7fefffffffffffff), b(0x7c90000000000000));
            }
            let mut r = f::<R>(1.0) / f(x);
            if x == 0.0 {
                return r.v();
            }
            // the following raises the inexact flag in case x = 2^k
            if fma(r.v(), x, -1.0) == 0.0 {
                r = r - 0.5;
            }
            return r.v();
        }
        let x = n(x);
        let c = &C_FAST;
        let x2 = x * x;
        let x4 = x2 * x2;
        let x8 = x4 * x4;
        let mut c0 = c[0] + x * c[1] + x2 * (c[2] + x * c[3]);
        let c4 = c[4] + x * c[5] + x2 * (c[6] + x * c[7]);
        let mut c8 = c[8] + x * c[9] + x2 * (c[10] + x * c[11]);
        let c12 = c[12] + x * c[13] + x2 * (c[14] + x * c[15]);
        c0 = c0 + x4 * c4;
        c8 = c8 + x4 * c12;
        let cl = x * (c0 + x8 * c8);
        let (ch, cl) = polyddd(x, &CC_FAST, cl);
        let fh = 1.0 / n(z);
        let fl = f(fma(fh.v(), -z, 1.0)) * fh;
        let (fh, fl) = fastsum(fh, fl, ch, cl);
        let eps = fh * (3.5e-19 + (x2 * x4) * 4e-15);
        // revision 221543c fails with 0.152*eps and x=-0x1.d098fca069c16p-3 (rndu)
        return match decide::<R>(fh.v(), fl.v(), eps.v().abs()) {
            Some(r) => r,
            None => tgamma_accurate::<R>(x.v()),
        };
    }

    if x >= b(0x406573fae561f648) {
        return round_sum::<R>(b(0x7fef000000000000), b(0x7fef000000000000));
    }

    let fx = x.floor();
    if fx == x {
        // x is an integer
        if x == 0.0 {
            return 1.0 / x;
        }
        if x < 0.0 {
            return NAN; // a negative integer
        }
        let k = fx as i64;
        let (mut t0h, mut t0l, mut x0) = (f::<R>(1.0), f::<R>(0.0), f::<R>(1.0));
        for _ in 1..k {
            (t0h, t0l) = mulddd(x0, t0h, t0l);
            x0 = x0 + 1.0;
        }
        return (t0h + t0l).v();
    }

    if x <= -184.0 {
        // negative non-integer: for x <= -184, |gamma(x)| < 2^-1078
        let k = fx as i64; // saturates, as the C's explicit test does
        return underflow::<R>(SGN[(k & 1) as usize] < 0.0);
    }

    if x < -3.0 {
        return negative::<R>(x);
    }

    if x > 4.0 {
        let (lh, ll) = as_lgamma_asym(n(x), n(0.0));
        let (lh, ll, e) = as_expd(lh, ll);
        let eps = lh * (2e-21 + x * 1.84e-22);
        // revision 221543c fails for 0.686*eps with x=0x1.4ff0587da08e6p+7 (rndz)
        return match decide::<R>(lh.v(), ll.v(), eps.v().abs()) {
            Some(ub) => scale(ub, e),
            None => tgamma_accurate::<R>(x),
        };
    }

    let c = &C_MID;
    let zn = n(z);
    let m = zn - 3.5;
    let i = n(m.v().round_ties_even());
    let d = zn - (i + 3.5);
    let d2 = d * d;
    let d4 = d2 * d2;
    let fl = d
        * ((c[10] + d * c[11])
            + d2 * (c[12] + d * c[13])
            + d4 * ((c[14] + d * c[15]) + d2 * (c[16] + d * c[17])));
    let (fh, fl) = polyddd(d, &CC_MID[..10], fl);
    let jm = i.v().abs() as i32;
    let (mut wh, mut wl) = (n(1.0), n(0.0));
    let (mut xph, mut xpl) = (zn, n(0.0));
    if jm != 0 {
        wh = xph;
        for _ in 1..jm {
            let l;
            if xph.v().abs() > 1.0 {
                (xph, l) = fasttwosum(xph, n(1.0));
            } else {
                (xph, l) = fasttwosum(n(1.0), xph);
            }
            xpl = xpl + l;
            (wh, wl) = muldd(xph, xpl, wh, wl);
        }
    }
    let rh = 1.0 / wh;
    let rl = (fm(rh, -wh, n(1.0)) - wl * rh) * rh;
    let (fh, fl) = muldd(rh, rl, fh, fl);
    let eps = fh * 1e-21;
    // revision 221543c fails for 0.925*eps with x=0x1.80ea59ee2340dp+1 (rndu)
    match decide::<R>(fh.v(), fl.v(), eps.v().abs()) {
        Some(ub) => ub,
        None => tgamma_accurate::<R>(x),
    }
}

/// The bits of `ub` with the exponent increased by `e` (the C's `th.u += e<<52`).
#[inline(always)]
fn scale(ub: f64, e: i32) -> f64 {
    f64::from_bits(ub.to_bits().wrapping_add(((e as i64) << 52) as u64))
}

/// The branch of `cr_tgamma` for -184 < x < -3, x not an integer: the
/// reflection formula, with the subnormal results made by the C's own
/// manipulation of the exponent.
#[inline(always)]
fn negative<R: Rounding>(x: f64) -> f64 {
    let (lh, ll) = fasttwosum(n(-x), n(1.0));
    let (lh, ll) = as_lgamma_asym(lh, ll);
    let (lh, ll, e) = as_expd(lh, ll);
    let ix = x.floor();
    let dx = x - ix;
    let ip = ix as i32;
    let (sh, sl) = as_sinpid(n(dx));
    let (lh, ll) = muldd(sh, sl, lh, ll);
    let pih = b(0x400921fb54442d18);
    let pil = b(0x3ca1a62633145c07);
    let rcp = 1.0 / lh;
    let mut rh = rcp * pih;
    let mut rl = rcp * (pil - ll * rh - fm(rh, lh, n(-pih)));
    if ip & 1 != 0 {
        rh = -rh;
        rl = -rl;
    }
    let eps = rh * (8.7e-21 - x * 1.46e-22);
    let eps = eps.v().abs();
    if ip >= -170 {
        // -171 < x < -3
        // rev. 221543c fails for 0.617*eps with x=-0x1.001ee4721504bp+3 (rndd)
        return match decide::<R>(rh.v(), rl.v(), eps) {
            Some(ub) => scale(ub, -e),
            None => tgamma_accurate::<R>(x),
        };
    }
    // x < -171
    let mut th = rh.v().to_bits();
    let re = ((th >> 52) & 0x7ff) as i32;
    if re - e <= 0 {
        // subnormal case
        th = th.wrapping_add((i64::from(e - re + 1) << 52) as u64); // 1 <= e-re+1 <= 53
        th &= 0xfffu64 << 52;
        let (rh, l) = fasttwosum(n(f64::from_bits(th)), rh);
        let rl = rl + l;
        // rev. 221543c fails for 0.508*eps with x=-0x1.57e58320e5fd1p+7 (rndz)
        match decide::<R>(rh.v(), rl.v(), eps) {
            Some(ub) => f64::from_bits(ub.to_bits() & !(0x7ffu64 << 52)),
            None => tgamma_accurate::<R>(x),
        }
    } else {
        // rev. 221543c fails for 0.444*eps with x=-0x1.5517e2c48dc8bp+7 (rndz)
        match decide::<R>(rh.v(), rl.v(), eps) {
            Some(ub) => scale(ub, -e),
            None => tgamma_accurate::<R>(x),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rounding::{Downward, TowardZero, Upward};

    /// The NaN rule (src/nan.rs): a NaN argument returns itself, quieted, in every mode, with its
    /// sign and payload; an invalid operation (minus infinity, a negative integer) returns the
    /// default NaN.
    #[test]
    fn nans_follow_the_nan_rule_in_every_mode() {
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
            assert_eq!(tgamma_with::<Nearest>(nan).to_bits(), want);
            assert_eq!(tgamma_with::<Upward>(nan).to_bits(), want);
            assert_eq!(tgamma_with::<Downward>(nan).to_bits(), want);
            assert_eq!(tgamma_with::<TowardZero>(nan).to_bits(), want);
        }
        for x in [f64::NEG_INFINITY, -1.0, -2.0, -1e300] {
            assert_eq!(tgamma_with::<Nearest>(x).to_bits(), DEFAULT_NAN.to_bits());
            assert_eq!(tgamma_with::<Upward>(x).to_bits(), DEFAULT_NAN.to_bits());
            assert_eq!(tgamma_with::<Downward>(x).to_bits(), DEFAULT_NAN.to_bits());
            assert_eq!(
                tgamma_with::<TowardZero>(x).to_bits(),
                DEFAULT_NAN.to_bits()
            );
        }
    }
}
