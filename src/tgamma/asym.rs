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
// Source map: `as_logd` is tgamma.c lines 858-934, `as_sinpid` lines 971-996, `as_expd` lines 1033-1056 and `as_lgamma_asym` lines 1058-1105; the C's tables are in `asym_tables.rs`. They run in round-to-nearest in every mode: the error bound of the fast path covers the modes.

//! The helpers of the fast path of `tgamma` that work in round-to-nearest: a
//! logarithm, an exponential, sin(pi x) and the asymptotic expansion of
//! log(gamma(x)), each returning a double-double.

use super::asym_tables::{
    ASYM_C_LARGE, ASYM_C_SMALL, B, E0, E1, EXP_C, L1, L2, LOG_C, R1, R2, SINPI_C, SINPI_S, ST,
};
use crate::b;
use crate::fma::fma;
use crate::modefloat::{F, f, fastsum, fasttwosum, muldd, mulddd, polyd, polydd};
use crate::rounding::Nearest;

/// A double of the fast path: its operators are the hardware's, in round-to-nearest.
pub(super) type N = F<Nearest>;

/// `as_logd` of CORE-MATH: log(x) as a double-double `(lh, ll)`, for a positive `x`.
#[inline(never)]
pub(super) fn as_logd(x: N) -> (N, N) {
    let mut t = x.v().to_bits();
    let ex = (t >> 52) as i32;
    let e = ex - 0x3ff;
    t &= !0u64 >> 12;
    let ed = f::<Nearest>(f64::from(e));
    let i = (t >> (52 - 5)) as usize;
    let d = (t & (!0u64 >> 17)) as i64;
    let (c0, c1) = B[i];
    let j = t
        .wrapping_add(u64::from(c0) << 33)
        .wrapping_add((i64::from(c1) * (d >> 16)) as u64)
        >> (52 - 10);
    t |= 0x3ffu64 << 52;
    let tf = f::<Nearest>(f64::from_bits(t));
    let (i1, i2) = ((j >> 5) as usize, (j & 0x1f) as usize);
    let r = R1[i1] * R2[i2];
    let o = r * tf;
    let dxl = fma(r, tf.v(), -o.v());
    let dxh = o - 1.0;
    let dx = f::<Nearest>(fma(r, tf.v(), -1.0));
    let dx2 = dx * dx;
    let c = &LOG_C;
    let ff = dx2 * ((c[0] + dx * c[1]) + dx2 * (c[2] + dx * c[3]));
    let lt = (L1[i1][1] + L2[i2][1]) + ed * b(0x3fe62e42fef80000);
    let lh = lt + dxh;
    let mut ll = (lt - lh) + dxh;
    ll = ll + ((L1[i1][0] + L2[i2][0]) + b(0x3db1cf79abc9e3b4) * ed) + f(dxl);
    ll = ll + ff;
    (lh, ll)
}

/// `as_sinpid` of CORE-MATH: sin(pi x) for 0 <= x < 1, a double-double `(sh, sl)`.
#[inline(never)]
pub(super) fn as_sinpid(x: N) -> (N, N) {
    let x = (x - 0.5).abs() * 128.0;
    let ix = f::<Nearest>(x.v().round_ties_even());
    let d = ix - x;
    let d2 = d * d;
    let ky = ix.v() as usize;
    let kx = 64 - ky;
    let (sh, sl) = (f::<Nearest>(ST[kx][1]), f::<Nearest>(ST[kx][0]));
    let (ch, cl) = (f::<Nearest>(ST[ky][1]), f::<Nearest>(ST[ky][0]));
    let c = &SINPI_C;
    let c0 = b(0xbbd692b66e3cf6e8);
    let s = &SINPI_S;
    let s0 = b(0x3c31a624b88c9448);
    let p = d2 * (c[1] + d2 * (c[2] + d2 * c[3]));
    let q = d2 * (s[1] + d2 * (s[2] + d2 * s[3]));
    let (qh, ql) = fasttwosum(f(s[0]), q);
    let ql = ql + s0;
    let (ch, cl) = muldd(qh, ql, ch, cl);
    let (th, tl) = fasttwosum(f(c[0]), p);
    let tl = tl + c0;
    let (th, tl) = mulddd(d, th, tl);
    let (ph, pl) = muldd(th, tl, sh, sl);
    let (ch, cl) = fastsum(ch, cl, ph, pl);
    let (ch, cl) = mulddd(d, ch, cl);
    fastsum(sh, sl, ch, cl)
}

