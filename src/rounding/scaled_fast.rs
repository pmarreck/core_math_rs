//! Fast-path specialization of [`round_pair_scaled`](super::round_pair_scaled)
//! for callers whose `fh` lies in `[2^-13, 2^19)`, `|fl| < 0x1.fp-19`, and
//! `eps >= 2^-69` (such as `log`'s non-tiny fast path).
//!
//! Instead of computing `s = |fl| + half_gap`, extracting `s`'s exponent, and
//! multiplying by `ULPS`, this specialization checks fixed bounds on `fh`'s
//! exponent, `|fl|`, and `eps`. Whenever the guard passes, `|fl| + half_gap <
//! 2^-18`, so `4 ulps` of `|fl| + half_gap` is at most `2^-69 <= eps`, and
//! `fh`'s exponent field is at least `1010 >= 54`. Thus the guard strictly
//! implies [`round_pair_scaled`](super::round_pair_scaled)'s guard, and the
//! shift, widened sums, and binade check produce bit-identical results.
//!
//! Proven in `tests/proofs/round_pair_scaled_fast_guard.smt2` and
//! `tests/proofs/round_pair_scaled_fast_{upward,downward,towardzero}.smt2` by
//! chaining to `round_pair_scaled_{upward,downward,towardzero}.smt2`.

use super::{Rounding, RoundingMode};

const MANTISSA: u64 = (1 << 52) - 1;
/// Minimum exponent field of `fh` (`2^-13`, well above `MIN_FIELD = 54`).
pub(crate) const FAST_MIN_EXP: u32 = 1010;
/// Width of the accepted `fh` exponent window (`1010..1042`, `2^-13 <= |fh| < 2^19`),
/// so `half_gap = 2^(k-53) <= 2^-35`.
pub(crate) const FAST_EXP_SPAN: u32 = 32;
/// Upper bound on `|fl|` (`0x1.fp-19`, strictly below `2^-18`) so
/// `|fl| + half_gap < 2^-18` across the whole exponent window.
pub(crate) const FAST_FL_BOUND: f64 = f64::from_bits(0x3ecf_0000_0000_0000);
/// Least `eps` (`2^-69`) for which `4 ulps` of `|fl| + half_gap` (`<= 2^-69`)
/// is at most `eps` whenever the guard passes.
pub(crate) const FAST_MIN_EPS: f64 = f64::from_bits(0x3ba0_0000_0000_0000);

/// Specialized [`round_pair_scaled`](super::round_pair_scaled) for bounded
/// `fh`, `fl`, and `eps`.
///
/// For [`Nearest`](super::Nearest) it is the plain test of the C. In a
/// directed mode, every `Some(r)` equals `round_pair_scaled::<R>(fh, fl, eps)`
/// and therefore [`c_test::<R>(fh, fl, eps)`](super::c_test); inputs outside
/// the guard return `None`, asking the caller for the C's own test.
#[inline(always)]
pub(crate) fn round_pair_scaled_fast<R: Rounding>(fh: f64, fl: f64, eps: f64) -> Option<f64> {
    if R::MODE == RoundingMode::Nearest {
        let (ub, lb) = (fh + (fl + eps), fh + (fl - eps));
        return if ub == lb { Some(lb) } else { None };
    }
    let bits = fh.to_bits();
    let top12 = (bits >> 52) as u32;
    let fh_exp = top12 & 0x7ff;
    if !(eps >= FAST_MIN_EPS
        && fh_exp.wrapping_sub(FAST_MIN_EXP) < FAST_EXP_SPAN
        && fl.abs() < FAST_FL_BOUND)
    {
        return None;
    }
    let shift_top = match R::MODE {
        RoundingMode::Upward => fh_exp - 53,
        RoundingMode::Downward => (top12 | 0x800) - 53,
        _ => (top12 ^ 0x800) - 53,
    };
    let shift = f64::from_bits(u64::from(shift_top) << 52);
    let widened = eps + eps;
    let ub = fh + (fl + (shift + widened));
    let lb = fh + (fl + (shift - widened));
    let base = u64::from(top12) << 52;
    let field = ub.to_bits().wrapping_sub(base).wrapping_sub(1);
    if ub == lb && field < MANTISSA {
        Some(ub)
    } else {
        None
    }
}

#[cfg(test)]
mod tests;
