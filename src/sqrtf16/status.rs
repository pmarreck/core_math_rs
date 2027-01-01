//! Exception flags for the binary16 square root.
use super::sqrtf16_with;
use crate::{Rounding, Status};

/// Return the same bits as [`sqrtf16_with`] and the IEEE exception flags.
/// Both signed zeros and positive infinity are exact. A negative nonzero
/// number or a signaling NaN raises invalid.
///
/// Even the smallest positive root is normal. The product of two
/// binary16 values has at most 22 significant bits and fits in binary32,
/// so an exact square comparison detects every inexact root.
pub fn sqrtf16_status<R: Rounding>(x: f16) -> (f16, Status) {
    let y = sqrtf16_with::<R>(x);
    let u = x.to_bits();
    let flags = if u & 0x7fff > 0x7c00 {
        if u & 0x0200 == 0 {
            Status::INVALID
        } else {
            Status::NONE
        }
    } else if u > 0x8000 {
        Status::INVALID
    } else if y as f32 * y as f32 == x as f32 {
        Status::NONE
    } else {
        Status::INEXACT
    };
    (y, flags)
}
