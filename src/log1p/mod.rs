// Correctly rounded log(1+x) for binary64 values.
//
// Copyright (c) 2024-2026 Alexei Sibidanov <sibid@uvic.ca>.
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
// ExNative translated this file into Rust from src/binary64/log1p/log1p.c of CORE-MATH at the pinned revision 2a0cf1c8ae22c36ac3e6877ecad88447d8b18b1d.
// Source map: `fasttwosum` is lines 81-85 and `fastsum` lines 93-97; `log1p_with` is `cr_log1p` (lines 291-396) with the mode of `fesetround` as the type `R`, and `log1p` is `log1p_with::<Nearest>`; `tiny` is the C's `fma(|x|, -2^-54, x)` (lines 299-306, and 405-406 in the accurate path) decided exactly in each mode. The tables are in `tables.rs` (`rt`, `rf`, `lf`, lines 146-163 and 237-289) and `refine_tables.rs` (`ln`, lines 165-235); the accurate path (`as_log1p_refine`, lines 398-493, with its helpers `twosum`, `sum`, `muldd`, `mulddd`, `polydd` and `polyddd`, lines 87-137) is in `refine.rs`. Rounding modes: the operations of the C that the mode decides are the rounding test of the fast path (lines 392-394: `lb` and `ub`, the sums of `ln1`, `ln0` and `eps`), the tiny-argument product, and the last sum of the accurate path (line 493); everything else the C computes stays in round-to-nearest here.

//! Correctly rounded log(1+x) of a binary64 value, in each rounding mode.

mod refine;
mod refine_tables;
mod status;
mod tables;

pub use status::log1p_status;

use crate::b;
use crate::fma::fma;
use crate::nan::{DEFAULT_NAN, quieted};
use crate::rounding::{Rounding, RoundingMode, round_pair_scaled, round_sum};
use refine::as_log1p_refine;
use tables::{LF, RF};

/// `fasttwosum` of CORE-MATH: `hi + lo` is `x + y` exactly, for |x| >= |y|
/// (or when the sum's second operation is exact, as in the C's comment at
/// its call for 1 < x < 2^53).
#[inline(always)]
fn fasttwosum(x: f64, y: f64) -> (f64, f64) {
    let s = x + y;
    let z = s - x;
    (s, y - z)
}

/// `fastsum`: the double-double sum `xh + xl + yh + yl`, with its error.
#[inline(always)]
fn fastsum(xh: f64, xl: f64, yh: f64, yl: f64) -> (f64, f64) {
    let (sh, sl) = fasttwosum(xh, yh);
    (sh, (xl + yl) + sl)
}

/// The correctly rounded log(1+x) (`cr_log1p` of CORE-MATH, in
/// round-to-nearest).
pub fn log1p(x: f64) -> f64 {
    log1p_with::<crate::Nearest>(x)
}

/// What `fma(|x|, -0x1p-54, x)` is for a nonzero `x` with |x| < 2^-53 in the
/// mode `R`: `x - |x| 2^-54` rounded.
///
/// That value is just below `x` (for either sign), by less than half the gap
/// between doubles (for a power of two, whose gap below is half the gap
/// above, exactly half of it, and `x` is the even one). Round-to-nearest
/// gives `x`, and so does rounding upward. Rounding downward gives the
/// double below `x`: the neighbor toward zero for a positive `x`, away from
/// zero for a negative one. Rounding toward zero gives the neighbor toward
/// zero for a positive `x` and `x` for a negative one. The helpers of
/// `src/rounding.rs` do not reach this range (the product `|x| * 2^-54` is
/// below the 2^-969 they need), so it is decided from the bits.
#[inline(always)]
fn tiny<R: Rounding>(x: f64) -> f64 {
    let below = match R::MODE {
        RoundingMode::Nearest | RoundingMode::Upward => false,
        RoundingMode::Downward => true,
        RoundingMode::TowardZero => x > 0.0,
    };
    if !below {
        x
    } else if x > 0.0 {
        f64::from_bits(x.to_bits() - 1)
    } else {
        f64::from_bits(x.to_bits() + 1)
    }
}

