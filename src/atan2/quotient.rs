//! A quotient of two doubles in the rounding mode: the C's `y / x` under
//! `fesetround`.
//!
//! atan2's exceptional cases (`exceptions` of tint.h) answer with `y / x`, and
//! the C computes that quotient in the hardware's rounding mode. Rust's `/`
//! rounds to nearest, so the directed modes compute it here from the quotient
//! to nearest and the sign of its error, as [`round_product`] does for a
//! product.
//!
//! [`round_product`]: crate::rounding::round_product

use crate::fma::fma;
use crate::rounding::{Rounding, RoundingMode, directed, overflow};

/// `y / x` rounded in the mode `R`.
///
/// The quotient `q = y / x` rounds to nearest, and the mode needs only the
/// side of `q` on which the exact quotient lies: that of `(y - q x) / x`. One
/// fused multiply-add gives the sign of `y - q x` for finite `q`, `x` and `y`:
/// `fma` rounds once, and a nonzero exact value that rounds to zero keeps its
/// sign (IEEE 754, 6.3), so the sign bit of `fma(-q, x, y)` is set exactly
/// when `q x > y`, and that of `fma(q, x, -y)` exactly when `q x < y`; an
/// exact quotient gives +0 in both. This covers a quotient that underflows
/// to zero, where the error itself would round to zero. [`directed`] then
/// moves `q` to the mode's result, which is correct at a binade boundary, at
/// a tie and next to the least subnormal as for the sums and products of the
/// rounding helpers.
///
/// A quotient that overflows (finite operands, an infinite `q`) is
/// [`overflow`]. A zero or infinite operand, or a NaN, gives the same
/// result in every mode (an exact zero or infinity, or a NaN): the quotient
/// to nearest.
#[inline(always)]
pub(super) fn quotient<R: Rounding>(y: f64, x: f64) -> f64 {
    let q = y / x;
    if R::MODE == RoundingMode::Nearest {
        return q;
    }
    if !(y.is_finite() && x.is_finite() && y != 0.0 && x != 0.0) {
        return q;
    }
    if !q.is_finite() {
        return overflow::<R>(q < 0.0);
    }
    // q x < y, and q x > y
    let below = fma(q, x, -y).is_sign_negative();
    let above = fma(-q, x, y).is_sign_negative();
    // The exact quotient minus q has the sign of (y - q x) / x.
    let exceeds_q = if x > 0.0 { below } else { above };
    let short_of_q = if x > 0.0 { above } else { below };
    let error = if exceeds_q {
        1.0
    } else if short_of_q {
        -1.0
    } else {
        0.0
    };
    directed::<R>(q, error)
}

#[cfg(test)]
mod tests;
