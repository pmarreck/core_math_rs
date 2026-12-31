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
// Source map: `accurate_path` is the C's function of that name (the C's `set_flag(flag)` restores of the status word are the recorder `F`, see `status.rs`); `exp2_2`, `log2p1_accurate`, `p2`, `q2`, `fast_two_sum`, `a_mul`, `s_mul` and `d_mul` are the C's, with every operation rounded in the mode `R` (`src/rounding/ops.rs`); `is_exact_or_midpoint` is the C's (its `isint` is that of `src/powf`), with the integers as the C has them, its `1.0 + (double) x` in the mode and its perfect-square test (`round(sqrt(m))` squared, in double) done in integers. The tables are in accurate_tables.rs.

//! The accurate path of `compoundf`: the double-double logarithm and exponential, and the test
//! of the arguments whose result is exact or a midpoint.

use super::accurate_tables::{ERR, P2, Q2, SCALE, XMAX};
use super::tables::{EXP2_T, EXP2_U, INV, LOG2INV};
use super::{ONE_EXPONENT, add32, convert_flags};
use crate::powf;
use crate::powf::isint;
use crate::round_ties_even;
use crate::rounding::ops::{add, fma, mul, sub};
use crate::rounding::record::Flags;
use crate::rounding::record::convert_status;
use crate::rounding::{Rounding, RoundingMode, mul32, to_f32};
use crate::status::Status;

/// `fast_two_sum` of the C: `s + t = a + b` for |a| >= |b|.
#[inline(always)]
fn fast_two_sum<R: Rounding>(a: f64, b: f64) -> (f64, f64) {
    let s = add::<R>(a, b);
    let e = sub::<R>(s, a);
    (s, sub::<R>(b, e))
}

/// `a_mul` of the C: `hi + lo = a * b`.
#[inline(always)]
fn a_mul<R: Rounding>(a: f64, b: f64) -> (f64, f64) {
    let hi = mul::<R>(a, b);
    (hi, fma::<R>(a, b, -hi))
}

/// `s_mul` of the C: `a * (bh + bl)`.
#[inline(always)]
fn s_mul<R: Rounding>(a: f64, bh: f64, bl: f64) -> (f64, f64) {
    let (hi, lo) = a_mul::<R>(a, bh);
    (hi, fma::<R>(a, bl, lo))
}

/// `d_mul` of the C: `(ah + al) * (bh + bl) - (al * bl)`.
#[inline(always)]
fn d_mul<R: Rounding>(ah: f64, al: f64, bh: f64, bl: f64) -> (f64, f64) {
    let (hi, s) = a_mul::<R>(ah, bh);
    let t = fma::<R>(al, bh, s);
    (hi, fma::<R>(ah, bl, t))
}

/// `p2` of the C: a double-double approximation of log2(1 + zh + zl) for |zh| <= 1/64 + 2^-51.508
/// and |zl| < 2^-58, with relative error < 2^-91.196.
#[inline(always)]
fn p2<R: Rounding>(zh: f64, zl: f64) -> (f64, f64) {
    let p = &P2;
    // terms of degree 7 or more in double precision only
    let mut h = p[4 + 13];
    for i in (7..=12).rev() {
        h = fma::<R>(h, zh, p[4 + i]);
    }
    // now evaluate in double-double
    let (mut hh, mut l) = s_mul::<R>(h, zh, zl);
    let mut t;
    (hh, t) = fast_two_sum::<R>(p[10], hh);
    l = add::<R>(l, t); // h+l = h_old*z + p[6]
    (hh, l) = d_mul::<R>(hh, l, zh, zl);
    (hh, t) = fast_two_sum::<R>(p[8], hh);
    l = add::<R>(l, add::<R>(t, p[9])); // h+l = (h_old+l_old)*z + p[5]
    for (high, low) in [(6, 7), (4, 5), (2, 3), (0, 1)] {
        (hh, l) = d_mul::<R>(hh, l, zh, zl);
        (hh, t) = fast_two_sum::<R>(p[high], hh);
        l = add::<R>(l, add::<R>(t, p[low]));
    }
    // final multiplication by z
    d_mul::<R>(hh, l, zh, zl)
}

