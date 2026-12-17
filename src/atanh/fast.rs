// Correctly-rounded inverse hyperbolic tangent function for binary64.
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
// ExNative translated this file into Rust from src/binary64/atanh/atanh.c of CORE-MATH at the pinned revision 4531625f19bbc37c122cb3a6d3084c00db98a70a.
// Source map: `approximate` is the body of cr_atanh (atanh.c lines 160-315) up to the C's rounding test, `lb == ub`; the plain function in `mod.rs` is a copy of that body with the test, kept as it was so that its machine code is.

//! The fast path of `cr_atanh` before its rounding test, shared by the directed modes (`modes.rs`).

use super::exact::refine_inputs;
use super::refine::{as_atanh_refine, as_atanh_zero};
use super::tables::{B, L1, L2, R1, R2};
use super::{fasttwosub, fasttwosum, muldd};
use crate::b;
use crate::fma::fma;
use crate::nan::{DEFAULT_NAN, quieted};
use crate::rounding::{Rounding, round_product, round_sum};

/// 2^-55: for |x| < 0x1.d12ed0af1a27fp-27, atanh(x) is `fma(x, 2^-55, x)`.
pub(super) const TINY_SCALE: f64 = b(0x3c80000000000000);

/// 0x1.71547652b82fep+1, which approximates 2/log(2).
const TWO_OVER_LOG2: f64 = b(0x40071547652b82fe);

/// What the fast path found.
pub(super) enum Approx {
    /// The result, the same in every mode: an infinity for |x| = 1 (division
    /// by zero), a NaN argument quieted, the default NaN for |x| > 1.
    Done(f64),
    /// |x| < 0x1.d12ed0af1a27fp-27: atanh(x) rounds to x to nearest.
    Tiny,
    /// A fast path whose rounding test remains.
    Test(Fast),
}

/// What the C does when its rounding test fails.
pub(super) enum Retry {
    /// `as_atanh_zero(x)`, for |x| < 1/4; `x4` is `x^4` of the fast path, for
    /// the C's `eps` (computed in the mode by the directed modes).
    Zero { x4: f64 },
    /// `as_atanh_refine` from the quotient (1+|x|)/(1-|x|), which is computed
    /// again in the mode (`exact.rs`); `dx2` is the fast path's, for the C's
    /// `eps`.
    Refine { dx2: f64 },
}

/// The fast path of `cr_atanh` before its rounding test: the approximation
/// `h + l` of atanh(x), the bound `eps` (the C's, its sign included: it has the
/// sign of x in the first branch) and the call the C makes when the test fails.
pub(super) struct Fast {
    pub(super) h: f64,
    pub(super) l: f64,
    pub(super) eps: f64,
    pub(super) retry: Retry,
}

impl Fast {
    /// What the C does when its rounding test fails: `as_atanh_zero` for
    /// |x| < 1/4, `as_atanh_refine` otherwise. The mode `R` decides their
    /// last sums, and the sum and product that make the index of the second
    /// (`a`, `0x1.71547652b82fep+1*fabs(lh + ll)`) as the C computes them.
    #[inline(always)]
    pub(super) fn retry<R: Rounding>(&self, x: f64) -> f64 {
        match self.retry {
            Retry::Zero { .. } => as_atanh_zero::<R>(x),
            Retry::Refine { .. } => {
                let (th, tl) = refine_inputs::<R>(x.abs());
                let a = round_product::<R>(TWO_OVER_LOG2, round_sum::<R>(self.h, self.l).abs());
                as_atanh_refine::<R>(x, th, tl, a)
            }
        }
    }
}

