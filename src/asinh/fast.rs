// Correctly-rounded inverse hyperbolic sine function for binary64.
//
// Copyright (c) 2023-2025 Alexei Sibidanov <sibid@uvic.ca>.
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
// ExNative translated this file into Rust from src/binary64/asinh/asinh.c of CORE-MATH at the pinned revision 4531625f19bbc37c122cb3a6d3084c00db98a70a.
// Source map: `approximate` is the body of cr_asinh (asinh.c lines 178-283) up to the C's rounding test, `lb == ub`; the plain function in `mod.rs` is a copy of that body with the test, kept as it was so that its machine code is.

//! The fast path of `cr_asinh` before its rounding test, shared by the directed modes (`modes.rs`).

use super::exact::{refine_inputs, zero_inputs};
use super::fasttwosum;
use super::refine::{as_asinh_refine, as_asinh_zero};
use super::tables::{B, L1, L2, R1, R2};
use crate::b;
use crate::fma::fma;
use crate::rounding::{Rounding, round_product};

/// 2^-60: for |x| < 0x1.7137449123ef7p-26, asinh(x) is `fma(-2^-60, x, x)`.
pub(super) const TINY_SCALE: f64 = b(0x3c30000000000000);

/// 0x1.71547652b82fep+0, which approximates 1/log(2).
pub(super) const INV_LOG2: f64 = b(0x3ff71547652b82fe);

/// The fast path of `cr_asinh` before its rounding test, for |x| not tiny:
/// the approximation `h + l` of asinh(x), the bound `eps` (the C's, its sign
/// included: it has the sign of x in the first branch), and what the C's
/// accurate paths need.
pub(super) struct Fast {
    pub(super) h: f64,
    pub(super) l: f64,
    pub(super) eps: f64,
    /// `x*x` rounded to a double (the C's `x2h`, zero for |x| >= 2^26), for
    /// the first branch's `eps`.
    pub(super) x2h: f64,
}

impl Fast {
    /// What the C does when its rounding test fails, given `lb`, the test's
    /// lower sum: `as_asinh_zero` for |x| < 1/4, `as_asinh_refine` otherwise.
    /// Their arguments (`x*x` as a double-double, and `ah + al`, the
    /// approximation of `|x| + sqrt(1 + x^2)`) are the C's in the mode, so
    /// they are computed again here in the mode (`exact.rs`) from `x`, as is
    /// every operation of the accurate paths; only `lb` comes from the
    /// fast path, which stays in round-to-nearest.
    #[inline(always)]
    pub(super) fn retry<R: Rounding>(&self, x: f64, lb: f64) -> f64 {
        if x.abs() < b(0x3fd0000000000000) {
            let (x2h, x2l) = zero_inputs::<R>(x);
            return as_asinh_zero::<R>(x, x2h, x2l);
        }
        let (ah, al) = refine_inputs::<R>(x.abs());
        as_asinh_refine::<R>(x, ah, al, round_product::<R>(INV_LOG2, lb.abs()))
    }
}

/// What the fast path found.
pub(super) enum Approx {
    /// |x| < 0x1.7137449123ef7p-26: asinh(x) rounds to x to nearest.
    Tiny,
    /// An infinity or a NaN.
    NonFinite,
    /// A fast path whose rounding test remains.
    Test(Fast),
}