/// `q2` of the C: for |h| <= 2^-6 and |l| <= 2^-58, a double-double approximation of 2^(h+l).
#[inline(always)]
fn q2<R: Rounding>(h: f64, l: f64) -> (f64, f64) {
    let q = &Q2;
    let h2 = mul::<R>(h, h);
    let c7 = fma::<R>(q[11], h, q[10]);
    let mut c5 = fma::<R>(q[9], h, q[8]);
    c5 = fma::<R>(c7, h2, c5);
    // since ulp(c5*h^5) <= 2^-86, we still compute c5*z as double
    let qh = mul::<R>(c5, h);
    let (mut qh, mut ql) = fast_two_sum::<R>(q[7], qh);
    let mut t;
    // multiply by h+l
    (qh, ql) = d_mul::<R>(qh, ql, h, l);
    // add coefficient of degree 3
    (qh, t) = fast_two_sum::<R>(q[5], qh);
    ql = add::<R>(ql, add::<R>(t, q[6]));
    // multiply by h+l and add coefficient of degree 2
    (qh, ql) = d_mul::<R>(qh, ql, h, l);
    (qh, t) = fast_two_sum::<R>(q[3], qh);
    ql = add::<R>(ql, add::<R>(t, q[4]));
    // multiply by h+l and add coefficient of degree 1
    (qh, ql) = d_mul::<R>(qh, ql, h, l);
    (qh, t) = fast_two_sum::<R>(q[1], qh);
    ql = add::<R>(ql, add::<R>(t, q[2]));
    // multiply by h+l and add coefficient of degree 0
    (qh, ql) = d_mul::<R>(qh, ql, h, l);
    (qh, t) = fast_two_sum::<R>(q[0], qh);
    ql = add::<R>(ql, t);
    (qh, ql)
}

/// `log2p1_accurate` of the C: for -1 < x < 2^128 a double-double approximation of log2(1+x), with
/// relative error bounded by 2^-91.123.
#[inline(always)]
fn log2p1_accurate<R: Rounding>(x: f64) -> (f64, f64) {
    let (mut h, mut l);
    if 1.0 >= x {
        // then 1.0 >= |x| since x > -1
        if x.abs() >= f64::from_bits(0x3ca0_0000_0000_0000) {
            // 2^-53: exact by Lemma 1 condition (ii)
            (h, l) = fast_two_sum::<R>(1.0, x);
        } else {
            (h, l) = (1.0, x); // exact
        }
    } else {
        // fast_two_sum() is exact when |x| < 2^54 by Lemma 1 condition (ii)
        (h, l) = fast_two_sum::<R>(x, 1.0);
    }
    // now h + l = 1 + x + eps with |eps| <= 2^-105 |h| and |l| <= ulp(h)
    let v = h.to_bits();
    let m = v & 0xf_ffff_ffff_ffff;
    let e = (v >> 52) as i64 - 0x3ff + i64::from(m >= 0x6a09e667f3bcd);
    // 2^e/sqrt(2) < h < 2^e*sqrt(2), with -29 <= e <= 128: divide h and l by 2^e, a power of two
    // whose product stays in the normal range for h, and for l (|l| <= ulp(h))
    h *= SCALE[(e + 29) as usize];
    l *= SCALE[(e + 29) as usize];
    // now |h| < sqrt(2) and |l| <= ulp(h) <= 2^-52: 1 + x ~ 2^e * (h + l)
    // add 2 so that the sum is always in the binade [2, 4)
    let v = add::<R>(2.0, h).to_bits();
    let i = ((v >> 45) - 0x2002d) as usize; // h is near 1/2+(i+13)/64
    let r = INV[i];
    let zh = fma::<R>(r, h, -1.0); // exact, -1/64 <= zh <= 1/64
    let zl = mul::<R>(r, l);
    // zh + zl = r*(h+l)-1; log2(h+l) = -log2(r) + log2(1+zh+zl)
    let (zh, zl) = fast_two_sum::<R>(zh, zl);
    // now |zh| <= 1/64 + 2^-51.508 and |zl| < 2^-58
    let (ph, pl) = p2::<R>(zh, zl);
    // |log2inv[i][0]| < 1 and e is an integer: the precondition of fast_two_sum is fulfilled
    let (mut h, mut l) = fast_two_sum::<R>(e as f64, LOG2INV[i][0]);
    l = add::<R>(l, LOG2INV[i][1]);
    // e + log2(h+l) ~ rh + rl + ph + pl
    let t;
    (h, t) = fast_two_sum::<R>(h, ph);
    l = add::<R>(l, add::<R>(t, pl));
    (h, l)
}

