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
// ExNative translated the double-double helpers of this file into Rust from src/binary64/tgamma/tgamma.c and src/binary64/lgamma/lgamma.c of CORE-MATH at the revision pinned in flake.nix.
// Source map: `fasttwosum`, `fastsum`, `sumdd`, `twosum`, `muldd`, `muldd3`, `mulddd`, `polydd`, `polyddd` and `polyd` are tgamma.c lines 84-166 (lgamma.c lines 80-150 has the same helpers, with `polydddfst`); `F` and its operators are ours: the C's operations in the rounding mode of its caller. `fasttwosum`, `fastsum`, `muldd` and `polydd` are the shared ones of src/rounding/dd.rs with the operands unwrapped.

//! A double whose arithmetic rounds in the mode `R`, and the double-double
//! helpers CORE-MATH's gamma functions share.
//!
//! CORE-MATH's accurate paths run every `+`, `-`, `*`, `/` and fused
//! multiply-add under the caller's rounding mode, and some of their results
//! depend on it (a mode probe in tgamma's accurate path, and values within
//! 2^-100 of a double). [`F`] is a `f64` whose operators are those operations
//! in the mode, so that a translation can keep the C's expressions: `(xl +
//! yl) + sl` is the same three operations in the same order. It is only
//! operator syntax over the shared helpers of `src/rounding.rs`, each of
//! which is exact for every pair (every triple, for the fused multiply-add) of
//! doubles: [`round_sum`], [`round_product`], [`round_div`] and
//! [`round_fma`]. There is no second set of mode arithmetic here. In
//! round-to-nearest ([`Nearest`](crate::rounding::Nearest)) each operator is
//! the plain operation, and the wrapper costs nothing.

use crate::rounding::dd;
use crate::rounding::decide as rounding_decide;
use crate::rounding::{
    Rounding, RoundingMode, round_div, round_fma, round_pair_scaled, round_product, round_sum,
};
use core::marker::PhantomData;
use core::ops::{Add, Div, Mul, Neg, Sub};

/// A double whose operators round in the mode `R`.
pub(crate) struct F<R: Rounding>(pub(crate) f64, PhantomData<R>);

impl<R: Rounding> Clone for F<R> {
    #[inline(always)]
    fn clone(&self) -> Self {
        *self
    }
}

impl<R: Rounding> Copy for F<R> {}

/// The value `x` as an [`F`] (constants and arguments).
#[inline(always)]
pub(crate) fn f<R: Rounding>(x: f64) -> F<R> {
    F(x, PhantomData)
}

impl<R: Rounding> F<R> {
    /// The value.
    #[inline(always)]
    pub(crate) fn v(self) -> f64 {
        self.0
    }

    /// The magnitude (exact).
    #[inline(always)]
    pub(crate) fn abs(self) -> F<R> {
        f(self.0.abs())
    }
}

macro_rules! operator {
    ($trait:ident, $method:ident, |$a:ident, $b:ident| $body:expr) => {
        impl<R: Rounding> $trait<F<R>> for F<R> {
            type Output = F<R>;
            #[inline(always)]
            fn $method(self, other: F<R>) -> F<R> {
                let ($a, $b) = (self.0, other.0);
                f($body)
            }
        }
        impl<R: Rounding> $trait<f64> for F<R> {
            type Output = F<R>;
            #[inline(always)]
            fn $method(self, other: f64) -> F<R> {
                let ($a, $b) = (self.0, other);
                f($body)
            }
        }
        impl<R: Rounding> $trait<F<R>> for f64 {
            type Output = F<R>;
            #[inline(always)]
            fn $method(self, other: F<R>) -> F<R> {
                let ($a, $b) = (self, other.0);
                f($body)
            }
        }
    };
}

operator!(Add, add, |a, b| round_sum::<R>(a, b));
operator!(Sub, sub, |a, b| round_sum::<R>(a, -b));
operator!(Mul, mul, |a, b| round_product::<R>(a, b));
operator!(Div, div, |a, b| round_div::<R>(a, b));

impl<R: Rounding> Neg for F<R> {
    type Output = F<R>;
    #[inline(always)]
    fn neg(self) -> F<R> {
        f(-self.0)
    }
}

/// The rounding test of a fast path ending in the double-double `fh + fl` that approximates the exact
/// result within `eps`: the C's own test in round-to-nearest (`fh + (fl + eps) == fh + (fl - eps)`, the
/// result when they agree, as [`round_pair_scaled`] computes it for [`Nearest`](crate::rounding::Nearest)),
/// and the shared [`decide`](rounding_decide) in a directed mode (exact for any `fh`, `fl` and `eps`,
/// the lemmas of `src/rounding/decide.rs`). `None` sends the caller to its accurate path.
#[inline(always)]
pub(crate) fn decide<R: Rounding>(fh: f64, fl: f64, eps: f64) -> Option<f64> {
    if R::MODE == RoundingMode::Nearest {
        round_pair_scaled::<R>(fh, fl, eps)
    } else {
        rounding_decide::<R>(fh, fl, eps)
    }
}

/// `fma(a, b, c)` of the C in the mode `R`.
#[inline(always)]
pub(crate) fn fm<R: Rounding>(a: F<R>, b: F<R>, c: F<R>) -> F<R> {
    f(round_fma::<R>(a.0, b.0, c.0))
}

