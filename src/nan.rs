//! The bits of every NaN the functions return, the same on every platform.
//!
//! IEEE 754 fixes no NaN result's sign or payload, and chips differ: the
//! default NaN of x86-64 is negative (`0xfff8000000000000`), that of AArch64
//! positive, RISC-V returns its canonical NaN for every NaN an operation
//! produces, and WebAssembly may return any. Rust fixes the bits of no NaN that
//! arithmetic produces, nor those of the constant `f64::NAN`; `from_bits`,
//! `to_bits`, `abs`, `copysign` and negation keep every bit. So the functions
//! build each NaN result from bits (owner, 2026-12-12):
//!
//! - an invalid operation (an argument outside the domain, an infinity where
//!   the function has no limit) returns [`DEFAULT_NAN`], the positive quiet NaN
//!   with zero payload (AArch64's default NaN);
//! - a NaN argument returns itself with its quiet bit set, sign and payload
//!   kept ([`quieted`]), as IEEE 754-2019 6.2.3 recommends;
//! - of two NaN arguments, which 6.2.3 leaves open, a signaling one before a
//!   quiet one, else the first ([`quieted_of_two`]): AArch64's order (owner,
//!   2026-12-13).
//!
//! The binary32 functions follow the same rules with a float's bits:
//! [`DEFAULT_NAN32`] is `0x7fc00000` and [`quieted32`] sets the quiet bit
//! `0x00400000` of a NaN argument. The binary16 functions do too, on the
//! 16-bit pattern ([`DEFAULT_NAN16`] is `0x7e00`, [`quieted16`] sets
//! `0x0200`): on bits, so that the rule needs no `f16` value and is there
//! with or without the `f16` feature.
//!
//! CORE-MATH's C returns `0.0 / 0.0` or `x - x` for an invalid operation and
//! `x + x` for a NaN argument, whose bits are the target's. Of two NaN
//! arguments, its `pow` returns `x + x` whatever `y` is, and its `atan2`
//! returns `y0 + x0`, whose NaN the chip picks: x86-64 the first operand,
//! AArch64 a signaling one first. Its exception flags are not affected: they
//! are computed (`NAME_status`), not read from the chip.

/// The quiet bit of a binary64 NaN: the leading bit of its significand.
const QUIET: u64 = 1 << 51;

/// The bits of +infinity: a double whose bits without the sign exceed them is
/// a NaN.
const INFINITY: u64 = 0x7ff0_0000_0000_0000;

/// The NaN of an invalid operation: positive, quiet, with zero payload.
pub(crate) const DEFAULT_NAN: f64 = f64::from_bits(0x7ff8_0000_0000_0000);

/// `x` with its quiet bit set if it is a NaN, its sign and payload kept;
/// any other `x` unchanged. Integer operations only: the bits are the same on
/// every platform. Where the C returns `x + x` for `x` a NaN, an infinity or a
/// zero, this is the same value, with the NaN's bits fixed.
pub(crate) const fn quieted(x: f64) -> f64 {
    let bits = x.to_bits();
    if bits & !(1 << 63) > INFINITY {
        f64::from_bits(bits | QUIET)
    } else {
        x
    }
}

/// The quiet bit of a binary32 NaN: the leading bit of its significand.
const QUIET32: u32 = 1 << 22;

/// The bits of +infinity as a binary32: a float whose bits without the sign
/// exceed them is a NaN.
const INFINITY32: u32 = 0x7f80_0000;

/// The NaN of an invalid operation of a binary32 function: positive, quiet,
/// with zero payload, the binary32 counterpart of [`DEFAULT_NAN`].
pub(crate) const DEFAULT_NAN32: f32 = f32::from_bits(0x7fc0_0000);

/// `x` with its quiet bit set if it is a NaN, its sign and payload kept; any
/// other `x` unchanged: [`quieted`] for a binary32 argument. Where the C
/// returns `x + x` for a float `x`, this is the same value with the NaN's bits
/// fixed.
pub(crate) const fn quieted32(x: f32) -> f32 {
    let bits = x.to_bits();
    if bits & !(1 << 31) > INFINITY32 {
        f32::from_bits(bits | QUIET32)
    } else {
        x
    }
}

/// Whether `bits` are those of a signaling binary32 NaN: a NaN with its quiet
/// bit clear.
const fn is_signaling32(bits: u32) -> bool {
    bits & !(1 << 31) > INFINITY32 && bits & QUIET32 == 0
}

/// The NaN result of a binary32 function of two arguments, `a` the first, at
/// least one a NaN: [`quieted_of_two`] for floats (a signaling NaN before a
/// quiet one, else the first NaN, quieted; with one NaN argument, that one,
/// quieted; with none, `b` unchanged). Integer operations only.
pub(crate) const fn quieted_of_two32(a: f32, b: f32) -> f32 {
    let (a_bits, b_bits) = (a.to_bits(), b.to_bits());
    let a_is_nan = a_bits & !(1 << 31) > INFINITY32;
    if is_signaling32(a_bits) || (a_is_nan && !is_signaling32(b_bits)) {
        quieted32(a)
    } else {
        quieted32(b)
    }
}

