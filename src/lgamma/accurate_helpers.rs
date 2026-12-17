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
// Source map: `as_logd_accurate` is lgamma.c lines 1116-1247, `as_sinpipid_accurate` lines 1330-1363 and `as_lgamma_asym_accurate` lines 1365-1454; their tables are in `log_acc_tables.rs`, `sinpi_tables.rs` and `asym_tables.rs`. Every operation is the C's in the rounding mode of its caller.

//! The helpers of the accurate path of `lgamma`, with every operation in the
//! rounding mode `R`: a triple-double logarithm, sin(pi x) and the asymptotic
//! expansion of log(gamma(x)).

use super::asym_tables::{AA_C_LARGE, AA_C_MEDIUM, AA_C_SMALL};
use super::log_acc_tables::{B_ACC, H1, H2, LOGA_C, R1_ACC, R2_ACC};
use super::sinpi_tables::{SPA_C, SPA_S, STPI};
use crate::b;
use crate::modefloat::{F, f, fastsum, fasttwosum, fm, muldd, mulddd, polydd, sumdd};
use crate::rounding::Rounding;

/// `as_logd_accurate` of CORE-MATH: log(x) as a triple-double `(L0, L1, L2)`
/// for a positive `x`.
#[inline(never)]
pub(super) fn as_logd_accurate<R: Rounding>(x: F<R>) -> (F<R>, F<R>, F<R>) {
    let mut t = x.v().to_bits();
    let mut ex = (t >> 52) as i32;
    if ex == 0 {
        let k = t.leading_zeros() as i32;
        t <<= k - 11;
        ex -= k - 12;
    }
    let e = ex - 0x3ff;
    t &= !0u64 >> 12;
    let ed = f::<R>(f64::from(e));
    let i = (t >> (52 - 5)) as usize;
    let d = (t & (!0u64 >> 17)) as i64;
    let (c0, c1) = B_ACC[i];
    let j = t
        .wrapping_add(u64::from(c0) << 33)
        .wrapping_add((i64::from(c1) * (d >> 16)) as u64)
        >> (52 - 10);
    t |= 0x3ffu64 << 52;
    let tf = f::<R>(f64::from_bits(t));
    let (i1, i2) = ((j >> 5) as usize, (j & 0x1f) as usize);
    let r = f::<R>(R1_ACC[i1]) * R2_ACC[i2];
    let o = r * tf;
    let dxl = fm(r, tf, -o);
    let dxh = o - 1.0;
    let (dxh, dxl) = fasttwosum(dxh, dxl);
    let c = &LOGA_C;
    let fl = dxh * (c[6][0] + dxh * (c[7][0] + dxh * c[8][0]));
    let (fh, fl) = polydd(dxh, dxl, &c[..6], fl);
    let (fh, fl) = muldd(dxh, dxl, fh, fl);
    let s2 = H1[i1][2] + H2[i2][2];
    let s1 = H1[i1][1] + H2[i2][1];
    let s0 = H1[i1][0] + H2[i2][0];
    let l0 = b(0x3fe62e42fefa3800) * ed;
    let l1 = b(0x3d2ef35793c76000) * ed;
    let l2 = b(0x3a8cc01f97b57a08) * ed;
    let l0 = l0 + s2;
    let (l1, l2) = sumdd(l1, l2, f(s1), f(s0));
    let (l1, l2) = sumdd(l1, l2, fh, fl);
    let (l0, l1) = fasttwosum(l0, l1);
    let (l1, l2) = fasttwosum(l1, l2);
    (l0, l1, l2)
}