/// `as_expd` of CORE-MATH: exp(x + l) as a double-double `(rh, rl)` times 2^`e`,
/// returned as `(rh, rl, e)`.
#[inline(never)]
pub(super) fn as_expd(x: N, l: N) -> (N, N, i32) {
    let ln2h = b(0x40971547652b82fe);
    let ln2l = b(0x3d1777d0ffda0d24);
    let (xh, xl) = muldd(x, l, f(ln2h), f(ln2l));
    let ix = f::<Nearest>(xh.v().round_ties_even());
    let (xh, xl) = fasttwosum(xh - ix, xl);
    let k = ix.v() as i32;
    let i0 = ((k >> 5) & 31) as usize;
    let i1 = (k & 31) as usize;
    let e = k >> 10;
    let (rh, rl) = muldd(f(E0[i0][1]), f(E0[i0][0]), f(E1[i1][1]), f(E1[i1][0]));
    let m = 1;
    let fl = xh * polyd(xh.v(), &EXP_C[m..]);
    let (fh, fl) = polydd(xh, xl, &EXP_C[..m], fl);
    let (fh, fl) = muldd(xh, xl, fh, fl);
    let (fh, el) = fasttwosum(f(1.0), fh);
    let fl = fl + el;
    let (rh, rl) = muldd(rh, rl, fh, fl);
    (rh, rl, e)
}

/// `as_lgamma_asym` of CORE-MATH: the asymptotic expansion of log(gamma(xh + xl))
/// for `xh` of at least 4, a double-double.
#[inline(never)]
pub(super) fn as_lgamma_asym(xh: N, xl: N) -> (N, N) {
    let zh = 1.0 / xh;
    let dz = xl * zh;
    let zl = (fma(zh.v(), -xh.v(), 1.0) - dz.v()) * zh;
    let (lh, ll) = as_logd(xh);
    let ll = ll + dz;
    let (mut lh, mut ll) = muldd(xh - 0.5, xl, lh - 1.0, ll);
    let (z2h, z2l) = muldd(zh, zl, zh, zl);
    let x2 = z2h * z2h;
    let (fh, fl);
    if xh.v() > 11.5 {
        let c = &ASYM_C_LARGE;
        (lh, ll) = fastsum(lh, ll, f(c[0][0]), f(c[0][1]));
        const K: usize = 1;
        let (bb, q) = (&c[1..], &c[1 + K..]);
        let q0 = q[0][0] + z2h * q[1][0];
        let q2 = q[2][0] + z2h * q[3][0];
        let q4 = q[4][0] + z2h * q[5][0];
        let l = z2h * (q0 + x2 * (q2 + x2 * q4));
        (fh, fl) = polydd(z2h, z2l, &bb[..K], l);
    } else {
        let c = &ASYM_C_SMALL;
        (lh, ll) = fastsum(lh, ll, f(c[0][0]), f(c[0][1]));
        let x4 = x2 * x2;
        const K: usize = 2;
        let (bb, q) = (&c[1..], &c[1 + K..]);
        let mut q0 = q[0][0] + z2h * q[1][0];
        let q2 = q[2][0] + z2h * q[3][0];
        let mut q4 = q[4][0] + z2h * q[5][0];
        let q6 = q[6][0] + z2h * q[7][0];
        let q8 = q[8][0] + z2h * q[9][0];
        q4 = q4 + x2 * (q6 + x2 * q8);
        q0 = q0 + x2 * q2;
        q0 = q0 + x4 * q4;
        let l = z2h * q0;
        (fh, fl) = polydd(z2h, z2l, &bb[..K], l);
    }
    let (fh, fl) = muldd(zh, zl, fh, fl);
    fastsum(lh, ll, fh, fl)
}
