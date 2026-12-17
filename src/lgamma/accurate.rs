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
// Source map: `as_lgamma_database` is lgamma.c lines 158-192 (its table is `DB`) and `as_lgamma_accurate` lines 194-756; the C's chain of tests for the expansions around the roots of lgamma at the negative arguments (lines 366-745) is the table `ROOTS`, in the same order. The C raises no exception here that `status.rs` does not decide.

//! The accurate path of `lgamma` (`as_lgamma_accurate` of CORE-MATH) and its
//! table of exceptions, with every operation in the rounding mode `R`.

use super::accurate_helpers::{as_lgamma_asym_accurate, as_logd_accurate, as_sinpipid_accurate};
use super::accurate_tables::{BB, C0, DB};
use super::root_tables_a::{
    ROOT_C_1, ROOT_C_2, ROOT_C_3, ROOT_C_4, ROOT_C_5, ROOT_C_6, ROOT_C_7, ROOT_C_8, ROOT_C_9, X0_1,
    X0_2, X0_3, X0_4, X0_5, X0_6, X0_7, X0_8, X0_9,
};
use super::root_tables_b::{
    ROOT_C_10, ROOT_C_11, ROOT_C_12, ROOT_C_13, ROOT_C_14, ROOT_C_15, ROOT_C_16, ROOT_C_17, X0_10,
    X0_11, X0_12, X0_13, X0_14, X0_15, X0_16, X0_17,
};
use crate::b;
use crate::modefloat::{F, f, fasttwosum, muldd, mulddd, polydd, polydddfst, sumdd, twosum};
use crate::rounding::Rounding;

/// `as_lgamma_database` of CORE-MATH: the result of `x` from the table of the
/// arguments whose rounding the approximation cannot decide, `result` otherwise.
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

/// `polyd` of CORE-MATH in the mode `R`: Horner's rule on the high parts.
#[inline(always)]
fn polyd<R: Rounding>(x: F<R>, c: &[[f64; 2]]) -> F<R> {
    let mut i = c.len() - 1;
    let mut ch = f::<R>(c[i][0]);
    while i > 0 {
        i -= 1;
        ch = c[i][0] + x * ch;
    }
    ch
}

/// One expansion of the accurate path around a root of lgamma at a negative
/// argument: it applies when `|fh| < bound` and `low < sx < high`, expands in
/// `x0 + sx` scaled by `scale`, and evaluates the last `k` coefficients in
/// double and the others in double-double.
struct Root {
    bound: f64,
    low: f64,
    high: f64,
    x0: &'static [f64; 3],
    c: &'static [[f64; 2]],
    scale: f64,
    k: usize,
}

/// -2.61 to nearest, where the first two expansions meet.
const SX_BND: f64 = b(0xc004e147ae147ae1);

