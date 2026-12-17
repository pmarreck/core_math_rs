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
// Source map: `muuh`, `mh`, `imul`, `mUU`, `muU` and `sqrU` are lines 129-163 (here `muuh`, `mh`, `m_uu`, `mu_u` and `sqr_u`), `pasin` is lines 166-181 and `asinpi_acc` is lines 189-327. The tables `s`, `b` and `ch` are in acc_tables.rs. The C reads the rounding mode with `get_rounding_mode`; here it is the type `R`. Where the C relies on the wraparound of unsigned integers (and of the signed ones it converts to unsigned) the shifts and sums are `wrapping_*`.

//! The accurate path of `asinpi`, in 128-bit integer arithmetic.

use super::acc_tables::{ACC_CH, ACC_S, PASIN_B, PASIN_CH};
use super::{INV_PI_H, INV_PI_L};
use crate::fma::fma;
use crate::rounding::{Rounding, RoundingMode};

/// The high 64 bits of the product of two 64-bit integers.
#[inline(always)]
pub(super) fn muuh(a: u64, b: u64) -> u64 {
    ((u128::from(a) * u128::from(b)) >> 64) as u64
}

/// The high 64 bits of the product of two signed 64-bit integers.
#[inline(always)]
pub(super) fn mh(a: i64, b: i64) -> i64 {
    ((i128::from(a) * i128::from(b)) >> 64) as i64
}

/// The product of two signed 64-bit integers.
#[inline(always)]
fn imul(a: i64, b: i64) -> i128 {
    i128::from(a) * i128::from(b)
}

#[inline(always)]
fn low(a: u128) -> u64 {
    a as u64
}

#[inline(always)]
fn high(a: u128) -> u64 {
    (a >> 64) as u64
}

/// `mUU`: the high 128 bits of the product of two 128-bit integers, up to the
/// low-word products (their high halves only).
#[inline(always)]
pub(super) fn m_uu(a: u128, b: u128) -> u128 {
    let (ah, al, bh, bl) = (high(a), low(a), high(b), low(b));
    let mut o = u128::from(ah) * u128::from(bh);
    o = o.wrapping_add(u128::from(((u128::from(al) * u128::from(bh)) >> 64) as u64));
    o = o.wrapping_add(u128::from(((u128::from(ah) * u128::from(bl)) >> 64) as u64));
    o
}

/// `muU`: the 64-bit integer `a` times the 128-bit `b`, high part.
#[inline(always)]
pub(super) fn mu_u(a: u64, b: u128) -> u128 {
    let mut o = u128::from(a) * u128::from(high(b));
    o = o.wrapping_add((u128::from(a) * u128::from(low(b))) >> 64);
    o
}

/// `sqrU`: the square of a 128-bit integer, high part.
#[inline(always)]
fn sqr_u(a: u128) -> u128 {
    let os = (u128::from(low(a)) * u128::from(high(a))) >> 63;
    let o = u128::from(high(a)) * u128::from(high(a));
    o.wrapping_add(os)
}

/// `pasin`: an integer polynomial approximating asin(x) - x (in the C's fixed
/// point scaling, the argument being `x^2`).
#[inline(always)]
pub(super) fn pasin(x: u128) -> u128 {
    let xh = high(x);
    let b = &PASIN_B;
    let ch = &PASIN_CH;
    // t = ch[3] with its low word increased (modulo 2^64: the carry is lost).
    let inner = muuh(
        xh,
        b[0].wrapping_add(muuh(
            xh,
            b[1].wrapping_add(muuh(xh, b[2].wrapping_add(muuh(xh, b[3])))),
        )),
    );
    let t_low = low(ch[3]).wrapping_add(inner);
    let t = (u128::from(high(ch[3])) << 64) | u128::from(t_low);
    m_uu(
        x,
        ch[0].wrapping_add(m_uu(
            x,
            ch[1].wrapping_add(m_uu(x, ch[2].wrapping_add(m_uu(x, t)))),
        )),
    )
}

/// The result of the mode `R` for the 128-bit fixed-point approximation `fi`
/// of |asinpi(x)| multiplied by 1/pi (the end of `asinpi_acc`): `se` is the
/// biased exponent of the leading bit, `xsign` the sign bit of `x`.
#[inline(always)]
pub(super) fn finish<R: Rounding>(fi: u128, se: i64, xsign: u64, accurate: bool) -> f64 {
    let fi_high = high(fi);
    let nz = i64::from(fi_high.leading_zeros());
    let negative = xsign >> 63;
    let rnd = match R::MODE {
        RoundingMode::Nearest => (fi_high >> (10 - nz)) & 1,
        RoundingMode::Downward => negative,
        RoundingMode::Upward => negative ^ 1,
        RoundingMode::TowardZero => 0,
    };
    let exponent = (se as u64).wrapping_sub(nz as u64) << 52;
    let mantissa = fi_high >> (11 - nz);
    let bits = if accurate {
        mantissa.wrapping_add(exponent | xsign | rnd)
    } else {
        mantissa.wrapping_add(exponent | rnd) | xsign
    };
    f64::from_bits(bits)
}