/// The sum 1 + x of the C's `y == 1.0f` branch in the mode, with the flags of the float addition:
/// inexact where the sum is not a float, and overflow where it exceeds the largest float.
#[inline(always)]
fn add_one<R: Rounding, F: Flags>(x: f32, flags: &mut F) -> f32 {
    let res = add32::<R>(1.0, x);
    if F::ON {
        // 1 + x exactly as a sum of two doubles (the TwoSum of 1.0 and x is exact)
        let (xd, one) = (f64::from(x), 1.0f64);
        let (s, e) = if xd.abs() > 1.0 {
            let s = xd + one;
            (s, one - (s - xd))
        } else {
            let s = one + xd;
            (s, xd - (s - one))
        };
        if e != 0.0 || f64::from(res) != s {
            flags.raise(Status::INEXACT);
        }
        if res.is_infinite() {
            flags.raise(Status::OVERFLOW | Status::INEXACT);
        }
    }
    res
}

/// The C's `exp2_2` delegates an ambiguous rounding to a process exit.
/// Here `give_up` handles the known failures using the exact power.
/// `h + l` approximates `y*log2(1+x)` with relative error < 2^-91.120, and
/// `|l/h| < 2^-48.445`; `exact` is whether `(1+x)^y` is exact or a midpoint.
fn exp2_2<R: Rounding, F: Flags>(
    h: f64,
    l: f64,
    x: f32,
    y: f32,
    exact: bool,
    flags: &mut F,
) -> f32 {
    if y == 1.0 {
        flags.clear(); // restore flags
        return add_one::<R, F>(x, flags);
    }
    let k = round_ties_even(h); // |k| <= 150
    // check easy cases h+l is tiny thus 2^(h+l) rounds to 1, 1- or 1+
    if k == 0.0 && h.abs() <= f64::from_bits(0x3e67_1547_6af0_d4c8) {
        // 0x1.715476af0d4c8p-25: h*0.5 is exact
        flags.raise(Status::INEXACT);
        return to_f32::<R>(add::<R>(1.0, h * 0.5));
    }
    // r = h - k, |r| <= 1/2, exact; r is an integer multiple of ulp(h), so fast_two_sum() is exact
    let r = h - k;
    let (h, l) = fast_two_sum::<R>(r, l);
    // add 2^-6 (3.015625 = 3 + 2^-6) so that i is rounded to nearest
    let v = add::<R>(3.015625, h).to_bits(); // 2.5 <= v <= 3.5015625
    let i = ((v >> 46) - 0x10010) as usize; // 0 <= i <= 32
    // h is near (i-16)/2^5: the difference is exact; now |h| <= 2^-6
    let h = h - EXP2_T[i];
    // 2^(h+l) = 2^k * exp2_U[i] * 2^(h+l)
    let (h, l) = fast_two_sum::<R>(h, l); // renormalize: now |l| <= ulp(2^-6) = 2^-58
    let (qh, ql) = q2::<R>(h, l);
    // we have 0.989 < qh < 1.011, |ql| < 2^-51.959, and |qh + ql - 2^(h+l)| < 2^-85.210
    let (qh, ql) = d_mul::<R>(EXP2_U[i][0], EXP2_U[i][1], qh, ql);
    let (qh, ql) = fast_two_sum::<R>(qh, ql); // renormalize
    let shift = (k as i64 * ONE_EXPONENT) as u64;
    // Rounding test: since |ql| < ulp(qh), and the error is less than ulp(qh), it can fail only
    // when the last 53-25 = 28 bits of qh represent a signed number in [-1,1].
    let mut w = qh.to_bits();
    if (w.wrapping_add(1) & 0xfff_ffff) <= 2 {
        let small = k == 0.0 && i == 16 && h.abs() <= f64::from_bits(0x3ed0_0000_0000_0000);
        let err = ERR[usize::from(small)];
        let v = add::<R>(qh, sub::<R>(ql, err))
            .to_bits()
            .wrapping_add(shift);
        let wf = add::<R>(qh, add::<R>(ql, err));
        w = wf.to_bits().wrapping_add(shift);
        let (vf, wf) = (f64::from_bits(v), f64::from_bits(w));
        // When 1+x rounded to 1, the C can select an endpoint as
        // though the power were exact. Keep that conversion only
        // when both endpoints coincide off the 25-bit grid. Then
        // monotonicity fixes the central sum at the same double
        // and no round-to-odd correction is possible.
        let lost = x > 0.0 && x < f32::from_bits(0x2580_0000) && add::<R>(1.0, f64::from(x)) == 1.0;
        if exact || (lost && v == w && (w << 36) != 0) {
            // exact/midpoint case: the one with the more trailing zeros between v.u and w.u is
            // the correct one, except when y=1, handled above
            let (vtz, wtz) = (v.trailing_zeros(), w.trailing_zeros());
            let chosen = if vtz >= wtz { vf } else { wf };
            // Only a proven exact result or midpoint restores the
            // prior flags. A common endpoint off the grid is inexact.
            if exact {
                flags.clear();
            }
            if F::ON {
                flags.raise(convert_status::<R>(chosen));
            }
            return to_f32::<R>(chosen);
        }
        // The C prints a request to report the input and exits where `(float) v.f` and
        // `(float) w.f` differ.
        let (left, right) = (to_f32::<R>(vf), to_f32::<R>(wf));
        if left != right {
            return give_up::<R, F>(x, y, left, flags);
        }
    }
    // multiply qh+ql by 2^k: since 0.989 < qh_in < 1.011 and 0.707 < exp2_U[i] < 1.415, we have
    // 0.69 < qh+ql < 1.44
    let mut v = add::<R>(qh, ql).to_bits();
    // For RNDN, if qh fits exactly in 25 bits, and ql is tiny, so that qh + ql rounds to qh,
    // then we might have a double-rounding issue.
    if (w << 36) == 0 && f64::from_bits(v) == qh && ql != 0.0 {
        v = if ql > 0.0 {
            v.wrapping_add(1)
        } else {
            v.wrapping_sub(1)
        }; // simulate round to odd
    }
    // scale v by 2^k: there is no underflow/overflow in the scaling since |k| <= 150
    let v = f64::from_bits(v.wrapping_add(shift));
    if F::ON {
        flags.raise(Status::INEXACT | convert_flags::<R>(v));
    }
    to_f32::<R>(v)
}