/// The quiet bit of a binary16 NaN: the leading bit of its significand.
const QUIET16: u16 = 1 << 9;

/// The bits of +infinity as a binary16: a pattern whose bits without the sign
/// exceed them is a NaN.
const INFINITY16: u16 = 0x7c00;

/// The bits of the NaN of an invalid operation of a binary16 function:
/// positive, quiet, with zero payload, the binary16 counterpart of
/// [`DEFAULT_NAN`].
#[allow(
    dead_code,
    reason = "the first function that returns it lands in a later layer"
)]
pub(crate) const DEFAULT_NAN16: u16 = 0x7e00;

/// The bits `bits` of a binary16 value with the quiet bit set if they are a
/// NaN's, sign and payload kept; any other `bits` unchanged: [`quieted`] for a
/// binary16 argument, on its bit pattern. Where the C returns `x + x` or a
/// table's NaN for a `_Float16` `x`, this is the same value with the NaN's
/// bits fixed.
#[allow(
    dead_code,
    reason = "the first function that returns it lands in the next layer"
)]
pub(crate) const fn quieted16(bits: u16) -> u16 {
    if bits & !(1 << 15) > INFINITY16 {
        bits | QUIET16
    } else {
        bits
    }
}

/// Whether `bits` are those of a signaling NaN: a NaN with its quiet bit
/// clear.
const fn is_signaling(bits: u64) -> bool {
    bits & !(1 << 63) > INFINITY && bits & QUIET == 0
}

/// The NaN result of a function of two arguments, `a` the first, at least one
/// a NaN: a signaling NaN before a quiet one, else the first NaN, quieted
/// (AArch64's order, owner 2026-12-13). With one NaN argument, that one,
/// quieted; with none, `b` unchanged. Integer operations only, like
/// [`quieted`].
pub(crate) const fn quieted_of_two(a: f64, b: f64) -> f64 {
    let (a_bits, b_bits) = (a.to_bits(), b.to_bits());
    let a_is_nan = a_bits & !(1 << 63) > INFINITY;
    if is_signaling(a_bits) || (a_is_nan && !is_signaling(b_bits)) {
        quieted(a)
    } else {
        quieted(b)
    }
}

#[cfg(test)]
mod tests {
    use super::{
        DEFAULT_NAN, DEFAULT_NAN16, DEFAULT_NAN32, quieted, quieted_of_two, quieted_of_two32,
        quieted16, quieted32,
    };

    #[test]
    fn of_two_nans_a_signaling_one_comes_first_then_the_first_argument() {
        // (a, b, result), the bits written out: q quiet, s signaling; the
        // signs and payloads tell the arguments apart.
        let (q1, q2) = (0x7ff8_0000_0000_0001u64, 0xfff8_0000_0000_0002u64);
        let (s1, s2) = (0x7ff0_0000_0000_0003u64, 0xfff4_0000_0000_0004u64);
        let (s1_quiet, s2_quiet) = (0x7ff8_0000_0000_0003u64, 0xfffc_0000_0000_0004u64);
        let one = 0x3ff0_0000_0000_0000u64;
        let cases = [
            // Two quiet NaNs, or two signaling ones: the first.
            (q1, q2, q1),
            (q2, q1, q2),
            (s1, s2, s1_quiet),
            (s2, s1, s2_quiet),
            // A quiet and a signaling NaN: the signaling one, in either place.
            (q1, s2, s2_quiet),
            (s2, q1, s2_quiet),
            (q2, s1, s1_quiet),
            (s1, q2, s1_quiet),
            // One NaN: that one, quieted.
            (one, q2, q2),
            (q2, one, q2),
            (one, s1, s1_quiet),
            (s1, one, s1_quiet),
            // An infinity is not a NaN.
            (0x7ff0_0000_0000_0000, q1, q1),
            (q1, 0xfff0_0000_0000_0000, q1),
        ];
        for (a, b, result) in cases {
            assert_eq!(
                quieted_of_two(f64::from_bits(a), f64::from_bits(b)).to_bits(),
                result,
                "{a:#018x} {b:#018x}"
            );
        }
    }

    #[test]
    fn of_two_binary32_nans_a_signaling_one_comes_first_then_the_first_argument() {
        // (a, b, result), the bits written out: q quiet, s signaling.
        let (q1, q2) = (0x7fc0_0001u32, 0xffc0_0002u32);
        let (s1, s2) = (0x7f80_0003u32, 0xffa0_0004u32);
        let (s1_quiet, s2_quiet) = (0x7fc0_0003u32, 0xffe0_0004u32);
        let one = 0x3f80_0000u32;
        let cases = [
            (q1, q2, q1),
            (q2, q1, q2),
            (s1, s2, s1_quiet),
            (s2, s1, s2_quiet),
            (q1, s2, s2_quiet),
            (s2, q1, s2_quiet),
            (q2, s1, s1_quiet),
            (s1, q2, s1_quiet),
            (one, q2, q2),
            (q2, one, q2),
            (one, s1, s1_quiet),
            (s1, one, s1_quiet),
            // An infinity is not a NaN.
            (0x7f80_0000, q1, q1),
            (q1, 0xff80_0000, q1),
            // No NaN: the second argument unchanged.
            (one, 0x4000_0000, 0x4000_0000),
        ];
        for (a, b, result) in cases {
            assert_eq!(
                quieted_of_two32(f32::from_bits(a), f32::from_bits(b)).to_bits(),
                result,
                "{a:#010x} {b:#010x}"
            );
        }
    }