/// The correctly rounded log(1+`x`) in the rounding mode `R`: the result of
/// CORE-MATH's `cr_log1p` run under `fesetround` of that mode, bit for bit,
/// with the mode chosen by the type `R` ([`Nearest`](crate::Nearest),
/// [`Upward`](crate::Upward), [`Downward`](crate::Downward) or
/// [`TowardZero`](crate::TowardZero)) and never by the hardware.
///
/// The result is the double that mode rounds the exact log(1+`x`) to.
/// `log1p(+-0)` is `+-0` (exact), `log1p(-1)` is -inf (division by zero),
/// `log1p(x)` for `x < -1` (-inf included) is NaN (invalid), and
/// `log1p(+inf)` is +inf, in every mode. For 0 < |`x`| < 2^-53 the result is
/// `x` or, in a mode that rounds below it (downward, and toward zero for a
/// positive `x`), the double just below `x`.
#[inline]
pub fn log1p_with<R: Rounding>(x: f64) -> f64 {
    let ix = x.to_bits();
    let ax = ix << 1;
    let ln1: f64;
    let ln0: f64;
    let eps: f64;
    // log1p is expected to be used for x near 0, where it is more accurate than
    // log(1+x), thus we expect x near 0
    if ax < 0x7f60000000000000 {
        // |x| < 0.0625
        // check case x tiny first to avoid spurious underflow in x*x
        if ax < 0x7940000000000000 {
            // |x| < 0x1p-53
            if ax == 0 {
                return x;
            }
            return tiny::<R>(x);
        }
        let x2 = x * x;
        if ax < 0x7e60000000000000 {
            // |x| < 0x1p-12
            ln1 = x;
            eps = b(0x3bfa000000000000) * x; // 0x1.ap-64*x
            if ax < 0x7d43360000000000 {
                // |x| < 0x1.19bp-21
                // BEGIN GENERATED C_TINY from log1p/log1p.c c (tools/tables)
                const C_TINY: [f64; 2] = [b(0xbfe00000000001d1), b(0x3fd55555555558f7)];
                // END GENERATED C_TINY
                ln0 = x2 * (C_TINY[0] + x * C_TINY[1]);
            } else {
                // BEGIN GENERATED C_SMALL from log1p/log1p.c c (tools/tables)
                const C_SMALL: [f64; 4] = [
                    b(0xbfdffffffffffffd),
                    b(0x3fd5555555555551),
                    b(0xbfd000000d5555e1),
                    b(0x3fc99999b442f73f),
                ];
                // END GENERATED C_SMALL
                ln0 = x2 * ((C_SMALL[0] + x * C_SMALL[1]) + x2 * (C_SMALL[2] + x * C_SMALL[3]));
            }
        } else {
            // BEGIN GENERATED C_MEDIUM from log1p/log1p.c c (tools/tables)
            const C_MEDIUM: [f64; 12] = [
                b(0x3fd5555555555555),
                b(0xbfd0000000000000),
                b(0x3fc9999999999b41),
                b(0xbfc555555555583b),
                b(0x3fc24924923f39e0),
                b(0xbfbfffffffe42e43),
                b(0x3fbc71c75511d70b),
                b(0xbfb99999de10510f),
                b(0x3fb7457e81b175f6),
                b(0xbfb554fb43e54e0f),
                b(0x3fb3ed68744f3d18),
                b(0xbfb28558ad5a7ac4),
            ];
            // END GENERATED C_MEDIUM
            let x3 = x2 * x;
            let x4 = x2 * x2;
            let hx = -0.5 * x;
            ln1 = fma(hx, x, x);
            let mut l0 = fma(hx, x, x - ln1);
            let f = ((C_MEDIUM[0] + x * C_MEDIUM[1]) + x2 * (C_MEDIUM[2] + x * C_MEDIUM[3]))
                + x4 * (((C_MEDIUM[4] + x * C_MEDIUM[5]) + x2 * (C_MEDIUM[6] + x * C_MEDIUM[7]))
                    + x4 * ((C_MEDIUM[8] + x * C_MEDIUM[9])
                        + x2 * (C_MEDIUM[10] + x * C_MEDIUM[11])));
            l0 += x3 * f;
            ln0 = l0;
            eps = x3 * b(0x3cbb600000000000); // 0x1.b6p-52
        }
    } else {
        // |x| >= 0.0625
        // BEGIN GENERATED C_LARGE from log1p/log1p.c c (tools/tables)
        const C_LARGE: [f64; 6] = [
            b(0xbfe000000000003d),
            b(0x3fd5555555554cf5),
            b(0xbfcffffffeca2939),
            b(0x3fc99999a3661724),
            b(0xbfc555d345bfe6fd),
            b(0x3fc247b887a6e5ed),
        ];
        // END GENERATED C_LARGE
        let mut t: f64;
        let mut dt: f64;
        if (ix as i64) < 0x4340000000000000 && ix < 0xbff0000000000000 {
            // 0.0625 < x < 0x1p+53 or -1 < x < -0.0625. In the case 1 < x < 2^53
            // the fasttwosum() pre-condition is not fulfilled. But in that case
            // the 2nd operation z = s - x = s - 1 of fasttwosum() is exact, since
            // x+y <= 2^53, thus the last operation computes e = (x+y) - s, which is
            // exact by Sterbenz theorem.
            (t, dt) = fasttwosum(1.0, x);
        } else if ix < 0x4690000000000000 {
            // x < 0x1p+106
            t = x;
            dt = 1.0;
        } else if ix < 0x7ff0000000000000 {
            // x < 0x1p+1024
            t = x;
            dt = 0.0;
        } else {
            if ax > 0xffe0000000000000 {
                // nan
                return quieted(x);
            }
            if ix == 0x7ff0000000000000 {
                // +inf
                return x;
            }
            if ix == 0xbff0000000000000 {
                // -1
                return f64::NEG_INFINITY;
            }
            // < -1
            return DEFAULT_NAN;
        }
        let j = t.to_bits().wrapping_sub(0x3fe6a00000000000) as i64;
        let j1 = ((j >> (52 - 6)) & 0x3f) as usize;
        let je = j >> 52;
        let eoff = (je as u64) << 52;
        let mut rs = RF[j1].to_bits();
        if je < 1022 {
            rs = rs.wrapping_sub(eoff);
        } else {
            rs = rs.wrapping_sub(1021u64 << 52);
            // BEGIN GENERATED SC from log1p/log1p.c sc (tools/tables)
            const SC: [f64; 3] = [
                b(0x3fe0000000000000),
                b(0x3fd0000000000000),
                b(0x3fc0000000000000),
            ];
            // END GENERATED SC
            // Erik Enikeev suggested to replace rs.f *= sc[je-1022], which causes
            // issues on platforms with FTZ (flush-to-zero) but without DAZ
            // (denormals are zero)
            t *= SC[(je - 1022) as usize];
            dt *= SC[(je - 1022) as usize];
        }
        let rs = b(rs);
        let dh = rs * t;
        let dl = fma(rs, t, -dh) + rs * dt;
        let (xh, mut xl) = fasttwosum(dh - 1.0, dl);
        let x2 = xh * xh;
        xl += x2
            * ((C_LARGE[0] + xh * C_LARGE[1])
                + x2 * ((C_LARGE[2] + xh * C_LARGE[3]) + x2 * (C_LARGE[4] + xh * C_LARGE[5])));
        let jf = je as f64;
        let l1 = b(0x3fe62e42fefa4000) * jf; // 0x1.62e42fefa4p-1*je
        let l0 = b(0xbd48432a1b0e2634) * jf; // -0x1.8432a1b0e2634p-43*je
        let h1 = LF[j1][1] + l1;
        let h0 = LF[j1][0] + l0;
        let (a1, a0) = fastsum(h1, h0, xh, xl);
        ln1 = a1;
        ln0 = a0;
        eps = b(0x3bea000000000000); // 0x1.ap-65
    }
    if let Some(result) = round_pair_scaled::<R>(ln1, ln0, eps.abs()) {
        return result;
    }
    c_test::<R>(x, ln1, ln0, eps)
}

/// The C's own rounding test, in the mode, and the accurate path: what
/// `round_pair_scaled` could not settle. Out of line, so that the code of the
/// common case stays small.
#[inline(never)]
#[cold]
fn c_test<R: Rounding>(x: f64, ln1: f64, ln0: f64, eps: f64) -> f64 {
    let lb = round_sum::<R>(ln1, round_sum::<R>(ln0, -eps));
    let ub = round_sum::<R>(ln1, round_sum::<R>(ln0, eps));
    if lb != ub {
        return as_log1p_refine::<R>(x, lb);
    }
    lb
}