/// The known C exits are square and fourth roots of large x with x^y
/// exactly representable as a float g. Write (1+x)^y = g (1+1/x)^y.
/// When x > 2^25 max(1, |y|), the magnitude of y log(1+1/x) is below
/// 2^-25. For the known positive roots y <= 1, concavity bounds the
/// relative increase by y/x < 2^-25. For y < 0, the relative decrease
/// is less than |y|/x. Both are below half the distance to the adjacent
/// float on that side. Use the sign to choose it for directed rounding.
/// If the exact-power argument does not apply, keep the lower endpoint
/// of the failed rounding test. No such input is currently known.
#[cold]
#[inline(never)]
fn give_up<R: Rounding, F: Flags>(x: f32, y: f32, left: f32, flags: &mut F) -> f32 {
    let large = f64::from(x) > 33_554_432.0 * f64::from(y.abs()).max(1.0);
    if !(large && powf::is_exact(x, y)) {
        return left;
    }
    let g = powf(x, y);
    let above = y > 0.0;
    let bits = g.to_bits();
    let result = match (R::MODE, above) {
        (RoundingMode::Upward, true) => f32::from_bits(bits + 1),
        (RoundingMode::Downward | RoundingMode::TowardZero, false) => f32::from_bits(bits - 1),
        _ => g,
    };
    if F::ON {
        // v is g to within a relative 2^-24 (|y|/x < 2^-25), on the side of y: a double a unit
        // from g stands for it against the thresholds of the conversion
        let ulp = f64::from_bits(0x3cb0_0000_0000_0000); // 2^-52
        let side = if above { 1.0 + ulp } else { 1.0 - ulp };
        flags.raise(Status::INEXACT | convert_flags::<R>(f64::from(g) * side));
    }
    result
}