/// The expansions, in the order of the C's chain of tests.
const ROOTS: [Root; 17] = [
    Root {
        bound: b(0x3fb7400000000000),
        low: SX_BND,
        high: -2.0,
        x0: &X0_1,
        c: &ROOT_C_1,
        scale: 8.0,
        k: 6,
    },
    Root {
        bound: b(0x3fb1680000000000),
        low: -3.0,
        high: SX_BND,
        x0: &X0_2,
        c: &ROOT_C_2,
        scale: 16.0,
        k: 6,
    },
    Root {
        bound: b(0x3fb2d40000000000),
        low: -3.5,
        high: -3.0,
        x0: &X0_3,
        c: &ROOT_C_3,
        scale: 64.0,
        k: 7,
    },
    Root {
        bound: b(0x3faef00000000000),
        low: -4.0,
        high: -3.5,
        x0: &X0_4,
        c: &ROOT_C_4,
        scale: 256.0,
        k: 7,
    },
    Root {
        bound: b(0x3fc0000000000000),
        low: -4.5,
        high: -4.0,
        x0: &X0_5,
        c: &ROOT_C_5,
        scale: 128.0,
        k: 7,
    },
    Root {
        bound: b(0x3fb0800000000000),
        low: -5.0,
        high: -4.5,
        x0: &X0_6,
        c: &ROOT_C_6,
        scale: 1024.0,
        k: 7,
    },
    Root {
        bound: b(0x3fb1000000000000),
        low: -5.5,
        high: -5.0,
        x0: &X0_7,
        c: &ROOT_C_7,
        scale: 1024.0,
        k: 6,
    },
    Root {
        bound: b(0x3fc1300000000000),
        low: -6.0,
        high: -5.5,
        x0: &X0_8,
        c: &ROOT_C_8,
        scale: 4096.0,
        k: 6,
    },
    Root {
        bound: b(0x3fc1500000000000),
        low: -6.5,
        high: -6.0,
        x0: &X0_9,
        c: &ROOT_C_9,
        scale: 4096.0,
        k: 6,
    },
    Root {
        bound: b(0x3fc3400000000000),
        low: -7.0,
        high: -6.5,
        x0: &X0_10,
        c: &ROOT_C_10,
        scale: 16384.0,
        k: 6,
    },
    Root {
        bound: b(0x3fc1450000000000),
        low: -7.5,
        high: -7.0,
        x0: &X0_11,
        c: &ROOT_C_11,
        scale: 32768.0,
        k: 6,
    },
    Root {
        bound: b(0x3fc76b0000000000),
        low: -8.0,
        high: -7.5,
        x0: &X0_12,
        c: &ROOT_C_12,
        scale: 131072.0,
        k: 6,
    },
    Root {
        bound: b(0x3fc76c0000000000),
        low: -8.5,
        high: -8.0,
        x0: &X0_13,
        c: &ROOT_C_13,
        scale: 131072.0,
        k: 6,
    },
    Root {
        bound: b(0x3fc9900000000000),
        low: -9.0,
        high: -8.5,
        x0: &X0_14,
        c: &ROOT_C_14,
        scale: 1048576.0,
        k: 6,
    },
    Root {
        bound: b(0x3fc9900000000000),
        low: -9.5,
        high: -9.0,
        x0: &X0_15,
        c: &ROOT_C_15,
        scale: 1048576.0,
        k: 6,
    },
    Root {
        bound: b(0x3fc76b0000000000),
        low: -10.0,
        high: -9.5,
        x0: &X0_16,
        c: &ROOT_C_16,
        scale: 16777216.0,
        k: 6,
    },
    Root {
        bound: b(0x3fc76b0000000000),
        low: -10.5,
        high: -10.0,
        x0: &X0_17,
        c: &ROOT_C_17,
        scale: 16777216.0,
        k: 6,
    },
];

/// The mode probe `1 + 2^-54 == 1 - 2^-54` of the C: true in round-to-nearest.
#[inline(always)]
fn probe<R: Rounding>() -> bool {
    let p54 = b(0x3c90000000000000);
    (f::<R>(1.0) + p54).v() == (f::<R>(1.0) - p54).v()
}

/// `copysign(magnitude, sign)` as a double of the mode.
#[inline(always)]
fn sign_of<R: Rounding>(magnitude: f64, sign: F<R>) -> F<R> {
    f(magnitude.copysign(sign.v()))
}

/// The tail the C repeats after a logarithm: `fl += ll`, `fh += lh` and the
/// error of that, with the triple-double of the logarithm `(lh, ll, lll)`.
#[inline(always)]
fn add_log<R: Rounding>(
    fh: F<R>,
    fl: F<R>,
    fll: F<R>,
    log: (F<R>, F<R>, F<R>),
) -> (F<R>, F<R>, F<R>) {
    let (lh, ll, lll) = log;
    let (fl, fll) = sumdd(fl, fll, ll, lll);
    let (fh, lh) = twosum(fh, lh);
    let (fl, fll) = sumdd(fl, fll, lh, f(0.0));
    (fh, fl, fll)
}

/// The two logarithms `log(x - 2) + log(x - 1)` of the branches around 3 and
/// 3.5, as `(l1h, l1l, l1ll)`.
#[inline(always)]
fn log_pair<R: Rounding>(x: F<R>) -> (F<R>, F<R>, F<R>) {
    let (l2h, l2l, l2ll) = as_logd_accurate(x - 2.0);
    let (l1h, l1l, l1ll) = as_logd_accurate(x - 1.0);
    let (l1l, l1ll) = sumdd(l1l, l1ll, l2l, l2ll);
    let (l1h, l2h) = fasttwosum(l1h, l2h);
    let (l1l, l1ll) = sumdd(l1l, l1ll, l2h, f(0.0));
    (l1h, l1l, l1ll)
}

