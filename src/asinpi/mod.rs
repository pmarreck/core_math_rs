// Correctly-rounded binary64 asinpi function.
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
// ExNative translated this file into Rust from src/binary64/asinpi/asinpi.c of CORE-MATH at the revision pinned in flake.nix.
// Source map: `asinpi_in` is `cr_asinpi` (lines 450-801, without `errno` and `feraiseexcept`), `asinpi_tiny` and `asinpi_small` are in small.rs (lines 329-448) and `asinpi_acc` in acc.rs. The tables are in tables.rs (`s`, `sh`, `a` and `b` of cr_asinpi), acc_tables.rs and small.rs. The rounding mode, which the C reads from the hardware, is the type `R`.

//! Correctly rounded asin(x)/pi of a binary64 value.

mod acc;
mod acc_tables;
mod small;
pub(crate) mod status;
mod tables;

use crate::rounding::{Downward, Nearest, Rounding, RoundingMode, TowardZero, Upward};
use acc::{asinpi_acc, finish, mh, muuh, times_inverse_pi};
use small::{asinpi_small, asinpi_tiny};
pub use status::asinpi_status;
use tables::{A, B, S, SH};

use crate::b;
use crate::fma::fma;
use crate::nan::{DEFAULT_NAN, quieted};

/// 1/pi as the fixed-point `INV_PI_H / 2 + INV_PI_L / 2^64`.
pub(crate) const INV_PI_H: u64 = 0x517cc1b727220a94;
pub(crate) const INV_PI_L: u64 = 0xfe13abe8fa9a6ee0;

/// `asinpi(x)` in the rounding mode `R`.
#[inline(always)]
pub(crate) fn asinpi_in<R: Rounding>(x: f64) -> f64 {
    let t = x.to_bits();
    let mut e = ((t >> 52) & 0x7ff) as i64 - 0x3ff;
    // x = 2^e*y with 1 <= |y| < 2
    let xsign = t & (1 << 63);
    // sm contains in its high 53 bits the implicit leading bit and the 52
    // explicit bits of the significand, thus |x| = 2^(e+1)*sm/2^64.
    let sm = (t << 11) | (1u64 << 63);
    let mut fi: u128;
    if e >= 0 {
        // |x| >= 1
        let m = t << 12;
        if e == 0 && m == 0 {
            // x = 1 or -1: asinpi(1)=1/2, asinpi(-1)=-1/2
            return x * 0.5;
        }
        if e == 0x400 && m != 0 {
            return quieted(x); // NaN
        }
        // The C raises the invalid exception.
        return DEFAULT_NAN;
    } else if e < -6 {
        // |x| < 2^-6
        if e < -26 {
            // |x| < 2^-26
            if e < -53 {
                // |x| < 2^-53
                return asinpi_tiny::<R>(x);
            }
            return asinpi_small::<R>(x);
        }
        // now 2^-26 <= |x| < 2^-6
        let mut v2 = muuh(sm, sm);
        let v3 = muuh(sm, v2);
        v2 >>= -2 * e - 14;
        let d = muuh(
            v3,
            B[0].wrapping_add(muuh(
                v2,
                B[1].wrapping_add(muuh(
                    v2,
                    B[2].wrapping_add(muuh(v2, B[3].wrapping_add(muuh(v2, B[4])))),
                )),
            )),
        );
        let ss = 63 + 2 * e;
        let low = d << ss;
        let high = (d >> (64 - ss)).wrapping_add(sm >> 1);
        fi = (u128::from(high) << 64) | u128::from(low);
        fi = times_inverse_pi(fi);
        let nz = i64::from(((fi >> 64) as u64).leading_zeros())
            + i64::from(R::MODE == RoundingMode::Nearest);
        let u = fi.wrapping_add(15u128 << ss);
        // Here fi is the left approximation, and u the right one: the last
        // bit (or the round bit to nearest) must not change between them.
        if (((fi >> 64) as u64 ^ (u >> 64) as u64) >> (11 - nz)) & 1 != 0 {
            return asinpi_acc::<R>(x);
        }
        e += 0x3ff;
    } else {
        // |x| >= 2^-6
        let xx = fma(x, -x, 1.0);
        let mut ixx = 1.0 / xx;
        let c = xx.sqrt();
        ixx *= c;
        let ax = x.abs();
        let x2 = x * x;
        let c0 = CH[0] + ax * CH[1];
        let c2 = CH[2] + ax * CH[3];
        let mut c0 = c0 + x2 * c2;
        c0 *= c;
        c0 += 64.0;
        let ic = c0.to_bits();
        let indx = (((ic & (!0u64 >> 12)) + (1u64 << (52 - 7))) >> (52 - 6)) as usize;
        let cu = c.to_bits();
        let cm = (cu << 11) | (1u64 << 63);
        let ce = (cu >> 52) as i64 - 0x3ff;
        let mut sm2 = u128::from(sm) * u128::from(sm);
        let mut cm2 = u128::from(cm) * u128::from(cm);
        let off = 36 - 22 + 14;
        let ss = 128 - 104 + 2 * e + off;
        sm2 <<= ss;
        let sc = 128 - 104 + 2 * ce + off;
        if sc >= 0 {
            cm2 <<= sc;
        } else {
            cm2 >>= -sc;
        }
        sm2 = sm2.wrapping_add(cm2);
        let h = (sm2 >> 64) as i64;
        let ixu = ixx.to_bits();
        let ixm = ((ixu & (!0u64 >> 12)) | (1u64 << 52)) as i64;
        let ixe = (ixu >> 52) as i64 - 0x3ff;
        let ss = 6 + e;
        let smh = (sm << ss).wrapping_sub(SH[64 - indx]) as i64;
        let sc = 6 + ce;
        let mut cmh = if sc >= 0 {
            (cm << sc) as i64
        } else {
            (cm >> -sc) as i64
        };
        cmh = cmh.wrapping_sub(SH[indx] as i64);
        cmh = cmh.wrapping_sub(mh(h, ixm) >> (34 - ixe));
        let mut v = mh(smh, S[indx] as i64).wrapping_sub(mh(cmh, S[64 - indx] as i64));
        let v2 = mh(v, v);
        let v3 = mh(v2, v);
        let poly = A[0].wrapping_add(muuh(
            v2 as u64,
            A[1].wrapping_add(muuh(v2 as u64, A[2].wrapping_add(muuh(v2 as u64, A[3])))),
        ));
        v = v.wrapping_add(mh(v3, poly as i64));
        fi = (u128::from(0x03243f6a8885a308u64) << 64) | u128::from(0xd313198a2e037073u64);
        fi = fi.wrapping_mul(u128::from((64 - indx) as u64));
        // we add v after normalization
        let vh = (v >> 5) as u64;
        let vl = (v as u64) << 59;
        let big_v = (u128::from(vh) << 64) | u128::from(vl);
        fi = fi.wrapping_add(big_v);
        // now fi/2^127 approximates asin(|x|)
        fi = times_inverse_pi(fi);
        let nz = i64::from(((fi >> 64) as u64).leading_zeros())
            + i64::from(R::MODE == RoundingMode::Nearest);
        let u = fi.wrapping_add(124u128 << 55);
        let d = fi.wrapping_sub(124u128 << 55);
        if (((d >> 64) as u64 ^ (u >> 64) as u64) >> (11 - nz)) & 1 != 0 {
            return asinpi_acc::<R>(x);
        }
        e = 0x3fe;
    }
    finish::<R>(fi, e, xsign, false)
}