/// `accurate_path` of the C: the double-double logarithm times `y`, then `exp2_2`.
#[cold]
#[inline(never)]
pub(super) fn accurate_path<R: Rounding, F: Flags>(
    x: f32,
    y: f32,
    exact: bool,
    flags: &mut F,
) -> f32 {
    // At x = 2^e for e >= 80, 1+x can be indistinguishable from x
    // in the double-double logarithm. If e*y is an integer and 2^(e*y)
    // fits, the sign of y determines which side of that float we need.
    if x >= f32::from_bits(0x6780_0000) && x.to_bits() & 0x7f_ffff == 0 {
        let e = ((x.to_bits() >> 23) - 127) as i32;
        let f = mul32::<R>(e as f32, y) as i32;
        // e has at most seven bits and y has at most 24. The double
        // product is exact, as is the scaling of 1 +/- 2^-26 below.
        if f64::from(f) == f64::from(e) * f64::from(y) && (-149..=127).contains(&f) {
            let power = f64::from_bits(((f + 1023) as u64) << 52);
            let delta = f64::from_bits(0x3e50_0000_0000_0000);
            let value = power * if y > 0.0 { 1.0 + delta } else { 1.0 - delta };
            if F::ON {
                flags.raise(convert_status::<R>(value));
            }
            return to_f32::<R>(value);
        }
    }
    let (h, l) = log2p1_accurate::<R>(f64::from(x));
    // h + l is a double-double approximation of log2(1+x), with relative error bounded by
    // 2^-91.123 and |l| < 2^-48.574 |h|
    let (h, l) = s_mul::<R>(f64::from(y), h, l);
    exp2_2::<R, F>(h, l, x, y, exact, flags)
}

/// The exponent and the odd significand of a float: `m * 2^e` with `m` odd (the C's block of
/// `is_exact_or_midpoint`, which counts the subnormal exponent as -149).
fn odd_float(bits: u32) -> (u32, i32) {
    let mut n = bits & 0x7f_ffff;
    let mut f = ((bits << 1) >> 24) as i32 - 0x96;
    if f >= -149 {
        n |= 0x80_0000;
    } else {
        // subnormal numbers
        f += 1;
    }
    let t = n.trailing_zeros();
    (n >> t, f + t as i32)
}

/// The odd significand and the exponent of the double `1 + x` the C works with: `m * 2^e` with
/// `m` odd (its block for a double, whose exponent counts down to -1074).
fn odd_double(bits: u64, e: i32) -> (u64, i32) {
    let mut m = bits & 0xf_ffff_ffff_ffff;
    let mut e = e;
    if e >= -1074 {
        m |= 0x10_0000_0000_0000;
    } else {
        // subnormal numbers
        e += 1;
    }
    let t = m.trailing_zeros();
    (m >> t, e + t as i32)
}

/// The integer `s` with `s * s = m`, if there is one: the C's `round(sqrt(m))` squared, which is
/// `m` for a perfect square (the root is exact in every mode) and not for any other `m`.
pub(super) fn exact_root(m: u64) -> Option<u64> {
    let s = m.isqrt();
    (s * s == m).then_some(s)
}