/// `as_lgamma_accurate` of CORE-MATH: lgamma(x) rounded in the mode `R`.
#[inline(never)]
pub(super) fn lgamma_accurate<R: Rounding>(sx0: f64) -> f64 {
    let sx = f::<R>(sx0);
    let x = f::<R>(sx0.abs());
    let mut fh;
    let (mut fl, mut fll) = (f::<R>(0.0), f::<R>(0.0));
    let p52 = b(0x3cb0000000000000);
    if x.v() < b(0x39b0000000000000) {
        // x < 2^-100
        let (lh, ll, lll) = as_logd_accurate(x);
        (fh, fl, fll) = (-lh, -ll, -lll);
        (fh, fl) = fasttwosum(fh, fl);
        (fl, fll) = fasttwosum(fl, fll);
        let (_, e) = fasttwosum(fh, 2.0 * fl);
        if e.v() == 0.0 && probe::<R>() {
            fl = fl * (1.0 + sign_of(p52, fl) * sign_of(1.0, fll));
        }
    } else if x.v() < 0.25 {
        (fh, fl) = polydddfst(sx, &C0, fl);
        (fh, fl) = mulddd(sx, fh, fl);
        let (lh, ll, lll) = as_logd_accurate(x);
        (fh, fl) = sumdd(fh, fl, -ll, -lll);
        (fh, fll) = twosum(-lh, fh);
        (fl, fll) = twosum(fll, fl);
        let (_, e) = fasttwosum(fh, 2.0 * fl);
        if e.v() == 0.0 && probe::<R>() {
            fl = fl * (1.0 + sign_of(p52, fl) * sign_of(1.0, fll));
        }
    } else {
        let negative = sx0 < 0.0;
        if (x - 0.5).abs().v() < 0.25 {
            (fh, fl) = polydddfst(x - 0.5, &BB, fl);
            if sx0 > 0.0 {
                let (lh, ll, lll) = as_logd_accurate(x);
                (fl, fll) = sumdd(fl, f(0.0), -ll, -lll);
                let lh2;
                (fh, lh2) = twosum(fh, -lh);
                (fl, fll) = sumdd(fl, fll, lh2, f(0.0));
            }
        } else if (x - 2.5).abs().v() < 0.25 {
            (fh, fl) = polydddfst(x - 2.5, &BB, fl);
            let (lh, ll, lll) = as_logd_accurate(x - 1.0);
            (fl, fll) = sumdd(fl, f(0.0), ll, lll);
            let lh2;
            (fh, lh2) = twosum(fh, lh);
            (fl, fll) = sumdd(fl, fll, lh2, f(0.0));
            if negative {
                (fh, fl, fll) = add_log(fh, fl, fll, as_logd_accurate(x));
            }
        } else if (x - 3.5).abs().v() < 0.25 {
            let (l1h, l1l, l1ll) = log_pair(x);
            (fh, fl) = polydddfst(x - 3.5, &BB, fl);
            (fl, fll) = sumdd(fl, f(0.0), l1l, l1ll);
            let l1h2;
            (fh, l1h2) = twosum(fh, l1h);
            (fl, fll) = sumdd(fl, fll, l1h2, f(0.0));
            if negative {
                (fh, fl, fll) = add_log(fh, fl, fll, as_logd_accurate(x));
            }
        } else if (x - 1.0).abs().v() < 0.25 {
            (fh, fl) = polydddfst(x - 1.0, &C0, fl);
            (fh, fl) = mulddd(x - 1.0, fh, fl);
            if negative {
                let (lh, ll, lll) = as_logd_accurate(x);
                (fl, fll) = sumdd(fl, f(0.0), ll, lll);
                let lh2;
                (fh, lh2) = twosum(fh, lh);
                (fl, fll) = sumdd(fl, fll, lh2, f(0.0));
            }
        } else if (x - 1.5).abs().v() < 0.25 {
            (fh, fl) = polydddfst(x - 1.5, &BB, fl);
            if negative {
                let (lh, ll, lll) = as_logd_accurate(x);
                (fl, fll) = sumdd(fl, f(0.0), ll, lll);
                let lh2;
                (fh, lh2) = twosum(fh, lh);
                (fl, fll) = sumdd(fl, fll, lh2, f(0.0));
            }
        } else if (x - 2.0).abs().v() < 0.25 {
            let (lh, ll, lll) = as_logd_accurate(x - 1.0);
            (fh, fl) = polydddfst(x - 2.0, &C0, fl);
            (fh, fl) = mulddd(x - 2.0, fh, fl);
            (fl, fll) = sumdd(fl, f(0.0), ll, lll);
            let lh2;
            (fh, lh2) = twosum(fh, lh);
            (fl, fll) = sumdd(fl, fll, lh2, f(0.0));
            if negative {
                (fh, fl, fll) = add_log(fh, fl, fll, as_logd_accurate(x));
            }
        } else if (x - 3.0).abs().v() < 0.25 {
            let (l1h, l1l, l1ll) = log_pair(x);
            (fh, fl) = polydddfst(x - 3.0, &C0, fl);
            (fh, fl) = mulddd(x - 3.0, fh, fl);
            (fl, fll) = sumdd(fl, f(0.0), l1l, l1ll);
            let l1h2;
            (fh, l1h2) = twosum(fh, l1h);
            (fl, fll) = sumdd(fl, fll, l1h2, f(0.0));
            if negative {
                (fh, fl, fll) = add_log(fh, fl, fll, as_logd_accurate(x));
            }
        } else {
            // x > 3.75
            let mut xh = x;
            if negative {
                (xh, fl) = fasttwosum(x, f(1.0));
            }
            (fh, fl, fll) = as_lgamma_asym_accurate(xh, fl);
        }
        if negative {
            let phi = if sx0 < -0.5 { sx - f(sx0.floor()) } else { -sx };
            let (sh, sl) = as_sinpipid_accurate(phi);
            let (lh, mut ll, lll) = as_logd_accurate(sh);
            ll = ll + (sl / sh + lll);
            (fl, fll) = sumdd(fl, fll, ll, f(0.0));
            let lh2;
            (fh, lh2) = twosum(fh, lh);
            (fl, fll) = sumdd(fl, fll, lh2, f(0.0));
            (fh, fl, fll) = (-fh, -fl, -fll);
        }
        (fh, fl) = fasttwosum(fh, fl);
        (fl, fll) = fasttwosum(fl, fll);
        (fh, fl) = fasttwosum(fh, fl);
        (fl, fll) = fasttwosum(fl, fll);
        let (_, e) = fasttwosum(fh, 2.0 * fl);
        if e.v() == 0.0 {
            let dfl = 1.0
                + f::<R>(b(0x3e50000000000000).copysign(fl.v()))
                    * f::<R>(b(0x3e50000000000000).copysign(fll.v()));
            fl = fl * dfl;
        }
    }

    if fh.v().abs() < b(0x3fd8000000000000) {
        for root in &ROOTS {
            if fh.v().abs() < root.bound && sx0 > root.low && sx0 < root.high {
                let (zh, mut zl) = fasttwosum(f(root.x0[0]) + sx, f(root.x0[1]));
                zl = zl + root.x0[2];
                let sh = zh * root.scale;
                let sl = zl * root.scale;
                let n = root.c.len();
                fl = sh * polyd(sh, &root.c[n - root.k..]);
                (fh, fl) = polydd(sh, sl, &root.c[..n - root.k], fl);
                (fh, fl) = muldd(zh, zl, fh, fl);
                break;
            }
        }
    }

    // The C keeps this in an `unsigned`: only the low 32 bits of the (bits + 2) & mask are compared.
    let ft = ((fl.v().to_bits().wrapping_add(2)) & (!0u64 >> 12)) as u32;
    if ft <= 2 {
        return database::<R>(sx0, (fh + fl).v());
    }
    (fh + fl).v()
}