/// The body of `cr_atanh` up to the C's `lb == ub` test.
#[inline(always)]
pub(super) fn approximate(x: f64) -> Approx {
    let ax = x.abs();
    // The first test compares |x| as a double, the later ones its bits as
    // integers, as the C (see "Comparing as doubles" in lib.rs).
    // One unordered comparison, which a NaN passes as it passes the C's test.
    #[allow(clippy::neg_cmp_op_on_partial_ord)]
    if !(ax < 1.0) {
        // |x| >= 1
        if ax == 1.0 {
            // |x| = 1 (the C's copysign(1, x) / 0.0)
            return Approx::Done(1.0f64.copysign(x) / 0.0);
        }
        if ax.is_nan() {
            return Approx::Done(quieted(x)); // nan
        }
        return Approx::Done(DEFAULT_NAN);
    }

    let aix = ax.to_bits();
    if aix < 0x3fd0000000000000 {
        // |x| < 0x1p-2
        // atanh(x) rounds to x to nearest for |x| < 0x1.d12ed0af1a27fp-27
        if aix < 0x3e4d12ed0af1a27f {
            // |x| < 0x1.d12ed0af1a27fp-27
            // We have underflow exactly when 0 < |x| < 2^-1022:
            // for RNDU, atanh(2^-1022-2^-1074) would round to 2^-1022-2^-1075
            // with unbounded exponent range
            return Approx::Tiny;
        }
        // checked exhautively this branch (with and without FMA):
        // for 0x1.d12ed0af1a27fp-27 <= x < 2^-24
        let x2 = x * x;
        // the polynomial c(x) = c[0]+c[1]*x^2+...+c[8]*x^16 is a minimax
        // approximation of (atanh(x) - x - x^3/3)/x^5, which yields for
        // p(x) = x + (0x1.5555555555555p-2 + 0x1.5555555555555p-56) x^3 + x^5 c(x)
        // an approximation of atanh(x) with relative error <= 2^-64.377
        // on [0x1.d12ed0af1a27fp-27,1/4], cf atanh.sollya
        // BEGIN GENERATED C from atanh/atanh.c c (tools/tables)
        const C: [f64; 9] = [
            b(0x3fc999999999999a),
            b(0x3fc2492492492244),
            b(0x3fbc71c71c79715f),
            b(0x3fb745d16f777723),
            b(0x3fb3b13ca4174634),
            b(0x3fb110c9724989bd),
            b(0x3fae2d17608a5b2e),
            b(0x3faa0b56308cba0b),
            b(0x3fafb6341208ad2e),
        ];
        // END GENERATED C
        let dx2 = fma(x, x, -x2);
        let x4 = x2 * x2;
        let x3 = x2 * x;
        let x8 = x4 * x4;
        let dx3 = fma(x2, x, -x3) + dx2 * x;
        // following the C standard, the following is equivalent to (a + b) + c,
        // where a = c[0] + x2*c[1], b = x4*(...) and c = x8*(...)
        let p = (C[0] + x2 * C[1])
            + x4 * (C[2] + x2 * C[3])
            + x8 * ((C[4] + x2 * C[5]) + x4 * (C[6] + x2 * C[7]) + x8 * C[8]);
        let t = fma(x2, p, b(0x3c75555555555555));
        let (mut ph, mut pl) = fasttwosum(b(0x3fd5555555555555), t);
        (ph, pl) = muldd(ph, pl, x3, dx3);
        let tl;
        (ph, tl) = fasttwosum(x, ph);
        pl += tl;
        let eps = x * (x4 * b(0x3cad000000000000) + b(0x3980000000000000));
        // revision 221543c fails with 0.737*eps and x=0x1.2f67d96be6eafp-9 (rndu)
        return Approx::Test(Fast {
            h: ph,
            l: pl,
            eps,
            retry: Retry::Zero { x4 },
        });
    }

    // We have performed an exhaustive search of branch |x| >= 0.25 on 221543c
    // both with default CFLAGS (with FMA) and with CFLAGS="-O3 -march=x86-64"
    // (no FMA). We found no failure, except the ones in atanh.wc which are fixed
    // in a later commit.
    let (ph, pl) = fasttwosum(1.0, ax);
    let (qh, ql) = fasttwosub(1.0, ax);
    let iqh = 1.0 / qh;
    let th = ph * iqh;
    let tl = fma(ph, iqh, -th) + (pl + ph * (fma(-qh, iqh, 1.0) - ql * iqh)) * iqh;

    // BEGIN GENERATED C#2 from atanh/atanh.c c (tools/tables)
    const C: [f64; 5] = [
        b(0xbff0000000000000),
        b(0x3ff5555555555530),
        b(0xbfffffffffffffa0),
        b(0x40099999e33a6366),
        b(0xc01555559ef9525f),
    ];
    // END GENERATED C#2

    let mut t = th.to_bits();
    let ex = (t >> 52) as i32;
    let e = ex - 0x3ff;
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
    let r = (0.5 * R1[i1]) * R2[i2];
    let dx = fma(r, tf, -0.5);
    let dx2 = dx * dx;
    let rx = r * tf;
    let dxl = fma(r, tf, -rx);
    let f = dx2 * ((C[0] + dx * C[1]) + dx2 * (C[2] + dx * C[3] + dx2 * C[4]));
    const L2H: f64 = b(0x3fd62e42fefa3a00);
    const L2L: f64 = -b(0x3cd0ca86c3898d00);
    let mut lh = (L1[i1][1] + L2[i2][1]) + L2H * ed;
    let mut ll;
    (lh, ll) = fasttwosum(lh, rx - 0.5);
    ll += L2L * ed + (L1[i1][0] + L2[i2][0]) + dxl + 0.5 * tl / th;
    ll += f;
    lh *= 1.0f64.copysign(x);
    ll *= 1.0f64.copysign(x);
    let eps = 38e-24 + dx2 * b(0x3ce0000000000000);
    // revision bbe3f8c fails with 0.989 * eps and x=0x1.ebf0bfefa727dp-1 (rndz)
    Approx::Test(Fast {
        h: lh,
        l: ll,
        eps,
        retry: Retry::Refine { dx2 },
    })
}