/// `is_exact_or_midpoint` of the C: whether `(1+x)^y` is exact or a midpoint in binary32, with
/// `midpoint` set where it is a midpoint (`false` on entry). Adapted in the C from `is_exact` of
/// `powf`.
pub(super) fn is_exact_or_midpoint<R: Rounding>(x: f32, y: f32, midpoint: &mut bool) -> bool {
    let (v, w) = (x.to_bits(), y.to_bits());
    // All cases such that (1+x)^y might be exact are: x = 0, y an integer with 0 <= y <= 15
    // (3^16 has 26 bits), y < 0 with 1+x = 2^e and |y| = n*2^-k with 2^k dividing e, y > 0 with
    // y = n*2^f, -4 <= f <= -1 and 1 <= n <= 15. In the last three the low 16 bits of y are zero.
    if (v << 1) != 0 && (w << 16) != 0 {
        return false;
    }
    if (v << 1) == 0 {
        return true; // x = 0: never a midpoint
    }
    // A positive x below 2^-52 can disappear entirely when 1+x
    // rounds down in binary64. The exact sum then has more than
    // 53 significant bits and cannot justify clearing inexact.
    let e = ((v << 1) >> 24) as i32 - 0x96;
    if !(-76..30).contains(&e) || x.abs() == f32::from_bits(0x2500_0000) {
        return false;
    }
    if x > 0.0 && x < f32::from_bits(0x2580_0000) {
        return false;
    }
    // 1.0 + (double) x, a double sum in the mode; recompute e for 1+x: ulp53(1+x) = 2^e
    let vd = add::<R>(1.0, f64::from(x)).to_bits();
    let e = ((vd << 1) >> 53) as i32 - 0x433;
    if y >= 0.0 && isint(y) {
        let (m, e) = odd_double(vd, e);
        // 1+x = m*2^e with m odd
        if y == 0.0 || y == 1.0 {
            *midpoint = m > 0x100_0000;
            return true;
        }
        if m == 1 {
            let product = f64::from(y) * f64::from(e);
            return (-149.0..128.0).contains(&product); // never midpoint
        }
        // now for 15 < y it cannot be exact
        if 15.0 < y {
            return false;
        }
        let y_int = y as i32;
        if m > XMAX[y_int as usize] {
            return false;
        }
        // |x^y| = m^y * 2^(e*y)
        let mut my = m * m;
        for _ in 2..y_int {
            my *= m;
        }
        // 2^(t-1) <= m^y < 2^t thus 2^(e*y + t - 1) <= |(1+x)^y| < 2^(e*y + t)
        let t = 64 - my.leading_zeros() as i32;
        let ez = e.wrapping_mul(y_int).wrapping_add(t);
        if ez <= -149 || 128 < ez {
            return false;
        }
        // since m is odd, x^y is an odd multiple of 2^(e*y)
        *midpoint = my > 0x100_0000;
        return e.wrapping_mul(y_int) >= -149;
    }
    // |y| = n*2^f with n odd
    let (n, f) = odd_float(w);
    // |1+x| = m*2^e with m odd
    let (mut m, mut e) = odd_double(vd, e);
    if y < 0.0 {
        // The only cases where (1+x)^y might be exact: (a) y integer and 1+x = 2^e, (b) y = -n/2^k
        // with k >= 1 and 1+x = 2^e with 2^k dividing e.
        if m != 1 {
            return false;
        }
        // now |1+x| = 2^e with e <> 0: in case (a), f >= 0; in case (b), f < 0 and k = -f
        let t = (e as u32).trailing_zeros() as i32;
        if -f > t {
            return false; // only possible with (b), when 2^k does not divide e
        }
        // (the shifts by 32 or more of the C act as the hardware's: the count mod 32)
        let magnitude = if f >= 0 {
            e.wrapping_abs().wrapping_shl(f as u32)
        } else {
            e.wrapping_abs().wrapping_shr((-f) as u32)
        };
        let ez = (if e >= 0 { -magnitude } else { magnitude }).wrapping_mul(n as i32);
        return (-149..128).contains(&ez);
    }
    // now y > 0, y is not an integer, y = n*2^f with n odd and f < 0: (1+x) must be an exact (2^k)th
    // power with k = -f; try to extract a square from m*2^e, k times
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
    let mut my = m as u32;
    let mut n0 = n;
    while n0 > 1 {
        n0 -= 1;
        my = my.wrapping_mul(m as u32);
    }
    let t = 32 - my.leading_zeros() as i32;
    // x^y is an odd multiple of 2^(e*n): e*n >= -149, and e*n + t <= 128
    let en = e.wrapping_mul(n as i32);
    -149 <= en && en.wrapping_add(t) <= 128
}
