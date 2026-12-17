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
// Source map: `splt`, `sprod` and `poly3` are tgamma.c lines 175-208, `as_tgamma_database` lines 210-287 (its table is `DB`) and `as_tgamma_accurate` lines 305-629. The C raises the underflow exception where it makes a subnormal result and sets errno; here the flags are computed in `status.rs`, and errno is not set.

//! The accurate path of `tgamma` (`as_tgamma_accurate` of CORE-MATH) and the
//! table of its exceptions, with every operation in the rounding mode `R`.

use super::accurate_tables::{C_SMALL, CC_SMALL};
use super::accurate_tables_a::{CH_96, CH_128, CH_160, CL_96, CL_128, CL_160};
use super::accurate_tables_b::{CH_26, CH_32, CH_64, CL_26, CL_32, CL_64};
use super::accurate_tables_c::{CH_0, CH_8, CH_16, CL_0, CL_8, CL_16};
use super::tables::DB;
use crate::b;
use crate::modefloat::{F, f, fasttwosum, fm, muldd3, mulddd, polyddd, sumdd, twosum};
use crate::rounding::Rounding;

/// `splt` of CORE-MATH: `x` split into `xh + xl` where the ulp of `xh` is 2^-25
/// (exact if |x| <= 2^26).
#[inline(always)]
fn splt<R: Rounding>(x: F<R>) -> (F<R>, F<R>) {
    let off = f(b(0x41a8000000000000));
    let xh = (x + off) - off;
    (xh, x - xh)
}

/// `sprod` of CORE-MATH: `x` times `x0 + x1 + x2` as `(l0, l1, l2)`.
#[inline(always)]
fn sprod<R: Rounding>(x: F<R>, x0: F<R>, x1: F<R>, x2: F<R>) -> (F<R>, F<R>, F<R>) {
    let z0 = x * x0;
    let z0l = fm(x, x0, -z0);
    let z1 = x * x1;
    let z2 = x * x2 + fm(x, x1, -z1);
    let (z0, e) = splt(z0);
    let (e, z0l) = fasttwosum(e, z0l);
    let (l1, e) = twosum(e, z1);
    let l2 = e + z0l + z2;
    (z0, l1, l2)
}

/// `poly3` of CORE-MATH: a polynomial in `d` whose leading coefficients `ch` are
/// short doubles (so the products with powers of `d` are exact) and whose
/// trailing ones `cl` are double-doubles, as `(sum, error)`.
#[inline(always)]
fn poly3<R: Rounding>(d: F<R>, ch: &[f64], cl: &[[f64; 2]]) -> (F<R>, F<R>) {
    let (mut t0, mut t1, mut t2) = (f::<R>(1.0), f::<R>(0.0), f::<R>(0.0));
    let (mut s0, mut s1, mut s2) = (f::<R>(ch[0]), f::<R>(0.0), f::<R>(0.0));
    for &c in &ch[1..] {
        (t0, t1, t2) = sprod(d, t0, t1, t2);
        s0 = s0 + t0 * c;
        let (fh, fl) = mulddd(f(c), t1, t2);
        (s1, s2) = sumdd(s1, s2, fh, fl);
    }
    let (fh, fl) = polyddd(d, cl, f(0.0));
    (s1, s2) = sumdd(s1, s2, fh, fl);
    (s0, s1) = fasttwosum(s0, s1);
    (s1, _) = fasttwosum(s1, s2);
    (s0, s1)
}

/// `as_tgamma_database` of CORE-MATH: the result of `x` from the table of the
/// arguments whose rounding the approximation cannot decide, `f` otherwise.
#[inline(never)]
fn database<R: Rounding>(x: f64, result: f64) -> f64 {
    let (mut a, mut b_) = (0i32, DB.len() as i32 - 1);
    let mut m = (a + b_) / 2;
    while a <= b_ {
        // binary search
        let row = &DB[m as usize];
        if row[0] < x {
            a = m + 1;
        } else if row[0] == x {
            return (f::<R>(row[1]) + row[2]).v();
        } else {
            b_ = m - 1;
        }
        m = (a + b_) / 2;
    }
    result
}