/// `asinpi_begin` of the C: the fixed-point `fi` multiplied by 1/pi.
#[inline(always)]
pub(super) fn times_inverse_pi(fi: u128) -> u128 {
    let m1 = u128::from(INV_PI_H) * u128::from(low(fi));
    let m2 = u128::from(INV_PI_L) * u128::from(high(fi));
    let mut r = u128::from(INV_PI_H) * u128::from(high(fi));
    r = r.wrapping_add(m1 >> 64);
    r.wrapping_add(m2 >> 64)
}

/// `asinpi_acc` of CORE-MATH: the accurate path, for 2^-26 <= |x| < 1 (the
/// caller's fast path gave up), in the mode `R`.
#[inline(never)]
pub(super) fn asinpi_acc<R: Rounding>(x: f64) -> f64 {
    let t = x.to_bits();
    let mut se = ((t >> 52) & 0x7ff) as i64 - 0x3ff;
    let xsign = t & (1 << 63);
    let ax = x.abs();
    let sm = (t << 11) | (1u64 << 63);
    let mut sm2 = u128::from(sm) * u128::from(sm);
    let mut fi: u128;
    if ax < 0.0131875 {
        let ss = 2 * se;
        sm2 >>= -14 - ss;
        let big_sm = u128::from(sm >> 1) << 64;
        fi = big_sm.wrapping_add(mu_u(sm >> 1, pasin(sm2)));
        se += 0x3ff;
    } else {
        let xx = fma(x, -x, 1.0);
        let mut ixx = 1.0 / xx;
        let c = xx.sqrt();
        ixx *= c;
        let x2 = x * x;
        let c0 = ACC_CH[0] + ax * ACC_CH[1];
        let c2 = ACC_CH[2] + ax * ACC_CH[3];
        let c0 = c0 + x2 * c2;
        let ic = (c0 * c + 64.0).to_bits();
        let indx = (((ic & (!0u64 >> 12)) + (1u64 << (52 - 7))) >> (52 - 6)) as i64;
        let cu = c.to_bits();
        let cm = (cu << 11) | (1u64 << 63);
        let ce = (cu >> 52) as i64 - 0x3ff;
        let mut cm2 = u128::from(cm) * u128::from(cm);
        let off = 36 - 22 + 14;
        let ss = 128 - 104 + 2 * se + off;
        sm2 <<= ss;
        let sc = 128 - 104 + 2 * ce + off;
        cm2 <<= sc;
        sm2 = sm2.wrapping_add(cm2);
        let mut h = high(sm2) as i64;
        let ixu = ixx.to_bits();
        let ixm = ((ixu & (!0u64 >> 12)) | (1u64 << 52)) as i64;
        let ixe = (ixu >> 52) as i64 - 0x3ff;
        let mut dc = mh(h, ixm);
        let mut dsm2 = imul(dc, (cm >> 1) as i64) as u128;
        dsm2 <<= 13;
        sm2 = sm2.wrapping_sub(dsm2);
        let mut dsm3 = imul(dc, dc) as u128;
        let sc = 28 - ixe * 2;
        if sc >= 0 {
            dsm3 >>= sc;
        } else {
            dsm3 <<= -sc;
        }
        sm2 = sm2.wrapping_add(dsm3);
        let k = ixe - ce;
        let ss = 24 + k;
        let big_cm = u128::from(cm) << 64;
        // For ss >= 64 (an argument very near 1) the C's shifts are out of range; x86-64 masks
        // the count to 6 bits, which `wrapping_shl` and `wrapping_shr` do.
        let d = u128::from((dc as u64).wrapping_shl(ss as u32))
            | (u128::from(dc.wrapping_shr((64 - ss) as u32) as u64) << 64);
        let mut big_cm = big_cm.wrapping_sub(d);
        h = (sm2 >> 14) as i64;
        dc = mh(h, ixm);
        let ss = 26 - k;
        if ss >= 0 {
            big_cm = big_cm.wrapping_sub((i128::from(dc) >> ss) as u128);
        } else {
            big_cm = big_cm.wrapping_sub((dc as u128) << -ss);
        }
        fi = (u128::from(0x03243f6a8885a308u64) << 64) | u128::from(0xd313198a2e037073u64);
        fi = fi.wrapping_mul(u128::from((64 - indx) as u64));
        if indx == 0 {
            big_cm >>= -ce - 7;
            let c_2 = sqr_u(big_cm);
            let z = pasin(c_2);
            big_cm = big_cm.wrapping_add(m_uu(big_cm, z));
            fi = fi.wrapping_sub(big_cm >> 7);
        } else {
            let first = mu_u(sm >> -se, ACC_S[(indx - 1) as usize]);
            let second = m_uu(big_cm, ACC_S[(63 - indx) as usize]) >> -ce;
            let mut v = first.wrapping_sub(second) as i128;
            let msk = v >> 127;
            let v2 = sqr_u(v as u128).wrapping_sub((msk & v.wrapping_add(v)) as u128);
            let v2 = v2 << 14;
            let p = pasin(v2);
            v = (v as u128).wrapping_add(m_uu(p, v as u128).wrapping_sub((msk as u128) & p))
                as i128;
            fi = fi.wrapping_add(v as u128);
        }
        se = 0x3fe;
    }
    fi = times_inverse_pi(fi);
    finish::<R>(fi, se, xsign, true)
}
