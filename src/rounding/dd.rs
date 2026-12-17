//! The double-double helpers of CORE-MATH's `asin` and `acos`, with every
//! operation rounded in the mode, as the C's run under `fesetround`: the
//! accurate paths of those functions emulate the C's directed arithmetic
//! operation by operation, because the sign of a tail a hundred bits below
//! the result is what decides a result that lies that close to a double, and
//! round-to-nearest arithmetic and the C's directed arithmetic need not
//! agree on it (the port's accurate path, in round-to-nearest, got six
//! arguments of `asin` wrong in a directed mode, where the C is right).
//!
//! Each function is the C's (`asin.c` lines 84-111 and `acos.c` lines 88-136,
//! which differ only in the order of operands of commutative operations) with
//! its additions, subtractions, products and fused multiply-adds replaced by
//! [`round_sum`], [`round_product`] and [`round_fma`]. Called with
//! [`Nearest`](super::Nearest) they are the C's operations to nearest.

use super::{Rounding, round_fma, round_product, round_sum};

/// `x + y` in the mode.
#[inline(always)]
pub(crate) fn add<R: Rounding>(x: f64, y: f64) -> f64 {
    round_sum::<R>(x, y)
}

/// `x - y` in the mode (the negation is exact).
#[inline(always)]
pub(crate) fn sub<R: Rounding>(x: f64, y: f64) -> f64 {
    round_sum::<R>(x, -y)
}

/// `x * y` in the mode.
#[inline(always)]
pub(crate) fn mul<R: Rounding>(x: f64, y: f64) -> f64 {
    round_product::<R>(x, y)
}

/// `fasttwosum` of CORE-MATH: the sum and its rounding error, for |x| >= |y|.
#[inline(always)]
pub(crate) fn fasttwosum<R: Rounding>(x: f64, y: f64) -> (f64, f64) {
    let s = add::<R>(x, y);
    let z = sub::<R>(s, x);
    (s, sub::<R>(y, z))
}

/// `twosum` of CORE-MATH (Handbook of Floating-Point Arithmetic, Algorithm 4.4).
#[inline(always)]
#[allow(dead_code)]
pub(crate) fn twosum<R: Rounding>(a: f64, b: f64) -> (f64, f64) {
    let s = add::<R>(a, b);
    let a_prime = sub::<R>(s, b);
    let b_prime = sub::<R>(s, a_prime);
    let delta_a = sub::<R>(a, a_prime);
    let delta_b = sub::<R>(b, b_prime);
    (s, add::<R>(delta_a, delta_b))
}

/// `fastsum` of CORE-MATH.
#[inline(always)]
pub(crate) fn fastsum<R: Rounding>(xh: f64, xl: f64, yh: f64, yl: f64) -> (f64, f64) {
    let (sh, sl) = fasttwosum::<R>(xh, yh);
    (sh, add::<R>(add::<R>(xl, yl), sl))
}

/// `sum` of CORE-MATH.
#[inline(always)]
#[allow(dead_code)]
pub(crate) fn sum<R: Rounding>(xh: f64, xl: f64, ch: f64, cl: f64) -> (f64, f64) {
    let (sh, sl) = twosum::<R>(xh, ch);
    (sh, add::<R>(add::<R>(xl, cl), sl))
}

/// `muldd` of CORE-MATH: the product of two double-doubles.
#[inline(always)]
pub(crate) fn muldd<R: Rounding>(xh: f64, xl: f64, ch: f64, cl: f64) -> (f64, f64) {
    let ahhh = mul::<R>(ch, xh);
    let low = add::<R>(mul::<R>(cl, xh), mul::<R>(ch, xl));
    (ahhh, add::<R>(low, round_fma::<R>(ch, xh, -ahhh)))
}

/// `polydd` of CORE-MATH: a double-double polynomial in a double-double
/// argument, whose last coefficient is added to `l` (the C's `*l` on entry).
#[inline(always)]
pub(crate) fn polydd<R: Rounding>(xh: f64, xl: f64, c: &[[f64; 2]], l: f64) -> (f64, f64) {
    let mut i = c.len() - 1;
    let (mut ch, l) = fasttwosum::<R>(c[i][0], l);
    let mut cl = add::<R>(c[i][1], l);
    while i > 0 {
        i -= 1;
        (ch, cl) = muldd::<R>(xh, xl, ch, cl);
        (ch, cl) = fastsum::<R>(c[i][0], c[i][1], ch, cl);
    }
    (ch, cl)
}
