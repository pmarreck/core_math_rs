// Correctly-rounded inverse hyperbolic cosine function for the
//   binary64 floating point format.
//
// Copyright (c) 2023 Alexei Sibidanov.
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
// ExNative translated this file into Rust from src/binary64/acosh/acosh.c of CORE-MATH at the pinned revision 4531625f19bbc37c122cb3a6d3084c00db98a70a.
// Source map: `approximate` is the body of cr_acosh (acosh.c lines 203-299) up to the C's rounding test, `lb == ub`; the plain function in `mod.rs` is a copy of that body with the test, kept as it was so that its machine code is.

//! The fast path of `cr_acosh` before its rounding test, shared by the directed modes (`modes.rs`).

use super::exact::first_branch_root;
use super::tables::{B, L1, L2, R1, R2};
use crate::b;
use crate::modefloat::{f, fasttwosum, fm};
use crate::rounding::{Rounding, round_sum, sqrt};

/// 0x1.71547652b82fep+0, which approximates 1/log(2).
pub(super) const INV_LOG2: f64 = b(0x3ff71547652b82fe);

/// What the fast path does when its rounding test fails.
pub(super) enum Retry {
    /// `as_acosh_one(z, h, sl)`, for 1 < x < 0x1.1e83e425aee63p+0, with `z = x - 1`
    /// and `h`, `sl` the double-double square root there.
    One { z: f64, sl: f64 },
    /// `as_acosh_refine(x, INV_LOG2 * lb)`.
    Refine,
}

/// The fast path of `cr_acosh` before its rounding test: for x > 1, the
/// approximation `h + l` of acosh(x), its error bound `eps` (the C's, its sign
/// included: it is negative where `ds` is) and the call the C makes when the
/// test fails. Shared by the directed modes.
pub(super) struct Fast {
    pub(super) h: f64,
    pub(super) l: f64,
    pub(super) eps: f64,
    pub(super) retry: Retry,
}

