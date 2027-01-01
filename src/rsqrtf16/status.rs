//! Exception flags for the binary16 reciprocal square root.
use super::rsqrtf16_with;
use crate::{Rounding, Status};

/// Return the same bits as [`rsqrtf16_with`] and the IEEE exception flags.
/// Either signed zero raises divide-by-zero. Only signaling NaNs and
/// negative nonzero numbers raise invalid. For positive finite `x`,
/// `y = 1/sqrt(x)` is exact if and only if `x*y*y = 1`. This product of
/// three binary16 operands needs at most 33 significant bits and fits
/// exactly in binary64. No finite nonzero result overflows or underflows.
pub fn rsqrtf16_status<R: Rounding>(x: f16) -> (f16, Status) {
    let y = rsqrtf16_with::<R>(x);
    let u = x.to_bits();
    let flags = if u & 0x7fff > 0x7c00 {
        if u & 0x0200 == 0 {
            Status::INVALID
        } else {
            Status::NONE
        }
    } else if u & 0x7fff == 0 {
        Status::DIVIDE_BY_ZERO
    } else if u >> 15 != 0 {
        Status::INVALID
    } else if u == 0x7c00 || x as f64 * y as f64 * y as f64 == 1.0 {
        Status::NONE
    } else {
        Status::INEXACT
    };
    (y, flags)
}
