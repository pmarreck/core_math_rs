//! The exception flags of `log10f16`, computed from its own logic.
//!
//! The C raises them in the hardware status word as a side effect of the
//! arithmetic it runs (a float sum and the conversion of its result to
//! `_Float16`); none of that can be read back from Rust (see `crate::status`).
//! Each flag is decided here from what the function knows, and the oracle
//! compares the result with the C's flags under `fesetround` of each of the
//! four modes on every one of the 65,536 arguments.

use super::log10f16_with;
use crate::rounding::Rounding;
use crate::status::Status;

/// `log10f16(x)` in the rounding mode `R` and the exception flags it raises: the
/// result is bit for bit that of [`log10f16_with`], and the flags are those IEEE
/// 754 requires (the C's, where the oracle's table of deviations does not say
/// otherwise).
///
/// - A NaN argument gives a NaN: invalid for a signaling NaN (quiet bit
///   clear), silent for a quiet one.
/// - A zero (either sign) gives -infinity and divides by zero, exactly.
/// - A negative argument, -infinity included, has no logarithm: invalid, and
///   the default NaN.
/// - Positive infinity gives itself without raising any flags.
/// - Exactly five positive finite inputs have exact results. If log10(x)
///   is a reduced fraction p/q, then x^q = 10^p. Comparing the factors of
///   2 gives q = 1. A negative power of ten is never dyadic, and the
///   largest representable power is 10000.
/// - Every other positive finite input raises inexact. The two neighbors
///   of 1 have logarithms of magnitude greater than 2^-13, and all finite
///   results have magnitude less than 8.
pub fn log10f16_status<R: Rounding>(x: f16) -> (f16, Status) {
    (log10f16_with::<R>(x), flags(x.to_bits()))
}

/// The flags of `log10f16(x)`, given the bits of the argument.
fn flags(ix: u16) -> Status {
    let aix = ix & 0x7fff;
    if aix > 0x7c00 {
        // NaN: a signaling one (quiet bit clear) is invalid.
        return if ix & (1 << 9) == 0 {
            Status::INVALID
        } else {
            Status::NONE
        };
    }
    if aix == 0 {
        return Status::DIVIDE_BY_ZERO;
    }
    if ix >> 15 != 0 {
        // Negative, -inf included.
        return Status::INVALID;
    }
    // Positive infinity and the five powers 1, 10, 100, 1000, 10000.
    match ix {
        0x7c00 | 0x3c00 | 0x4900 | 0x5640 | 0x63d0 | 0x70e2 => Status::NONE,
        _ => Status::INEXACT,
    }
}

#[cfg(test)]
mod tests {
    use super::super::{log10f16, log10f16_with};
    use super::log10f16_status;
    use crate::rounding::{Downward, Nearest, TowardZero, Upward};
    use crate::status::Status;

    /// The result bits in the order nearest, upward, downward, toward zero.
    fn in_each_mode(x: u16) -> [u16; 4] {
        let x = f16::from_bits(x);
        [
            log10f16_with::<Nearest>(x).to_bits(),
            log10f16_with::<Upward>(x).to_bits(),
            log10f16_with::<Downward>(x).to_bits(),
            log10f16_with::<TowardZero>(x).to_bits(),
        ]
    }

    #[test]
    fn every_power_of_ten_returns_its_exponent_exactly() {
        for e in 0..=4 {
            let x = 10u32.pow(e) as f16;
            let expected = (e as f16).to_bits();
            assert_eq!(in_each_mode(x.to_bits()), [expected; 4], "10^{e}");
            assert_eq!(log10f16(x).to_bits(), expected);
            assert_eq!(log10f16_status::<Nearest>(x).1, Status::NONE);
            assert_eq!(log10f16_status::<Upward>(x).1, Status::NONE);
            assert_eq!(log10f16_status::<Downward>(x).1, Status::NONE);
            assert_eq!(log10f16_status::<TowardZero>(x).1, Status::NONE);
        }
    }

    #[test]
    fn nonintegral_logarithms_in_each_mode() {
        for (input, want) in [
            // The two neighbors of 1 give magnitudes of 1779.3046...
            // and 1778.0021... in units of the last place.
            (0x3bff, [0x8af3, 0x8af3, 0x8af4, 0x8af3]),
            (0x3c01, [0x0ef2, 0x0ef3, 0x0ef2, 0x0ef2]),
            (0x4200, [0x37a2, 0x37a3, 0x37a2, 0x37a2]), // 3
            (0x0003, [0xc6bf, 0xc6bf, 0xc6c0, 0xc6bf]), // 3 * 2^-24
            (0x7bff, [0x44d1, 0x44d1, 0x44d0, 0x44d0]), // 65504
        ] {
            assert_eq!(in_each_mode(input), want, "log10f16({input:#06x})");
        }
    }

    #[test]
    fn the_zeros_the_infinities_and_the_nans_follow_the_rule() {
        for (x, want) in [
            (0x7c00u16, 0x7c00u16),
            (0x0000, 0xfc00),
            (0x8000, 0xfc00),
            // A negative argument, -inf included: the default NaN.
            (0xbc00, 0x7e00),
            (0xfc00, 0x7e00),
            // A NaN argument comes back with its quiet bit set, sign and payload kept.
            (0x7c01, 0x7e01),
            (0xfc01, 0xfe01),
            (0x7e12, 0x7e12),
        ] {
            assert_eq!(in_each_mode(x), [want; 4], "log10f16({x:#06x})");
        }
    }

    #[test]
    fn the_flags_are_the_ones_ieee_754_requires() {
        let flags = |x: u16| {
            let x = f16::from_bits(x);
            [
                log10f16_status::<Nearest>(x).1,
                log10f16_status::<Upward>(x).1,
                log10f16_status::<Downward>(x).1,
                log10f16_status::<TowardZero>(x).1,
            ]
        };
        assert_eq!(flags(0x4200), [Status::INEXACT; 4]);
        assert_eq!(flags(0x3c00), [Status::NONE; 4]);
        assert_eq!(flags(0x0000), [Status::DIVIDE_BY_ZERO; 4]);
        assert_eq!(flags(0x8000), [Status::DIVIDE_BY_ZERO; 4]);
        assert_eq!(flags(0xbc00), [Status::INVALID; 4]);
        assert_eq!(flags(0xfc00), [Status::INVALID; 4]);
        assert_eq!(flags(0x7c00), [Status::NONE; 4]);
        assert_eq!(flags(0x7c01), [Status::INVALID; 4]);
        assert_eq!(flags(0x7e00), [Status::NONE; 4]);
        assert_eq!(flags(0x0003), [Status::INEXACT; 4]);
    }
}