/// The body of `cr_acosh` for x > 1, up to the C's `lb == ub` test.
#[inline(always)]
pub(super) fn approximate<R: Rounding>(x: f64) -> Fast {
    // x+c[0]*x^2+c[1]*x^3+...+c[4]*x^6 is a degree-6 approximation of log(1+x),
    // with absolute error bounded by 2^-85.878 for |x| < 2^-11.296
    // BEGIN GENERATED C from acosh/acosh.c c (tools/tables)
    const C: [f64; 5] = [
        b(0xbfe0000000000000),
        b(0x3fd5555555555530),
        b(0xbfcfffffffffffa0),
        b(0x3fc99999e33a6366),
        b(0xbfc555559ef9525f),
    ];
    // END GENERATED C
    let ix = x.to_bits();
    let x = f::<R>(x);
    let g;
    let eps;
    let mut off = 0x3fe;
    let mut t = ix;
    if ix < 0x3ff1e83e425aee63 {
        // 1 < x < 0x1.1e83e425aee63p+0
        // this branch was checked exhaustively, with and without FMA
        // contraction
        let z = x.v() - 1.0; // exact by Sterbenz
        let (sh, sl) = first_branch_root::<R>(z);
        let z = f::<R>(z);
        // BEGIN GENERATED CL from acosh/acosh.c cl (tools/tables)
        const CL: [f64; 9] = [
            b(0xbfb5555555555555),
            b(0x3f93333333332f95),
            b(0xbf76db6db6d5534c),
            b(0x3f5f1c71c1e04356),
            b(0xbf46e8b8e3e40d58),
            b(0x3f31c4ba825ac4fe),
            b(0xbf1c9045534e6d9e),
            b(0x3f071fedae26a76b),
            b(0xbeef1f4f8cc65342),
        ];
        // END GENERATED CL
        let z2 = z * z;
        let z4 = z2 * z2;
        let ds = fm(
            sh * z,
            CL[0]
                + z * (((CL[1] + z * CL[2]) + z2 * (CL[3] + z * CL[4]))
                    + z4 * ((CL[5] + z * CL[6]) + z2 * (CL[7] + z * CL[8]))),
            f(sl),
        )
        .v();
        // fails with eps = ds*0x1.ffp-51 - 0x1p-104*sh, x=0x1.00a800422847ap+0
        // and rndz (both with/without FMA contraction)
        let eps = first_eps::<R>(sh, ds);
        return Fast {
            h: sh,
            l: ds,
            eps,
            retry: Retry::One { z: z.v(), sl },
        };
    } else if ix < 0x405bf00000000000 {
        // 0x1.1e83e425aee63p+0 <= x < 111.75: this branch was checked
        // exhaustively with/without FMA contraction
        off = 0x3ff;
        let x2h = x * x;
        let wh = x2h - 1.0;
        let wl = fm(x, x, -x2h);
        let sh = f::<R>(sqrt::<R>(wh.v()).0);
        let ish = 0.5 / wh;
        let sl = (wl - fm(sh, sh, -wh)) * (sh * ish);
        let (th, tl) = fasttwosum(x, sh);
        t = th.v().to_bits();
        g = (tl + sl) / th;
        eps = b(0x3c08100000000000);
    } else if ix < 0x4087100000000000 {
        // 111.75 <= x < 738: this branch was tested exhaustively
        // with/without FMA contraction
        // BEGIN GENERATED CL#2 from acosh/acosh.c cl (tools/tables)
        const CL: [f64; 4] = [
            b(0x3bd5c4b6148816e2),
            b(0xbfd000000000005c),
            b(0xbfb7fffffebf3e6c),
            b(0xbfaaab6691f2bae7),
        ];
        // END GENERATED CL#2
        let z = 1.0 / (x * x);
        g = CL[0] + z * (CL[1] + z * (CL[2] + z * CL[3]));
        eps = b(0x3c0c300000000000);
    } else if ix < 0x40e0100000000000 {
        // 738 <= x < 32896: this branch was tested exhaustively
        // with/without FMA contraction
        // BEGIN GENERATED CL#3 from acosh/acosh.c cl (tools/tables)
        const CL: [f64; 3] = [
            b(0xbbc7f77c8429c6c6),
            b(0xbfcffffffffff214),
            b(0xbfb8000268641bfe),
        ];
        // END GENERATED CL#3
        let z = 1.0 / (x * x);
        g = CL[0] + z * (CL[1] + z * CL[2]);
        eps = b(0x3c09a00000000000);
    } else if ix < 0x41ea000000000000 {
        // 32896 <= x < 0x1.ap+31
        // this branch was tested exhaustively with/without FMA contraction
        // only for 32896 <= x < 2^16.
        // BEGIN GENERATED CL#4 from acosh/acosh.c cl (tools/tables)
        const CL: [f64; 2] = [b(0x3bc7a0ed2effdd10), b(0xbfd000000017d048)];
        // END GENERATED CL#4
        let z = 1.0 / (x * x);
        g = CL[0] + z * CL[1];
        eps = b(0x3c09900000000000);
    } else {
        // 0x1.ap+31 <= x
        g = f(0.0);
        eps = b(0x3c0b200000000000);
    }
    let ex = (t >> 52) as i32;
    let e = ex - off;
    t &= !0u64 >> 12; // zero out the exponent field
    let ed = f::<R>(f64::from(e)); // 2*x = (1+t/2^52)*2^ed
    let i = (t >> (52 - 5)) as usize; // upper 5 bits of the significand (without leading 1)
    let d = (t & (!0u64 >> 17)) as i64; // low 47 bits of the significand
    let j = t
        .wrapping_add(u64::from(B[i].0) << 33)
        .wrapping_add((i64::from(B[i].1) * (d >> 16)) as u64)
        >> (52 - 10);
    t |= 0x3ff_u64 << 52;
    let i1 = (j >> 5) as usize;
    let i2 = (j & 0x1f) as usize;
    let tf = f::<R>(f64::from_bits(t));
    let r = f::<R>(R1[i1]) * R2[i2];
    let dx = fm(r, tf, f(-1.0));
    let dx2 = dx * dx;
    let poly = dx2 * ((C[0] + dx * C[1]) + dx2 * ((C[2] + dx * C[3]) + dx2 * C[4]));
    // l2h+l2l is a double-double approximation of log(2), with error less
    // than 2^-102.018, and l2h representable on 42 bits, so that l2h*ed
    // is exact
    const L2H: f64 = b(0x3fe62e42fefa3800);
    const L2L: f64 = b(0x3d2ef35793c76730);
    let lh = (f::<R>(L1[i1][1]) + L2[i2][1]) + L2H * ed;
    let t1 = (L2L * ed) + (f::<R>(L1[i1][0]) + L2[i2][0]);
    let t2 = poly + t1;
    let t3 = g + t2;
    let ll = dx + t3;
    Fast {
        h: lh.v(),
        l: ll.v(),
        eps,
        retry: Retry::Refine,
    }
}

/// The C's `eps` of the first branch, `ds * 2^-50 - 2^-104 * sh`, with `h`
/// and `l` for `sh` and `ds`: both products are exact (a power of two), the
/// difference is rounded in the mode.
#[inline(always)]
pub(super) fn first_eps<R: Rounding>(h: f64, l: f64) -> f64 {
    round_sum::<R>(l * b(0x3cd0000000000000), -(b(0x3970000000000000) * h))
}
