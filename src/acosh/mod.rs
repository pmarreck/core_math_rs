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
// Source map: `fasttwosum` is acosh.c lines 50-54, `twosum` lines 61-69, `adddd` lines 72-76, `muldd_acc` lines 83-87, `mulddd` lines 89-95, `polydd` lines 97-109, `c` is line 201 and `acosh` is cr_acosh, lines 203-300. The accurate paths are in refine.rs.

//! Correctly rounded inverse hyperbolic cosine of a binary64 value: the fast path.

mod refine;
mod refine_tables;
mod tables;

use crate::b;
use crate::fma::fma;
use crate::nan::{DEFAULT_NAN, quieted};
use refine::{as_acosh_one, as_acosh_refine};
use tables::{B, L1, L2, R1, R2};

/// `fasttwosum` of CORE-MATH: the sum and its rounding error, for |x| >= |y|.
pub(super) fn fasttwosum(x: f64, y: f64) -> (f64, f64) {
    let s = x + y;
    let z = s - x;
    (s, y - z)
}

/// `twosum` of CORE-MATH: the sum and its rounding error.
///
/// Reference: Handbook of Floating-Point Arithmetic, Algorithm 4.4.
/// Theorem 4.1 from "On the Robustness of the 2Sum and Fast2Sum Algorithms"
/// by Sylvie Boldo, Stef Graillat and Jean-Michel Muller,
/// ACM Transactions on Mathematical Software, 2017 says:
/// t = (a+b) - s + alpha with |alpha| <= 2^(-p+1) ulp(s) [here p=53]
fn twosum(a: f64, b: f64) -> (f64, f64) {
    let s = a + b;
    let a_prime = s - b;
    let b_prime = s - a_prime;
    let delta_a = a - a_prime;
    let delta_b = b - b_prime;
    (s, delta_a + delta_b)
}

/// `adddd` of CORE-MATH: twosum(xh,ch) + (xl + cl).
pub(super) fn adddd(xh: f64, xl: f64, ch: f64, cl: f64) -> (f64, f64) {
    let (s, mut l) = twosum(xh, ch);
    l += xl + cl;
    (s, l)
}

/// `muldd_acc` of CORE-MATH: Algorithm 10 (DWTimesDW1) from [1] (Tight and
/// rigourous error bounds for basic building blocks of double-word arithmetic,
/// by Mioara Joldes, Jean-Michel Muller, and Valentina Popescu, ACM
/// Transactions on Mathematical Software, 44(2), 2017).
/// Its relative error (for round-to-nearest ties-to-even) is bounded by 7u^2
/// (Theorem 5.1 of [1]), where u = 2^-53 for double precision,
/// assuming xh = RN(xh + xl), which implies |xl| <= 1/2 ulp(xh),
/// and similarly for ch, cl.
pub(super) fn muldd_acc(xh: f64, xl: f64, ch: f64, cl: f64) -> (f64, f64) {
    let ahlh = ch * xl;
    let alhh = cl * xh;
    let ahhh = ch * xh;
    let mut ahhl = fma(ch, xh, -ahhh);
    ahhl += alhh + ahlh;
    fasttwosum(ahhh, ahhl)
}

/// `mulddd` of CORE-MATH: the product of a double-double and a double.
pub(super) fn mulddd(xh: f64, xl: f64, ch: f64) -> (f64, f64) {
    let ahlh = ch * xl;
    let ahhh = ch * xh;
    let mut ahhl = fma(ch, xh, -ahhh);
    ahhl += ahlh;
    let ch = ahhh + ahhl;
    (ch, (ahhh - ch) + ahhl)
}

/// `polydd` of CORE-MATH; `l` is the C's `*l` on entry, and the second result
/// is its value on return.
pub(super) fn polydd(xh: f64, xl: f64, c: &[[f64; 2]], l: f64) -> (f64, f64) {
    let mut i = c.len() - 1;
    let (mut ch, mut cl) = fasttwosum(c[i][0], l);
    cl += c[i][1];
    while i > 0 {
        i -= 1;
        (ch, cl) = muldd_acc(xh, xl, ch, cl);
        let (th, tl) = fasttwosum(c[i][0], ch);
        ch = th;
        cl += tl + c[i][1];
    }
    (ch, cl)
}