    #[test]
    fn the_binary32_default_nan_is_positive_quiet_with_zero_payload() {
        assert_eq!(DEFAULT_NAN32.to_bits(), 0x7fc0_0000);
        assert!(DEFAULT_NAN32.is_nan());
    }

    #[test]
    fn a_binary32_nan_keeps_its_sign_and_payload_and_becomes_quiet() {
        let cases = [
            (0x7f80_0001u32, 0x7fc0_0001u32),
            (0x7fa0_0000, 0x7fe0_0000),
            (0xff80_0123, 0xffc0_0123),
            (0x7fc0_0000, 0x7fc0_0000),
            (0xffc0_0000, 0xffc0_0000),
            (0x7fff_ffff, 0x7fff_ffff),
            (0xffbf_ffff, 0xffff_ffff),
            // Not NaNs: the infinities, the zeros and the finite floats.
            (0x7f80_0000, 0x7f80_0000),
            (0xff80_0000, 0xff80_0000),
            (0, 0),
            (0x8000_0000, 0x8000_0000),
            (0x7f7f_ffff, 0x7f7f_ffff),
            (1, 1),
        ];
        for (argument, result) in cases {
            assert_eq!(
                quieted32(f32::from_bits(argument)).to_bits(),
                result,
                "{argument:#010x}"
            );
        }
    }

    #[test]
    fn the_binary16_default_nan_is_positive_quiet_with_zero_payload() {
        assert_eq!(DEFAULT_NAN16, 0x7e00);
    }

    #[test]
    fn a_binary16_nan_keeps_its_sign_and_payload_and_becomes_quiet() {
        let cases = [
            (0x7c01u16, 0x7e01u16),
            (0x7d00, 0x7f00),
            (0xfc01, 0xfe01),
            (0x7e00, 0x7e00),
            (0xfe00, 0xfe00),
            (0x7fff, 0x7fff),
            (0xfdff, 0xffff),
            // Not NaNs: the infinities, the zeros and the finite values.
            (0x7c00, 0x7c00),
            (0xfc00, 0xfc00),
            (0, 0),
            (0x8000, 0x8000),
            (0x7bff, 0x7bff),
            (1, 1),
        ];
        for (argument, result) in cases {
            assert_eq!(quieted16(argument), result, "{argument:#06x}");
        }
    }

    #[test]
    fn the_default_nan_is_positive_quiet_with_zero_payload() {
        assert_eq!(DEFAULT_NAN.to_bits(), 0x7ff8_0000_0000_0000);
        assert!(DEFAULT_NAN.is_nan());
    }

    #[test]
    fn a_nan_keeps_its_sign_and_payload_and_becomes_quiet() {
        // (argument, result): signaling NaNs gain the quiet bit, quiet ones
        // are unchanged, the sign and the payload stay.
        let cases = [
            (0x7ff0_0000_0000_0001, 0x7ff8_0000_0000_0001),
            (0x7ff4_0000_0000_0000, 0x7ffc_0000_0000_0000),
            (0xfff0_0000_0000_0123, 0xfff8_0000_0000_0123),
            (0x7ff8_0000_0000_0000, 0x7ff8_0000_0000_0000),
            (0xfff8_0000_0000_0000, 0xfff8_0000_0000_0000),
            (0x7fff_ffff_ffff_ffff, 0x7fff_ffff_ffff_ffff),
            (0xfff7_ffff_ffff_ffff, 0xffff_ffff_ffff_ffff),
        ];
        for (argument, result) in cases {
            assert_eq!(
                quieted(f64::from_bits(argument)).to_bits(),
                result,
                "{argument:#018x}"
            );
        }
    }

    #[test]
    fn every_other_double_is_unchanged() {
        // The infinities and the zeros are where the C's x + x meets this;
        // they and the finite doubles next to them must keep every bit.
        let cases = [
            0x7ff0_0000_0000_0000u64,
            0xfff0_0000_0000_0000,
            0,
            0x8000_0000_0000_0000,
            0x7fef_ffff_ffff_ffff,
            0xffef_ffff_ffff_ffff,
            1,
            0x3ff0_0000_0000_0000,
        ];
        for bits in cases {
            assert_eq!(
                quieted(f64::from_bits(bits)).to_bits(),
                bits,
                "{bits:#018x}"
            );
        }
    }
}
