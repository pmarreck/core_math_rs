//! Binary16 tangent flags, checked against C and MPFR on every encoding.

use super::tanf16_with;
use crate::rounding::Rounding;
use crate::status::Status;

/// Return the same bits as [`tanf16_with`] and the IEEE 754 exception flags.
///
/// Zeros and quiet NaNs raise no flags. Infinities and signaling NaNs
/// raise [`Status::INVALID`]. Every other input is inexact. For nonzero
/// algebraic x, an algebraic tangent would make exp(2ix) algebraic.
///
/// Tangents of nonzero subnormals are tiny, even for the largest
/// subnormal where rounding away from zero gives the smallest normal.
/// The only other tiny results occur at ±355 and ±710 radians.
/// Overflow occurs only at ±177.5 radians, where the magnitude exceeds
/// 65536. The exhaustive MPFR test checks these sets in all four modes.
pub fn tanf16_status<R: Rounding>(x: f16) -> (f16, Status) {
    let result = tanf16_with::<R>(x);
    let flags = match x.to_bits() & 0x7fff {
        0 | 0x7e00..=0x7fff => Status::NONE,
        0x7c00..=0x7dff => Status::INVALID,
        0x598c => Status::OVERFLOW | Status::INEXACT,
        1..=0x03ff | 0x5d8c | 0x618c => Status::UNDERFLOW | Status::INEXACT,
        _ => Status::INEXACT,
    };
    (result, flags)
}
#[cfg(test)]
mod tests {
    use super::super::{tanf16, tanf16_with};
    use super::tanf16_status;
    use crate::rounding::{Downward, Nearest, TowardZero, Upward};
    use crate::status::Status;

    /// The result bits in the order nearest, upward, downward, toward zero.
    fn in_each_mode(x: u16) -> [u16; 4] {
        let x = f16::from_bits(x);
        [
            tanf16_with::<Nearest>(x).to_bits(),
            tanf16_with::<Upward>(x).to_bits(),
            tanf16_with::<Downward>(x).to_bits(),
            tanf16_with::<TowardZero>(x).to_bits(),
        ]
    }

    /// Expected bits in each mode. The MPFR oracle checks every input separately.
    #[test]
    fn the_results_in_each_mode_are_the_correctly_rounded_ones() {
        let cases: [(u16, [u16; 4]); 21] = [
            (0x0001, [0x0001, 0x0002, 0x0001, 0x0001]),
            (0x03ff, [0x03ff, 0x0400, 0x03ff, 0x03ff]),
            (0x0400, [0x0400, 0x0401, 0x0400, 0x0400]),
            (0x2743, [0x2743, 0x2744, 0x2743, 0x2743]),
            (0x2744, [0x2744, 0x2745, 0x2744, 0x2744]),
            (0x2745, [0x2746, 0x2746, 0x2745, 0x2745]),
            (0x3c00, [0x3e3b, 0x3e3b, 0x3e3a, 0x3e3a]),
            (0x4248, [0x93ed, 0x93ed, 0x93ee, 0x93ed]),
            (0x55ed, [0x3911, 0x3912, 0x3911, 0x3911]),
            (0x598b, [0x47f6, 0x47f6, 0x47f5, 0x47f5]),
            (0x598c, [0xfc00, 0xfbff, 0xfc00, 0xfbff]),
            (0x598d, [0xc7f5, 0xc7f5, 0xc7f6, 0xc7f5]),
            (0x5d8c, [0x01fa, 0x01fa, 0x01f9, 0x01f9]),
            (0x618c, [0x03f3, 0x03f4, 0x03f3, 0x03f3]),
            (0x6429, [0x05ed, 0x05ee, 0x05ed, 0x05ed]),
            (0x658c, [0x07e7, 0x07e7, 0x07e6, 0x07e6]),
            (0x674e, [0x3b7d, 0x3b7e, 0x3b7d, 0x3b7d]),
            (0x6807, [0x4015, 0x4015, 0x4014, 0x4014]),
            (0x681e, [0xa070, 0xa070, 0xa071, 0xa070]),
            (0x6f4d, [0xbe1a, 0xbe19, 0xbe1a, 0xbe19]),
            (0x7bff, [0xc46c, 0xc46c, 0xc46d, 0xc46c]),
        ];
        for (x, want) in cases {
            assert_eq!(in_each_mode(x), want, "tanf16({x:#06x})");
            assert_eq!(tanf16(f16::from_bits(x)).to_bits(), want[0]);
            // Odd symmetry interchanges rounding upward and downward.
            let [n, u, d, z] = want;
            assert_eq!(
                in_each_mode(x | 0x8000),
                [n, d, u, z].map(|v| v ^ 0x8000),
                "tanf16(-{x:#06x})"
            );
        }
    }
    #[test]
    fn the_zeros_the_infinities_and_the_nans_follow_the_rule() {
        for (x, want) in [
            (0x0000u16, 0x0000u16),
            (0x8000, 0x8000),
            // An infinity: the default NaN.
            (0x7c00, 0x7e00),
            (0xfc00, 0x7e00),
            // A NaN argument comes back with its quiet bit set, sign and payload kept.
            (0x7c01, 0x7e01),
            (0xfc01, 0xfe01),
            (0x7e12, 0x7e12),
        ] {
            assert_eq!(in_each_mode(x), [want; 4], "tanf16({x:#06x})");
        }
    }

    #[test]
    fn the_flags_are_the_ones_ieee_754_requires() {
        let flags = |x: u16| {
            let x = f16::from_bits(x);
            [
                tanf16_status::<Nearest>(x).1,
                tanf16_status::<Upward>(x).1,
                tanf16_status::<Downward>(x).1,
                tanf16_status::<TowardZero>(x).1,
            ]
        };
        let (inexact, underflow) = (Status::INEXACT, Status::UNDERFLOW);
        for sign in [0, 0x8000] {
            assert_eq!(flags(sign), [Status::NONE; 4]);
            assert_eq!(flags(sign | 0x7c00), [Status::INVALID; 4]);
            assert_eq!(flags(sign | 0x7dff), [Status::INVALID; 4]);
            assert_eq!(flags(sign | 0x7e00), [Status::NONE; 4]);
            assert_eq!(flags(sign | 1), [inexact | underflow; 4]);
            assert_eq!(flags(sign | 0x03ff), [inexact | underflow; 4]);
            assert_eq!(flags(sign | 0x0400), [inexact; 4]);
            assert_eq!(flags(sign | 0x598c), [inexact | Status::OVERFLOW; 4]);
            for x in [0x5d8c, 0x618c] {
                assert_eq!(flags(sign | x), [inexact | underflow; 4]);
                assert_eq!(flags(sign | (x - 1)), [inexact; 4]);
                assert_eq!(flags(sign | (x + 1)), [inexact; 4]);
            }
        }
    }
}