/// The body of `cr_asinh` up to the C's `lb == ub` test.
#[inline(always)]
pub(super) fn approximate(x: f64) -> Approx {
    // BEGIN GENERATED C from asinh/asinh.c c (tools/tables)
    const C: [f64; 5] = [
        b(0xbfe0000000000000),
        b(0x3fd5555555555530),
        b(0xbfcfffffffffffa0),
        b(0x3fc99999e33a6366),
        b(0xbfc555559ef9525f),
    ];
    // END GENERATED C
    let ax = x.abs();
    let u = ax.to_bits();
    if u < 0x3fbb000000000000 {
        // |x| < 0x1.bp-4
        // for |x| < 0x1.7137449123ef7p-26, asinh(x) rounds to x to nearest
        // for |x| < 0x1p-1022 we have underflow but not for 0x1p-1022 (to nearest)
        if u < 0x3e57137449123ef7 {
            // |x| < 0x1.7137449123ef7p-26
            return Approx::Tiny;
        }
        let x2h = x * x;
        let x3h = x2h * x;
        let sl;
        if u < 0x3f93000000000000 {
            // |x| < 0x1.3p-6
            if u < 0x3f30000000000000 {
                // |x| < 0x1p-12
                if u < 0x3e5a000000000000 {
                    // |x| < 0x1.ap-26
                    // BEGIN GENERATED CL from asinh/asinh.c cl (tools/tables)
                    const CL: [f64; 1] = [b(0xbfc5555555555555)];
                    // END GENERATED CL
                    sl = x3h * CL[0];
                } else {
                    // BEGIN GENERATED CL#2 from asinh/asinh.c cl (tools/tables)
                    const CL: [f64; 2] = [b(0xbfc5555555555555), b(0x3fb3333327c57c60)];
                    // END GENERATED CL#2
                    sl = x3h * (CL[0] + x2h * CL[1]);
                }
            } else {
                // BEGIN GENERATED CL#3 from asinh/asinh.c cl (tools/tables)
                const CL: [f64; 4] = [
                    b(0xbfc5555555555555),
                    b(0x3fb333333332f2ff),
                    b(0xbfa6db6d9a665159),
                    b(0x3f9f186866d775f0),
                ];
                // END GENERATED CL#3
                sl = x3h * (CL[0] + x2h * (CL[1] + x2h * (CL[2] + x2h * CL[3])));
            }
        } else {
            // 0x1.3p-6 <= |x| < 0x1.bp-4
            // p = x + cl[0]*x^3 + ... + cl[6]*x^15 is a minimax polynomial
            // with relative error < 2^-63.091 on [0x1.3p-6, 0x1.bp-4].
            // This branch (0x1.3p-6 <= x < 0x1.bp-4) was tested exhaustively
            // by Vincenzo Innocente (both with/without FMA) with revision 702a447.
            // All found failures were added to asinh.wc.
            // BEGIN GENERATED CL#4 from asinh/asinh.c cl (tools/tables)
            const CL: [f64; 7] = [
                b(0xbfc5555555555555),
                b(0x3fb3333333333310),
                b(0xbfa6db6db6da466c),
                b(0x3f9f1c71c2ea7be4),
                b(0xbf96e8b651b09d72),
                b(0x3f91c309fc0e69c2),
                b(0xbf8bab7833c1e000),
            ];
            // END GENERATED CL#4
            let c1 = CL[1] + x2h * CL[2];
            let c3 = CL[3] + x2h * CL[4];
            let c5 = CL[5] + x2h * CL[6];
            let x4 = x2h * x2h;
            sl = x3h * (CL[0] + x2h * (c1 + x4 * (c3 + x4 * c5)));
        }
        let eps = b(0x3ca7900000000000) * x3h;
        // revision 03523e1 fails with 0.999*eps and x=0x1.019bcf56d16f7p-4 (rndz)
        return Approx::Test(Fast {
            h: x,
            l: sl,
            eps,
            x2h,
        });
    }
    // |x| >= 0x1.bp-4
    let mut x2h = 0.0;
    let mut ah;
    let mut al;
    let mut off = 0x3ff;
    if u < 0x4190000000000000 {
        // |x| < 0x1p+26
        let th;
        let mut tl;
        x2h = x * x;
        let x2l = fma(x, x, -x2h);
        if u < 0x3ff0000000000000 {
            (th, tl) = fasttwosum(1.0, x2h);
        } else {
            (th, tl) = fasttwosum(x2h, 1.0);
        }
        tl += x2l;
        ah = th.sqrt();
        let rs = 0.5 / th;
        al = (tl - fma(ah, ah, -th)) * (rs * ah);
        (ah, tl) = fasttwosum(ah, ax);
        al += tl;
    } else if u < 0x4330000000000000 {
        // |x| < 0x1p+52
        // this branch was tested exhaustively with/without FMA by Vincenzo
        // Innocente from 2^51 to 2^52 (commit 1bd85b8)
        ah = 2.0 * ax;
        al = 0.5 / ax;
    } else {
        // |x| >= 0x1p+52
        if u >= 0x7ff0000000000000 {
            return Approx::NonFinite; // +-inf or nan
        }
        off = 0x3fe;
        ah = ax;
        al = 0.0;
    }

    let mut t = ah.to_bits();
    let ex = (t >> 52) as i32;
    let e = ex - off;
    t &= !0u64 >> 12;
    let ed = f64::from(e);
    let i = (t >> (52 - 5)) as usize;
    let d = (t & (!0u64 >> 17)) as i64;
    let j = t
        .wrapping_add(u64::from(B[i].0) << 33)
        .wrapping_add((i64::from(B[i].1) * (d >> 16)) as u64)
        >> (52 - 10);
    t |= 0x3ff_u64 << 52;
    let i1 = (j >> 5) as usize;
    let i2 = (j & 0x1f) as usize;
    let tf = f64::from_bits(t);
    let r = R1[i1] * R2[i2];
    let dx = fma(r, tf, -1.0);
    let dx2 = dx * dx;
    let f = dx2 * ((C[0] + dx * C[1]) + dx2 * ((C[2] + dx * C[3]) + dx2 * C[4]));
    const L2H: f64 = b(0x3fe62e42fefa3800);
    const L2L: f64 = b(0x3d2ef35793c76730);
    let mut lh = L2H * ed + (L1[i1][1] + L2[i2][1]);
    let mut ll = L2L * ed + L1[i1][0] + L2[i2][0] + al / ah + f;
    ll += dx;
    lh *= 1.0f64.copysign(x);
    ll *= 1.0f64.copysign(x);
    const EPS: f64 = 1.63e-19;
    // revision 03523e1 fails with eps=0.997*eps, x=0x1.eece8f7802fbp+468 and rndz
    Approx::Test(Fast {
        h: lh,
        l: ll,
        eps: EPS,
        x2h,
    })
}