/// `as_sinpipid_accurate` of CORE-MATH: sin(pi x) for 0 <= x < 1 as `(sh, sl)`.
#[inline(never)]
pub(super) fn as_sinpipid_accurate<R: Rounding>(x: F<R>) -> (F<R>, F<R>) {
    let x = (x - 0.5).abs() * 128.0;
    let ix = f::<R>(x.v().round_ties_even());
    let d = ix - x;
    let ky = ix.v() as usize;
    let kx = 64 - ky;
    let (sh, sl) = (f::<R>(STPI[kx][1]), f::<R>(STPI[kx][0]));
    let (ch, cl) = (f::<R>(STPI[ky][1]), f::<R>(STPI[ky][0]));
    let d2h = d * d;
    let d2l = fm(d, d, -d2h);
    let (ph, pl) = polydd(d2h, d2l, &SPA_C, f(0.0));
    let (qh, ql) = polydd(d2h, d2l, &SPA_S, f(0.0));
    let (ph, pl) = mulddd(d, ph, pl);
    let (ph, pl) = muldd(sh, sl, ph, pl);
    let (qh, ql) = muldd(ch, cl, qh, ql);
    let (ch, cl) = fastsum(qh, ql, ph, pl);
    let (ch, cl) = mulddd(d, ch, cl);
    fastsum(sh, sl, ch, cl)
}

/// `as_lgamma_asym_accurate` of CORE-MATH: the asymptotic expansion of
/// log(gamma(xh + xl)), a triple-double `(l0x, l1x, l2x)`.
#[inline(never)]
pub(super) fn as_lgamma_asym_accurate<R: Rounding>(xh: F<R>, xl: F<R>) -> (F<R>, F<R>, F<R>) {
    // x*ln(x) - x - 0.5*ln(x) + 0.5*ln(2*pi)
    // (x-0.5)*ln(x) - (x - 0.5) - 0.5 + 0.5*ln(2*pi)
    // (x-0.5)*(ln(x)-1) + 0.5*(ln(2*pi)-1)
    let (mut l0, mut l1, mut l2) = as_logd_accurate(xh);
    let (mut l0x, mut l1x, mut l2x);
    if xh.v() < b(0x4770000000000000) {
        let zh = 1.0 / xh;
        let dz = xl * zh;
        let zl = (fm(zh, -xh, f(1.0)) - dz) * zh;
        if xl.v() != 0.0 {
            let (dl1, mut dl2) = mulddd(xl, zh, fm(zh, -xh, f(1.0)) * zh);
            dl2 = dl2 - dl1 * dl1 / 2.0;
            (l1, l2) = sumdd(l1, l2, dl1, dl2);
        }

        let (wh, wl);
        if (xh.v().to_bits() >> 52) > 0x3ff + 51 {
            wh = xh;
            wl = xl - 0.5;
        } else {
            wh = xh - 0.5;
            wl = xl;
        }
        l0 = l0 - 1.0;

        l0x = l0 * wh;
        let l0xl = fm(l0, wh, -l0x);
        l1x = l1 * wh;
        let l1xl = fm(l1, wh, -l1x);
        l2x = l2 * wh;

        (l1x, l2x) = sumdd(l1x, l2x, l0xl, l1xl);
        (l1x, l2x) = sumdd(l1x, l2x, l0 * wl, l1 * wl);
        let (z2h, z2l) = muldd(zh, zl, zh, zl);
        let c: &[[f64; 2]] = if xh.v() >= 48.0 {
            &AA_C_LARGE
        } else if xh.v() >= 14.5 {
            &AA_C_MEDIUM
        } else {
            &AA_C_SMALL
        };
        (l1x, l2x) = sumdd(l1x, l2x, f(c[0][0]), f(c[0][1]));
        let (fh, fl) = polydd(z2h, z2l, &c[1..], f(0.0));
        let (fh, fl) = muldd(zh, zl, fh, fl);
        (l1x, l2x) = sumdd(l1x, l2x, fh, fl);
        (l0x, l1x) = fasttwosum(l0x, l1x);
        (l1x, l2x) = fasttwosum(l1x, l2x);
    } else {
        let wl = xl - 0.5;
        l0 = l0 - 1.0;
        l0x = l0 * xh;
        let l0xl = fm(l0, xh, -l0x);
        l1x = l1 * xh;
        let l1xl = fm(l1, xh, -l1x);
        l2x = l2 * xh;
        (l1x, l2x) = sumdd(l1x, l2x, l0xl, l1xl);
        (l1x, l2x) = sumdd(l1x, l2x, l0 * wl, l1 * wl);
    }
    (l0x, l1x, l2x)
}