/// `as_tgamma_accurate` of CORE-MATH: the correctly rounded gamma(x) in the
/// mode `R`, every operation of the C rounded in that mode. The subnormal
/// range of the result is produced by the C's own bit manipulation.
#[inline(never)]
pub(super) fn tgamma_accurate<R: Rounding>(x: f64) -> f64 {
    let xf = f::<R>(x);
    if x.abs() < 0.25 {
        return small::<R>(xf);
    }
    let ix = x.floor();
    let d = 2.0 * (xf - f::<R>(ix + 0.5));
    let i = ix as i32;
    let (mut fh, mut fl);
    let (jm, mut eoff): (i32, i32);
    if i > 159 {
        (fh, fl) = poly3(d, &CH_160, &CL_160);
        (jm, eoff) = (160 - i, 942);
    } else if i > 127 {
        (fh, fl) = poly3(d, &CH_128, &CL_128);
        (jm, eoff) = (128 - i, 713);
    } else if i > 95 {
        (fh, fl) = poly3(d, &CH_96, &CL_96);
        (jm, eoff) = (96 - i, 495);
    } else if i > 63 {
        (fh, fl) = poly3(d, &CH_64, &CL_64);
        (jm, eoff) = (64 - i, 293);
    } else if i > 31 {
        (fh, fl) = poly3(d, &CH_32, &CL_32);
        (jm, eoff) = (32 - i, 115);
    } else if i > 25 {
        (fh, fl) = poly3(d, &CH_26, &CL_26);
        (jm, eoff) = (26 - i, 86);
    } else if i > 15 {
        (fh, fl) = poly3(d, &CH_16, &CL_16);
        (jm, eoff) = (16 - i, 42);
    } else if i > 7 {
        (fh, fl) = poly3(d, &CH_8, &CL_8);
        (jm, eoff) = (8 - i, 14);
    } else {
        (fh, fl) = poly3(d, &CH_0, &CL_0);
        (jm, eoff) = (4 - i, 3);
    }

    let (mut wh, mut wl) = (f::<R>(1.0), f::<R>(0.0));
    if jm != 0 {
        if jm > 0 {
            let (mut xph, mut xpl) = (xf, f::<R>(0.0));
            wh = xph;
            for _ in 1..jm {
                let l;
                if xph.v().abs() > 1.0 {
                    (xph, l) = fasttwosum(xph, f(1.0));
                } else {
                    (xph, l) = fasttwosum(f(1.0), xph);
                }
                xpl = xpl + l;
                (xph, xpl) = fasttwosum(xph, xpl);
                (wh, wl) = muldd3(xph, xpl, wh, wl);
                if wh.v().abs() > b(0x6050000000000000) {
                    wh = wh * b(0x20b0000000000000);
                    wl = wl * b(0x20b0000000000000);
                    eoff -= 500;
                }
            }
        } else {
            let (mut xph, mut xpl) = (xf - 1.0, f::<R>(0.0));
            wh = xph;
            for _ in 0..(-1 - jm) {
                let l;
                (xph, l) = fasttwosum(xph, f(-1.0));
                xpl = xpl + l;
                (xph, xpl) = fasttwosum(xph, xpl);
                (wh, wl) = muldd3(xph, xpl, wh, wl);
            }
        }
    }

    if jm > 0 {
        let rh = 1.0 / wh;
        let rl = (fm(rh, -wh, f(1.0)) - wl * rh) * rh;
        (fh, fl) = muldd3(fh, fl, rh, rl);
    } else if jm < 0 {
        (fh, fl) = muldd3(fh, fl, wh, wl);
    }

    // The C reads the rounding mode off the result of a few sums that only the
    // directed modes round away from zero, and corrects the sum `fl` for the
    // rounding errors of the products above accordingly.
    let mut crr = f::<R>(0.0);
    let (p54, p107, p53) = (
        b(0x3c90000000000000),
        b(0x3940000000000000),
        b(0x3ca0000000000000),
    );
    if jm <= 0 {
        crr = ((f(p54) + p107) - p54) + ((f(p53) - p107) - p53);
        fl = fl + fh * (f(f64::from(jm)) * crr);
    } else {
        let op = f::<R>(p53) - p107;
        let om = -f::<R>(p53) + p107;
        if op.v() == -om.v() {
            crr = p53 - op;
        }
        fl = fl - fh * (f(f64::from(jm - 5)) * crr * 1.04);
    }

    let eps = f::<R>(b(0x398e000000000000)) * fh;
    let ub = fh + (fl + eps);
    let lb = fh + (fl - eps);
    let mut res = (fh + fl).v().to_bits();
    let re = ((res >> 52) & 0x7ff) as i64;
    if re + i64::from(eoff) <= 0 {
        // subnormal case
        res = res.wrapping_sub(((i64::from(eoff) + re - 1) as u64) << 52);
        res &= 0xfffu64 << 52;
        let (fh2, l) = fasttwosum(f(f64::from_bits(res)), fh);
        fl = fl + l;
        res = (fh2 + fl).v().to_bits();
        res &= !(0x7ffu64 << 52);
    } else {
        res = res.wrapping_add((eoff as u64) << 52);
    }
    let result = f64::from_bits(res);
    if ub.v() != lb.v() {
        return database::<R>(x, result);
    }
    result
}

/// The branch of `as_tgamma_accurate` for |x| < 1/4.
#[inline(always)]
fn small<R: Rounding>(x: F<R>) -> f64 {
    let c = &C_SMALL;
    let x2 = x * x;
    let x4 = x2 * x2;
    let mut c0 = c[0] + x * c[1] + x2 * (c[2] + x * c[3]);
    let c4 = c[4] + x * c[5] + x2 * (c[6] + x * c[7]);
    c0 = c0 + x4 * c4;

    let cl = x * c0;
    let (ch, cl) = polyddd(x, &CC_SMALL, cl);
    let fh = 1.0 / x;
    let dh = fm(fh, -x, f(1.0));
    let fl = dh * fh;
    let fll = fm(fl, -x, dh) * fh;
    let (fl, fll) = sumdd(fl, fll, ch, cl);
    let (fl, fll) = twosum(fl, fll);
    let (fh, fl) = fasttwosum(fh, fl);
    let (mut fl, fll) = fasttwosum(fl, fll);
    let (_, et) = fasttwosum(fh, 2.0 * fl);
    if et.v() == 0.0 {
        if 1.0f64.copysign(fl.v()) * 1.0f64.copysign(fll.v()) > 0.0 {
            fl = fl * (1.0 + b(0x3cd0000000000000));
        } else {
            fl = fl * (1.0 - b(0x3cd0000000000000));
        }
    }
    (fh + fl).v()
}
