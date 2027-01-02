//! The exception flags of `cosf16`, computed from its own logic.
//!
//! The C raises them in the hardware status word as a side effect of the
//! arithmetic it runs (a float product, a fused multiply-add and the
//! conversion of its result to `_Float16`); none of that can be read back from
//! Rust (see `crate::status`). Each flag is decided here from what the
//! function knows, and the oracle compares the result with the C's flags under
//! `fesetround` of each of the four modes on every one of the 65,536
//! arguments.

use super::cosf16_with;
use crate::rounding::Rounding;
use crate::status::Status;

/// Return the same bits as [`cosf16_with`] and the IEEE 754 exception flags.
///
/// - Either infinity or a signaling NaN raises [`Status::INVALID`].
/// - Signed zeros and quiet NaNs raise no flags.
/// - Every nonzero finite input raises [`Status::INEXACT`]. Its cosine is
///   transcendental by the Lindemann–Weierstrass theorem.
/// - Only the magnitudes 0x598c and 0x6029 raise underflow. Their cosines
///   have magnitudes between 252 and 253, and 758 and 759, respectively,
///   in units of 2^-24. All other finite inputs give normal results.
///   The exhaustive MPFR comparison checks this classification in each mode.
pub fn cosf16_status<R: Rounding>(x: f16) -> (f16, Status) {
    let result = cosf16_with::<R>(x);
    let flags = match x.to_bits() & 0x7fff {
        0 | 0x7e00..=0x7fff => Status::NONE,
        0x7c00..=0x7dff => Status::INVALID,
        0x598c | 0x6029 => Status::UNDERFLOW | Status::INEXACT,
        _ => Status::INEXACT,
    };
    (result, flags)
}

#[cfg(test)]
mod tests {
    use super::super::{cosf16, cosf16_with};
    use super::cosf16_status;
    use crate::rounding::{Downward, Nearest, TowardZero, Upward};
    use crate::status::Status;

    /// The result bits in the order nearest, upward, downward, toward zero.
    fn in_each_mode(x: u16) -> [u16; 4] {
        let x = f16::from_bits(x);
        [
            cosf16_with::<Nearest>(x).to_bits(),
            cosf16_with::<Upward>(x).to_bits(),
            cosf16_with::<Downward>(x).to_bits(),
            cosf16_with::<TowardZero>(x).to_bits(),
        ]
    }

    /// Expected bits in each mode. The MPFR oracle checks every input separately.
    #[test]
    fn the_results_in_each_mode_are_the_correctly_rounded_ones() {
        let cases: [(u16, [u16; 4]); 12] = [
            (0x0001, [0x3c00, 0x3c00, 0x3bff, 0x3bff]),
            (0x0400, [0x3c00, 0x3c00, 0x3bff, 0x3bff]),
            (0x3c00, [0x3853, 0x3853, 0x3852, 0x3852]),
            (0x4248, [0xbc00, 0xbbff, 0xbc00, 0xbbff]),
            (0x4900, [0xbab6, 0xbab6, 0xbab7, 0xbab6]),
            (0x598b, [0x2ffa, 0x2ffb, 0x2ffa, 0x2ffa]),
            (0x598c, [0x80fd, 0x80fc, 0x80fd, 0x80fc]),
            (0x598d, [0xaffb, 0xaffa, 0xaffb, 0xaffa]),
            (0x6028, [0xb7ac, 0xb7ab, 0xb7ac, 0xb7ab]),
            (0x6029, [0x02f7, 0x02f7, 0x02f6, 0x02f6]),
            (0x602a, [0x37ac, 0x37ac, 0x37ab, 0x37ab]),
            (0x7bff, [0xb30f, 0xb30e, 0xb30f, 0xb30e]),
        ];
        for (x, want) in cases {
            for input in [x, x | 0x8000] {
                assert_eq!(in_each_mode(input), want, "cosf16({input:#06x})");
                assert_eq!(cosf16(f16::from_bits(input)).to_bits(), want[0]);
            }
        }
    }

    #[test]
    fn the_zeros_the_infinities_and_the_nans_follow_the_rule() {
        for (x, want) in [
            (0x0000u16, 0x3c00u16),
            (0x8000, 0x3c00),
            // An infinity: the default NaN.
            (0x7c00, 0x7e00),
            (0xfc00, 0x7e00),
            // A NaN argument comes back with its quiet bit set, sign and payload kept.
            (0x7c01, 0x7e01),
            (0xfc01, 0xfe01),
            (0x7e12, 0x7e12),
        ] {
            assert_eq!(in_each_mode(x), [want; 4], "cosf16({x:#06x})");
        }
    }

    #[test]
    fn the_flags_are_the_ones_ieee_754_requires() {
        let flags = |x: u16| {
            let x = f16::from_bits(x);
            [
                cosf16_status::<Nearest>(x).1,
                cosf16_status::<Upward>(x).1,
                cosf16_status::<Downward>(x).1,
                cosf16_status::<TowardZero>(x).1,
            ]
        };
        let (inexact, underflow) = (Status::INEXACT, Status::UNDERFLOW);
        for sign in [0, 0x8000] {
            assert_eq!(flags(sign), [Status::NONE; 4]);
            assert_eq!(flags(sign | 0x7c00), [Status::INVALID; 4]);
            assert_eq!(flags(sign | 0x7dff), [Status::INVALID; 4]);
            assert_eq!(flags(sign | 0x7e00), [Status::NONE; 4]);
            assert_eq!(flags(sign | 1), [inexact; 4]);
            for x in [0x598c, 0x6029] {
                assert_eq!(flags(sign | x), [inexact | underflow; 4]);
                assert_eq!(flags(sign | (x - 1)), [inexact; 4]);
                assert_eq!(flags(sign | (x + 1)), [inexact; 4]);
            }
        }
    }
}
