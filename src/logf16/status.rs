//! The exception flags of `logf16`, computed from its own logic.
//!
//! The C raises them in the hardware status word as a side effect of the
//! arithmetic it runs (a float sum and the conversion of its result to
//! `_Float16`); none of that can be read back from Rust (see `crate::status`).
//! Each flag is decided here from what the function knows, and the oracle
//! compares the result with the C's flags under `fesetround` of each of the
//! four modes on every one of the 65,536 arguments.

use super::logf16_with;
use crate::rounding::Rounding;
use crate::status::Status;

/// `logf16(x)` in the rounding mode `R` and the exception flags it raises: the
/// result is bit for bit that of [`logf16_with`], and the flags are those IEEE
/// 754 requires (the C's, where the oracle's table of deviations does not say
/// otherwise).
///
/// - A NaN argument gives a NaN: invalid for a signaling NaN (quiet bit
///   clear), silent for a quiet one.
/// - A zero (either sign) gives -infinity and divides by zero, exactly.
/// - A negative argument, -infinity included, has no logarithm: invalid, and
///   the default NaN.
/// - +infinity gives +infinity, and 1 gives +0, both exactly, raising nothing.
/// - Every other argument (a positive finite one but 1) raises inexact: the
///   logarithm of an algebraic number but 1 is transcendental
///   (Lindemann-Weierstrass), so it is never a binary16 value and the
///   rounding is never exact, in any mode.
/// - `logf16` never overflows or underflows. For positive finite inputs the
///   exact logarithm lies between −16.64 and 11.09. The input just below 1
///   gives the smallest nonzero magnitude, about 0.0004884. Even rounded
///   toward zero, its magnitude is eight times the least normal value.
pub fn logf16_status<R: Rounding>(x: f16) -> (f16, Status) {
    (logf16_with::<R>(x), flags(x.to_bits()))
}

/// The flags of `logf16(x)`, given the bits of the argument.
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
    if ix == 0x7c00 || ix == 0x3c00 {
        // logf16(+inf) and logf16(1) are exact.
        return Status::NONE;
    }
    Status::INEXACT
}

#[cfg(test)]
mod tests {
    use super::super::{logf16, logf16_with};
    use super::logf16_status;
    use crate::rounding::{Downward, Nearest, TowardZero, Upward};
    use crate::status::Status;

    /// The result bits in the order nearest, upward, downward, toward zero.
    fn in_each_mode(x: u16) -> [u16; 4] {
        let x = f16::from_bits(x);
        [
            logf16_with::<Nearest>(x).to_bits(),
            logf16_with::<Upward>(x).to_bits(),
            logf16_with::<Downward>(x).to_bits(),
            logf16_with::<TowardZero>(x).to_bits(),
        ]
    }

    /// The results of MPFR (tests/mpfr/univariate16.c) in each mode.
    #[test]
    fn the_results_in_each_mode_are_the_correctly_rounded_ones() {
        let cases: [(u16, [u16; 4]); 7] = [
            // log(2) = 0.693147...
            (0x4000, [0x398c, 0x398c, 0x398b, 0x398b]),
            // log(0.5)
            (0x3800, [0xb98c, 0xb98b, 0xb98c, 0xb98b]),
            // In units of 2^-21, the logarithms of the neighbors of 1 are
            // approximately -1024.250081 and 2047.000651.
            (0x3bff, [0x9000, 0x9000, 0x9001, 0x9000]),
            (0x3c01, [0x13ff, 0x1400, 0x13ff, 0x13ff]),
            // log(65504) = 11.0898...
            (0x7bff, [0x498c, 0x498c, 0x498b, 0x498b]),
            // log of the least subnormal, 2^-24: -16.6355...
            (0x0001, [0xcc29, 0xcc28, 0xcc29, 0xcc28]),
            (0x3c00, [0; 4]),
        ];
        for (x, want) in cases {
            assert_eq!(in_each_mode(x), want, "logf16({x:#06x})");
        }
        assert_eq!(logf16(f16::from_bits(0x4000)).to_bits(), 0x398c);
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
            assert_eq!(in_each_mode(x), [want; 4], "logf16({x:#06x})");
        }
    }

    #[test]
    fn the_flags_are_the_ones_ieee_754_requires() {
        let flags = |x: u16| {
            let x = f16::from_bits(x);
            [
                logf16_status::<Nearest>(x).1,
                logf16_status::<Upward>(x).1,
                logf16_status::<Downward>(x).1,
                logf16_status::<TowardZero>(x).1,
            ]
        };
        assert_eq!(flags(0x4000), [Status::INEXACT; 4]);
        assert_eq!(flags(0x3c00), [Status::NONE; 4]);
        assert_eq!(flags(0x0000), [Status::DIVIDE_BY_ZERO; 4]);
        assert_eq!(flags(0x8000), [Status::DIVIDE_BY_ZERO; 4]);
        assert_eq!(flags(0xbc00), [Status::INVALID; 4]);
        assert_eq!(flags(0xfc00), [Status::INVALID; 4]);
        assert_eq!(flags(0x7c00), [Status::NONE; 4]);
        assert_eq!(flags(0x7c01), [Status::INVALID; 4]);
        assert_eq!(flags(0x7e00), [Status::NONE; 4]);
        assert_eq!(flags(0x0001), [Status::INEXACT; 4]);
    }
}