/// The correctly rounded `asinpi(x)` = asin(x)/pi (`cr_asinpi` of CORE-MATH),
/// with round-to-nearest.
pub fn asinpi(x: f64) -> f64 {
    asinpi_in::<Nearest>(x)
}

/// The correctly rounded `asinpi(x)` in the rounding mode `R`: the result of
/// CORE-MATH's `cr_asinpi` run under `fesetround` of that mode, bit for bit,
/// with the mode chosen by the type `R` ([`Nearest`], [`Upward`], [`Downward`]
/// or [`TowardZero`]) and never by the hardware.
///
/// `asinpi(+-0)` is `+-0` and `asinpi(+-1)` is `+-1/2`, exact in every mode;
/// an argument beyond 1 in magnitude, and an infinity, give a NaN (invalid).
pub fn asinpi_with<R: Rounding>(x: f64) -> f64 {
    // One function for each mode, each a copy of the body with the mode
    // folded in.
    match R::MODE {
        RoundingMode::Nearest => asinpi(x),
        RoundingMode::Upward => asinpi_upward(x),
        RoundingMode::Downward => asinpi_downward(x),
        RoundingMode::TowardZero => asinpi_toward_zero(x),
    }
}

#[inline(never)]
fn asinpi_upward(x: f64) -> f64 {
    asinpi_in::<Upward>(x)
}

#[inline(never)]
fn asinpi_downward(x: f64) -> f64 {
    asinpi_in::<Downward>(x)
}

#[inline(never)]
fn asinpi_toward_zero(x: f64) -> f64 {
    asinpi_in::<TowardZero>(x)
}

/// The table `ch` of asinpi/asinpi.c.
// BEGIN GENERATED CH from asinpi/asinpi.c ch (tools/tables)
const CH: [f64; 4] = [
    b(0x404ffb77e06e54aa),
    b(0xc043b200d87cc0fe),
    b(0x40379457faf679e3),
    b(0xc01dc7d5a91dfb7e),
];
// END GENERATED CH

#[cfg(test)]
mod tests {
    use super::*;
    use crate::nan::DEFAULT_NAN;

    /// The NaN rule (src/nan.rs): a NaN argument returns itself, quieted; an argument beyond 1 in
    /// magnitude, an infinity included, is invalid and returns the default NaN.
    #[test]
    fn the_nan_rule() {
        for bits in [
            0x7ff0_0000_0000_0001u64,
            0xfff0_0000_0000_0001,
            0x7ff4_0000_0000_0000,
            0xfff7_ffff_ffff_ffff,
            0xfff8_0000_0000_1234,
        ] {
            let nan = f64::from_bits(bits);
            for result in [
                asinpi_with::<Nearest>(nan),
                asinpi_with::<Upward>(nan),
                asinpi_with::<Downward>(nan),
                asinpi_with::<TowardZero>(nan),
            ] {
                assert_eq!(result.to_bits(), bits | 1 << 51);
            }
        }
        for x in [
            1.5,
            -1.5,
            f64::INFINITY,
            f64::NEG_INFINITY,
            1.0 + f64::EPSILON,
        ] {
            assert_eq!(asinpi_with::<Upward>(x).to_bits(), DEFAULT_NAN.to_bits());
            assert_eq!(asinpi_with::<Nearest>(x).to_bits(), DEFAULT_NAN.to_bits());
        }
    }
}
