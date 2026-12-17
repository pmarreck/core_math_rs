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
// Source map: `as_logd` is lgamma.c lines 1032-1114 and `as_sinpipid` lines 1284-1328; their tables are in `log_tables.rs` and `sinpi_tables.rs`. They run in round-to-nearest in every mode: the error bound of the fast path covers the modes.

//! The helpers of the fast path of `lgamma` that work in round-to-nearest in
//! every mode: a logarithm and sin(pi x), each returning a double-double.

use super::log_tables::{B, L1, L2, LOG_C, R1, R2};
use super::sinpi_tables::{SP_C, SP_S, SP_TINY_C, SP_TINY_CL, STPI};
use crate::b;
use crate::fma::fma;
use crate::modefloat::{F, f, fastsum, fasttwosum, muldd, mulddd};
use crate::rounding::Nearest;

/// A double of the fast path: its operators are the hardware's, in round-to-nearest.
pub(super) type N = F<Nearest>;

/// `as_logd` of CORE-MATH: log(x) as a double-double `(lh, ll)`, for a positive `x`
/// (subnormal included).
#[inline(never)]
pub(super) fn as_logd(x: N) -> (N, N) {
    let mut t = x.v().to_bits();
    let mut ex = (t >> 52) as i32;
    if ex == 0 {
        let k = t.leading_zeros() as i32;
        t <<= k - 11;
        ex -= k - 12;
    }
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

/// `as_sinpipid` of CORE-MATH: sin(pi x) for 0 <= x < 1, a double-double `(sh, sl)`.
#[inline(never)]
pub(super) fn as_sinpipid(x: N) -> (N, N) {
    let x = x - 0.5;
    let ax = x.abs();
    let sx = ax * 128.0;
    let ix = f::<Nearest>(sx.v().round_ties_even());
    let ky = ix.v() as usize;
    let kx = 64 - ky as i32;
    if kx < 2 {
        let c = &SP_TINY_C;
        let cl = &SP_TINY_CL;
        let z = 0.5 - ax;
        let z2 = z * z;
        let z2l = f(fma(z.v(), z.v(), -z2.v()));
        let fl = z2 * (cl[0] + z2 * (cl[1] + z2 * cl[2]));
        let (fh, fl) = fasttwosum(f(c[0]), fl);
        let fl = fl + c[1];
        let (fh, fl) = muldd(z2, z2l, fh, fl);
        let (fh, fl) = mulddd(z, fh, fl);
        let (fh, e) = fasttwosum(z, fh);
        return (fh, fl + e);
    }
    let kx = kx as usize;
    let d = ix - sx;
    let d2 = d * d;
    let (sh, sl) = (f::<Nearest>(STPI[kx][1]), f::<Nearest>(STPI[kx][0]));
    let (ch, cl) = (f::<Nearest>(STPI[ky][1]), f::<Nearest>(STPI[ky][0]));
    let c = &SP_C;
    let c0 = b(0xbbd692b66e3cf6e8);
    let s = &SP_S;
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
