//! The exception flags of `sinf16`, computed from its own logic.
//!
//! The C raises them in the hardware status word as a side effect of the
//! arithmetic it runs (a float product, a fused multiply-add and the
//! conversion of its result to `_Float16`); none of that can be read back from
//! Rust (see `crate::status`). Each flag is decided here from what the
//! function knows, and the oracle compares the result with the C's flags under
//! `fesetround` of each of the four modes on every one of the 65,536
//! arguments.

use super::sinf16_with;
use crate::rounding::Rounding;
use crate::status::Status;

/// Return the same bits as [`sinf16_with`] and the IEEE 754 exception flags.
///
/// - Either infinity or a signaling NaN raises [`Status::INVALID`].
/// - Signed zeros and quiet NaNs raise no flags.
/// - Every nonzero finite input raises [`Status::INEXACT`]. Its sine is
///   transcendental by the Lindemann–Weierstrass theorem.
/// - For those inexact results, a subnormal or signed zero also raises
///   [`Status::UNDERFLOW`]. At 2^-14, for example, downward rounding
///   produces the largest subnormal and upward rounding gives 2^-14.
pub fn sinf16_status<R: Rounding>(x: f16) -> (f16, Status) {
    let result = sinf16_with::<R>(x);
    (result, flags(x.to_bits(), result.to_bits()))
}

/// The flags of `sinf16(x)` given the bits of the argument and of its rounded
/// result.
fn flags(ix: u16, result: u16) -> Status {
    let aix = ix & 0x7fff;
    if aix > 0x7c00 {
        // NaN: a signaling one (quiet bit clear) is invalid.
        return if ix & (1 << 9) == 0 {
            Status::INVALID
        } else {
            Status::NONE
        };
    }
    if aix == 0x7c00 {
        return Status::INVALID;
    }
    if aix == 0 {
        return Status::NONE;
    }
    let mut status = Status::INEXACT;
    // |result| < 2^-14.
    if result & 0x7fff < 0x0400 {
        status |= Status::UNDERFLOW;
    }
    status
}

#[cfg(test)]
mod tests {
    use super::super::{sinf16, sinf16_with};
    use super::sinf16_status;
    use crate::rounding::{Downward, Nearest, TowardZero, Upward};
    use crate::status::Status;

    /// The result bits in the order nearest, upward, downward, toward zero.
    fn in_each_mode(x: u16) -> [u16; 4] {
        let x = f16::from_bits(x);
        [
            sinf16_with::<Nearest>(x).to_bits(),
            sinf16_with::<Upward>(x).to_bits(),
            sinf16_with::<Downward>(x).to_bits(),
            sinf16_with::<TowardZero>(x).to_bits(),
        ]
    }

    /// Expected bits in each mode. The MPFR oracle checks every input separately.
    #[test]
    fn the_results_in_each_mode_are_the_correctly_rounded_ones() {
        let cases: [(u16, [u16; 4]); 12] = [
            // sin(1) = 0.841471...
            (0x3c00, [0x3abb, 0x3abc, 0x3abb, 0x3abb]),
            // At the least subnormal, rounding toward zero preserves the sign of zero.
            (0x0001, [0x0001, 0x0001, 0x0000, 0x0000]),
            (0x8001, [0x8001, 0x8000, 0x8001, 0x8000]),
            // At the least normal, the adjacent value toward zero is subnormal.
            (0x0400, [0x0400, 0x0400, 0x03ff, 0x03ff]),
            (0x8400, [0x8400, 0x83ff, 0x8400, 0x83ff]),
            // Both signs of the two exceptional magnitudes, 1420 and 1065.
            (0x658c, [0x07e7, 0x07e7, 0x07e6, 0x07e6]),
            (0xe58c, [0x87e7, 0x87e6, 0x87e7, 0x87e6]),
            (0x6429, [0x85ed, 0x85ed, 0x85ee, 0x85ed]),
            (0xe429, [0x05ed, 0x05ee, 0x05ed, 0x05ed]),
            // sin(8), sin(10) and sin(-10).
            (0x4800, [0x3bea, 0x3beb, 0x3bea, 0x3bea]),
            (0x4900, [0xb85a, 0xb85a, 0xb85b, 0xb85a]),
            (0xc900, [0x385a, 0x385b, 0x385a, 0x385a]),
        ];
        for (x, want) in cases {
            assert_eq!(in_each_mode(x), want, "sinf16({x:#06x})");
        }
        assert_eq!(sinf16(f16::from_bits(0x3c00)).to_bits(), 0x3abb);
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
            assert_eq!(in_each_mode(x), [want; 4], "sinf16({x:#06x})");
        }
    }

    #[test]
    fn the_flags_are_the_ones_ieee_754_requires() {
        let flags = |x: u16| {
            let x = f16::from_bits(x);
            [
                sinf16_status::<Nearest>(x).1,
                sinf16_status::<Upward>(x).1,
                sinf16_status::<Downward>(x).1,
                sinf16_status::<TowardZero>(x).1,
            ]
        };
        let (inexact, underflow) = (Status::INEXACT, Status::UNDERFLOW);
        assert_eq!(flags(0x3c00), [inexact; 4]);
        assert_eq!(flags(0x0001), [underflow | inexact; 4]);
        assert_eq!(flags(0x0000), [Status::NONE; 4]);
        assert_eq!(flags(0x8000), [Status::NONE; 4]);
        assert_eq!(flags(0x7c00), [Status::INVALID; 4]);
        assert_eq!(flags(0x7c01), [Status::INVALID; 4]);
        assert_eq!(flags(0x7e00), [Status::NONE; 4]);
        // The least normal argument, 2^-14: its sine is a hair below it, which
        // rounds to 2^-14 (normal: no underflow) to nearest and upward, and to the
        // largest subnormal (tiny) downward and toward zero.
        assert_eq!(
            flags(0x0400),
            [inexact, inexact, underflow | inexact, underflow | inexact]
        );
        assert_eq!(
            flags(0x8400),
            [inexact, underflow | inexact, inexact, underflow | inexact]
        );
    }
}
