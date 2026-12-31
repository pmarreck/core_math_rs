//! The double-double helpers of CORE-MATH's `atan2pif` and `powf`, with every
//! operation rounded in the mode as the C's run under `fesetround`. Their
//! `muldd` and `polydd` differ from those of `asin` and `acos`
//! (`rounding/dd.rs`): the low part of the product is rounded as the sum
//! `ahhh + ahhl`, and the polynomial adds its coefficients with a two-sum.
//! Called with [`Nearest`](super::Nearest) each operation is the plain one.

use super::Rounding;
use super::ops::{add, fma, mul, sub};

/// `muldd` of the C: the product of two double-double numbers `(xh, xl)` and
/// `(ch, cl)`, as a double-double.
#[inline(always)]
pub(crate) fn muldd<R: Rounding>(xh: f64, xl: f64, ch: f64, cl: f64) -> (f64, f64) {
    let ahlh = mul::<R>(ch, xl);
    let alhh = mul::<R>(cl, xh);
    let ahhh = mul::<R>(ch, xh);
    let ahhl = fma::<R>(ch, xh, -ahhh);
    let ahhl = add::<R>(ahhl, add::<R>(alhh, ahlh));
    let ch = add::<R>(ahhh, ahhl);
    (ch, add::<R>(sub::<R>(ahhh, ch), ahhl))
}

/// `mulddd` of the C: the product of the double-double `(xh, xl)` and the double `ch`.
#[inline(always)]
pub(crate) fn mulddd<R: Rounding>(xh: f64, xl: f64, ch: f64) -> (f64, f64) {
    let ahlh = mul::<R>(ch, xl);
    let ahhh = mul::<R>(ch, xh);
    let ahhl = fma::<R>(ch, xh, -ahhh);
    let ahhl = add::<R>(ahhl, ahlh);
    let ch = add::<R>(ahhh, ahhl);
    (ch, add::<R>(sub::<R>(ahhh, ch), ahhl))
}

/// `polydd` of the C: the double-double polynomial whose coefficients are the
/// (high, low) pairs of `c`, at the double-double `(xh, xl)`.
#[inline(always)]
pub(crate) fn polydd<R: Rounding>(xh: f64, xl: f64, c: &[[f64; 2]]) -> (f64, f64) {
    let mut i = c.len() - 1;
    let (mut ch, mut cl) = (c[i][0], c[i][1]);
    while i > 0 {
        i -= 1;
        (ch, cl) = muldd::<R>(xh, xl, ch, cl);
        let th = add::<R>(ch, c[i][0]);
        let tl = add::<R>(sub::<R>(c[i][0], th), ch);
        ch = th;
        cl = add::<R>(cl, add::<R>(tl, c[i][1]));
    }
    (ch, cl)
}
