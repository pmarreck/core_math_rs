//! The exception flags of `expf16`, computed from its own logic.
//!
//! The C raises them in the hardware status word as a side effect of the
//! arithmetic it runs (a float product and the conversion of its result to
//! `_Float16`); none of that can be read back from Rust (see `crate::status`).
//! Each flag is decided here from what the function knows, and the oracle
//! compares the result with the C's flags under `fesetround` of each of the
//! four modes on every one of the 65,536 arguments.

use super::expf16_with;
use crate::rounding::Rounding;
use crate::status::Status;

/// `expf16(x)` in the rounding mode `R` and the exception flags it raises: the
/// result is bit for bit that of [`expf16_with`], and the flags are those IEEE
/// 754 requires, which CORE-MATH's `cr_expf16` raises under `fesetround` of the
/// mode (read there with `fetestexcept`) except where the oracle's table of
/// deviations says otherwise, with underflow after rounding as the type
/// [`Status`] documents (for binary16: below 2^-14).
///
/// - A NaN argument gives a NaN: invalid for a signaling NaN (quiet bit
///   clear), silent for a quiet one. The infinities and the zeros give exact
///   results (`expf16(-inf)` is +0, `expf16(+inf)` is +inf, `expf16(+-0)` is 1)
///   and raise nothing.
/// - Every other argument raises inexact: exp(x) is transcendental for each
///   nonzero finite x (Lindemann-Weierstrass), so it is never a binary16 value
///   and the rounding is never exact, in any mode. That includes the tiny
///   arguments whose result rounds to 1.
/// - Overflow accompanies inexact for finite x at least 11.09375 (0x498c).
///   Its exponential exceeds 65536, so even rounding down with an unbounded
///   exponent gives a value above 65504. The preceding input, 11.0859375,
///   has an exponential below 65248.
/// - Underflow accompanies inexact for finite x at most −9.7109375 (0xc8db).
///   In units of 2⁻²⁴ its exponential is between 1016 and 1017. The next
///   input toward zero, −9.703125 (0xc8da), gives a value above 1024 units.
///   Thus every mode puts these inputs on opposite sides of the least
///   normal value, and the stored result suffices to detect tininess here.
pub fn expf16_status<R: Rounding>(x: f16) -> (f16, Status) {
    let result = expf16_with::<R>(x);
    (result, flags(x.to_bits(), result.to_bits()))
}

/// The flags of `expf16(x)` given the bits of the argument and of its rounded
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
    if aix == 0x7c00 || aix == 0 {
        // expf16(+-inf) and expf16(+-0) are exact.
        return Status::NONE;
    }
    let mut status = Status::INEXACT;
    // x above the argument whose exp is 2^16 (positive, so the sign bit is clear).
    if ix > OVERFLOW_FROM && ix >> 15 == 0 {
        status |= Status::OVERFLOW;
    }
    // |result| < 2^-14.
    if result & 0x7fff < 0x0400 {
        status |= Status::UNDERFLOW;
    }
    status
}

/// The bits of the greatest positive argument whose exp does not overflow:
/// 11.0859375, below ln(65504) = 11.08986...; the next value, 11.09375, is above
/// ln(65520) = 11.09011..., and the thresholds of all four modes (between ln(65504)
/// and ln(65536) = 11.09035...) lie between the two.
const OVERFLOW_FROM: u16 = 0x498b;

#[cfg(test)]
mod tests {
    use super::super::{expf16, expf16_with};
    use super::expf16_status;
    use crate::rounding::{Downward, Nearest, TowardZero, Upward};
    use crate::status::Status;

    /// The result bits in the order nearest, upward, downward, toward zero.
    fn in_each_mode(x: u16) -> [u16; 4] {
        let x = f16::from_bits(x);
        [
            expf16_with::<Nearest>(x).to_bits(),
            expf16_with::<Upward>(x).to_bits(),
            expf16_with::<Downward>(x).to_bits(),
            expf16_with::<TowardZero>(x).to_bits(),
        ]
    }

    /// The results of MPFR (tests/mpfr/univariate16.c) in each mode: a result
    /// next to a boundary, the overflow and the underflow of every mode, and the
    /// tiny arguments.
    #[test]
    fn the_results_in_each_mode_are_the_correctly_rounded_ones() {
        let cases: [(u16, [u16; 4]); 9] = [
            // exp(1) = 2.71828...
            (0x3c00, [0x4170, 0x4170, 0x416f, 0x416f]),
            // exp(12) = 162754.79...: infinity to nearest and upward, the largest value otherwise.
            (0x4a00, [0x7c00, 0x7c00, 0x7bff, 0x7bff]),
            // Here the encodings count units of 2^-24. The exact values in
            // those units are approximately 1024.958, 1016.982 and 761.684.
            (0xc8da, [1025, 1025, 1024, 1024]),
            (0xc8db, [1017, 1017, 1016, 1016]),
            (0xc900, [762, 762, 761, 761]),
            // exp(-17.5) = 2.5e-8: below half the least subnormal (the least one is 6e-8).
            (0xcc60, [0, 1, 0, 0]),
            (0, [0x3c00; 4]),
            // exp(2^-24) = 1 + 6e-8: 1, or the next value above 1.
            (1, [0x3c00, 0x3c01, 0x3c00, 0x3c00]),
            (0x8001, [0x3c00, 0x3c00, 0x3bff, 0x3bff]),
        ];
        for (x, want) in cases {
            assert_eq!(in_each_mode(x), want, "expf16({x:#06x})");
        }
        assert_eq!(expf16(f16::from_bits(0x3c00)).to_bits(), 0x4170);
    }

    #[test]
    fn the_infinities_the_zeros_and_the_nans_are_exact_in_every_mode() {
        for (x, want) in [
            (0x7c00u16, 0x7c00u16),
            (0xfc00, 0),
            (0x8000, 0x3c00),
            // A NaN argument comes back with its quiet bit set, sign and payload kept.
            (0x7c01, 0x7e01),
            (0xfe12, 0xfe12),
        ] {
            assert_eq!(in_each_mode(x), [want; 4], "expf16({x:#06x})");
        }
    }

    #[test]
    fn the_flags_are_the_ones_ieee_754_requires() {
        let flags = |x: u16| {
            let x = f16::from_bits(x);
            [
                expf16_status::<Nearest>(x).1,
                expf16_status::<Upward>(x).1,
                expf16_status::<Downward>(x).1,
                expf16_status::<TowardZero>(x).1,
            ]
        };
        let inexact = Status::INEXACT;
        assert_eq!(flags(0x3c00), [inexact; 4]);
        assert_eq!(flags(0x4a00), [Status::OVERFLOW | inexact; 4]);
        assert_eq!(flags(0xc8da), [inexact; 4]);
        assert_eq!(flags(0xc8db), [Status::UNDERFLOW | inexact; 4]);
        assert_eq!(flags(0xc900), [Status::UNDERFLOW | inexact; 4]);
        assert_eq!(flags(0xcc60), [Status::UNDERFLOW | inexact; 4]);
        assert_eq!(flags(0), [Status::NONE; 4]);
        assert_eq!(flags(0x7c01), [Status::INVALID; 4]);
        assert_eq!(flags(0x7e00), [Status::NONE; 4]);
        // The argument just below and just at the overflow threshold.
        assert_eq!(flags(0x498b), [inexact; 4]);
        assert_eq!(flags(0x498c), [Status::OVERFLOW | inexact; 4]);
    }
}