/// `fasttwosum` of CORE-MATH: the sum and its error, for |x| >= |y|.
#[inline(always)]
pub(crate) fn fasttwosum<R: Rounding>(x: F<R>, y: F<R>) -> (F<R>, F<R>) {
    let (s, e) = dd::fasttwosum::<R>(x.0, y.0);
    (f(s), f(e))
}

/// `fastsum` of CORE-MATH: the sum of two double-doubles (the first larger).
#[inline(always)]
pub(crate) fn fastsum<R: Rounding>(xh: F<R>, xl: F<R>, yh: F<R>, yl: F<R>) -> (F<R>, F<R>) {
    let (h, l) = dd::fastsum::<R>(xh.0, xl.0, yh.0, yl.0);
    (f(h), f(l))
}

/// `sumdd` of CORE-MATH: the sum of two double-doubles, whichever is larger.
#[inline(always)]
pub(crate) fn sumdd<R: Rounding>(xh: F<R>, xl: F<R>, yh: F<R>, yl: F<R>) -> (F<R>, F<R>) {
    let (sh, sl) = if xh.0.abs() > yh.0.abs() {
        fasttwosum(xh, yh)
    } else {
        fasttwosum(yh, xh)
    };
    (sh, (xl + yl) + sl)
}

/// `twosum` of CORE-MATH: the sum of two doubles and its error.
#[inline(always)]
pub(crate) fn twosum<R: Rounding>(x: F<R>, y: F<R>) -> (F<R>, F<R>) {
    if x.0.abs() > y.0.abs() {
        fasttwosum(x, y)
    } else {
        fasttwosum(y, x)
    }
}

/// `muldd` of CORE-MATH: the product of two double-doubles.
#[inline(always)]
pub(crate) fn muldd<R: Rounding>(xh: F<R>, xl: F<R>, ch: F<R>, cl: F<R>) -> (F<R>, F<R>) {
    let (h, l) = dd::muldd::<R>(xh.0, xl.0, ch.0, cl.0);
    (f(h), f(l))
}

/// `muldd3` of CORE-MATH (tgamma): the product of two double-doubles, normalized.
#[inline(always)]
pub(crate) fn muldd3<R: Rounding>(xh: F<R>, xl: F<R>, yh: F<R>, yl: F<R>) -> (F<R>, F<R>) {
    let ch = xh * yh;
    let cl1 = fm(xh, yh, -ch);
    let tl0 = xl * yl;
    let tl1 = tl0 + xh * yl;
    let cl2 = tl1 + xl * yh;
    let cl3 = cl1 + cl2;
    fasttwosum(ch, cl3)
}

/// `mulddd` of CORE-MATH: the product of a double-double and a double.
#[inline(always)]
pub(crate) fn mulddd<R: Rounding>(x: F<R>, ch: F<R>, cl: F<R>) -> (F<R>, F<R>) {
    let ahhh = ch * x;
    (ahhh, cl * x + fm(ch, x, -ahhh))
}

/// `polydd` of CORE-MATH: the polynomial with the double-double coefficients
/// `c` at the double-double `xh + xl`, with the tail `l` added to the leading
/// coefficient.
#[inline(always)]
pub(crate) fn polydd<R: Rounding>(xh: F<R>, xl: F<R>, c: &[[f64; 2]], l: F<R>) -> (F<R>, F<R>) {
    let (h, l) = dd::polydd::<R>(xh.0, xl.0, c, l.0);
    (f(h), f(l))
}

/// `polyddd` of CORE-MATH (tgamma): the polynomial with the double-double
/// coefficients `c` at the double `x`, summed with `sumdd`.
#[inline(always)]
pub(crate) fn polyddd<R: Rounding>(x: F<R>, c: &[[f64; 2]], l: F<R>) -> (F<R>, F<R>) {
    let mut i = c.len() - 1;
    let (mut ch, cl) = fasttwosum(f(c[i][0]), l);
    let mut cl = cl + c[i][1];
    while i > 0 {
        i -= 1;
        (ch, cl) = mulddd(x, ch, cl);
        (ch, cl) = sumdd(f(c[i][0]), f(c[i][1]), ch, cl);
    }
    (ch, cl)
}

/// `polydddfst` of CORE-MATH (lgamma): `polyddd` summed with `fastsum`.
#[inline(always)]
pub(crate) fn polydddfst<R: Rounding>(x: F<R>, c: &[[f64; 2]], l: F<R>) -> (F<R>, F<R>) {
    let mut i = c.len() - 1;
    let (mut ch, cl) = fasttwosum(f(c[i][0]), l);
    let mut cl = cl + c[i][1];
    while i > 0 {
        i -= 1;
        (ch, cl) = mulddd(x, ch, cl);
        (ch, cl) = fastsum(f(c[i][0]), f(c[i][1]), ch, cl);
    }
    (ch, cl)
}

/// `polyd` of CORE-MATH: the polynomial with the double coefficients `c[i][0]`
/// at `x` by Horner's rule (round-to-nearest: only the fast paths use it).
#[inline(always)]
pub(crate) fn polyd(x: f64, c: &[[f64; 2]]) -> f64 {
    let mut i = c.len() - 1;
    let mut ch = c[i][0];
    while i > 0 {
        i -= 1;
        ch = c[i][0] + x * ch;
    }
    ch
}

#[cfg(test)]
mod tests;
