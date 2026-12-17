//! The helpers of the rounding modes that `cosh`, `sinh` and `tanh` share,
//! generic over the mode: the rounding test of their fast paths and the table
//! product that their accurate paths start from.
//!
//! With the mode [`Nearest`](crate::Nearest) every helper is the plain
//! operation of the C, and the code of the plain functions does not change.

use crate::fma::fma;
use crate::rounding::{
    Rounding, RoundingMode, c_test, round_pair_scaled, round_product, round_sum,
};

/// CORE-MATH's rounding test of the fast paths of `cosh`, `sinh` and `tanh`:
/// the two sums `fh + (fl + eps)` and `fh + (fl - eps)`, each addition rounded
/// in the mode `R`, and the result when the two agree; `None` when they do not
/// (the C then calls its accurate path).
///
/// A directed mode first tries [`round_pair_scaled`], whose answer the C's
/// test gives too (its contract), and otherwise the C's own test
/// ([`c_test`]), exact. `eps` may be negative (the C's `e` is a product with
/// a result that is negative for a negative argument): swapping its sign
/// swaps the two sums and leaves the test and the result as they are, so the
/// fast test takes its magnitude.
#[inline(always)]
pub(crate) fn rounding_test<R: Rounding>(fh: f64, fl: f64, eps: f64) -> Option<f64> {
    if R::MODE == RoundingMode::Nearest {
        let lb = fh + (fl - eps);
        let ub = fh + (fl + eps);
        return if ub == lb { Some(lb) } else { None };
    }
    round_pair_scaled::<R>(fh, fl, eps.abs()).or_else(|| c_test::<R>(fh, fl, eps))
}

/// The double-double `th + tl` that the C's fast path computes from two table
/// entries `e0` and `e1` (each `[low, high]`): `th` is the product of the high
/// parts and `tl` its error with the cross terms, every operation rounded in
/// the mode `R`.
///
/// The ports' fast paths compute it in round-to-nearest; the C's accurate path
/// starts from what the C's fast path computed in the mode, so the accurate
/// path of a directed mode calls this.
#[inline(always)]
pub(crate) fn table_product<R: Rounding>(e0: [f64; 2], e1: [f64; 2]) -> (f64, f64) {
    let th = round_product::<R>(e0[1], e1[1]);
    let cross = round_sum::<R>(
        round_product::<R>(e0[1], e1[0]),
        round_product::<R>(e1[1], e0[0]),
    );
    (th, round_sum::<R>(cross, fma(e0[1], e1[1], -th)))
}

#[cfg(test)]
mod tests;