/// The correctly rounded inverse hyperbolic cosine of `x` (`cr_acosh` of
/// CORE-MATH).
///
/// For x < 1 the C returns the platform's NaN (`0.0 / 0.0`); this returns
/// `DEFAULT_NAN` (`nan.rs`), and a NaN argument quieted.
pub fn acosh(x: f64) -> f64 {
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
    if ix >= 0x7ff0000000000000 {
        // x<0 or NaN/Inf
        let aix = ix << 1;
        if ix == 0x7ff0000000000000 || aix > 0x7ff_u64 << 53 {
            return quieted(x); // +inf or nan
        }
        return DEFAULT_NAN;
    }

    if (ix as i64) <= 0x3ff0000000000000 {
        // 0 <= x <= 1
        if ix == 0x3ff0000000000000 {
            return 0.0; // x=1
        }
        return DEFAULT_NAN;
    }
    // now x > 1
    let g;
    let eps;
    let mut off = 0x3fe;
    let mut t = ix;
    if ix < 0x3ff1e83e425aee63 {
        // 1 < x < 0x1.1e83e425aee63p+0
        // this branch was checked exhaustively, with and without FMA
        // contraction
        let z = x - 1.0;
        let iz = (-0.25) / z;
        let zt = 2.0 * z;
        let sh = zt.sqrt();
        let sl = fma(sh, sh, -zt) * (sh * iz);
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
        let ds = fma(
            sh * z,
            CL[0]
                + z * (((CL[1] + z * CL[2]) + z2 * (CL[3] + z * CL[4]))
                    + z4 * ((CL[5] + z * CL[6]) + z2 * (CL[7] + z * CL[8]))),
            sl,
        );
        // fails with eps = ds*0x1.ffp-51 - 0x1p-104*sh, x=0x1.00a800422847ap+0
        // and rndz (both with/without FMA contraction)
        let eps = ds * b(0x3cd0000000000000) - b(0x3970000000000000) * sh;
        let lb = sh + (ds - eps);
        let ub = sh + (ds + eps);
        if lb == ub {
            return lb;
        }
        return as_acosh_one(z, sh, sl);
    } else if ix < 0x405bf00000000000 {
        // 0x1.1e83e425aee63p+0 <= x < 111.75: this branch was checked
        // exhaustively with/without FMA contraction
        off = 0x3ff;
        let x2h = x * x;
        let wh = x2h - 1.0;
        let wl = fma(x, x, -x2h);
        let sh = wh.sqrt();
        let ish = 0.5 / wh;
        let sl = (wl - fma(sh, sh, -wh)) * (sh * ish);
        let (th, mut tl) = fasttwosum(x, sh);
        tl += sl;
        t = th.to_bits();
        g = tl / th;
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
        g = 0.0;
        eps = b(0x3c0b200000000000);
    }
    let ex = (t >> 52) as i32;
    let e = ex - off;
    t &= !0u64 >> 12; // zero out the exponent field
    let ed = f64::from(e); // 2*x = (1+t/2^52)*2^ed
    let i = (t >> (52 - 5)) as usize; // upper 5 bits of the significand (without leading 1)
    let d = (t & (!0u64 >> 17)) as i64; // low 47 bits of the significand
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
    // l2h+l2l is a double-double approximation of log(2), with error less
    // than 2^-102.018, and l2h representable on 42 bits, so that l2h*ed
    // is exact
    const L2H: f64 = b(0x3fe62e42fefa3800);
    const L2L: f64 = b(0x3d2ef35793c76730);
    let lh = (L1[i1][1] + L2[i2][1]) + L2H * ed;
    let t1 = (L2L * ed) + (L1[i1][0] + L2[i2][0]);
    let t2 = f + t1;
    let t3 = g + t2;
    let ll = dx + t3;
    let lb = lh + (ll - eps);
    let ub = lh + (ll + eps);
    if lb == ub {
        return lb;
    }
    // 0x1.71547652b82fep+0 approximates 1/log(2)
    as_acosh_refine(x, b(0x3ff71547652b82fe) * lb)
}
