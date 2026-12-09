//! The exception flags of `expm1`, computed from its own logic.
//!
//! The C raises them in the hardware status word as a side effect of the
//! arithmetic it runs; none of that can be read back from Rust (see
//! `crate::status`). Each flag is decided here from what the function knows,
//! in the same places the C raises it, and the oracle compares the result
//! with the C's flags under `fesetround` of each of the four modes, on every
//! input of the rounding-mode comparison.

use super::expm1_with;
use crate::rounding::{Rounding, RoundingMode};
use crate::status::Status;

/// e^`x` - 1 in the rounding mode `R` and the exception flags it raises: the
/// result is bit for bit that of [`expm1_with`], and the flags are those that
/// CORE-MATH's `cr_expm1` raises under `fesetround` of the mode (read there
/// with `fetestexcept`), with underflow after rounding as the type
/// [`Status`] documents.
///
/// - A NaN argument gives a NaN: invalid for a signaling NaN (quiet bit
///   clear), silent for a quiet one. The infinities and the zeros give exact
///   results (`expm1(-inf)` is -1, `expm1(+inf)` is +inf, `expm1(+-0)` is
///   +-0) and raise nothing.
/// - Every other argument raises inexact: e^x - 1 is transcendental for each
///   nonzero finite x (Lindemann-Weierstrass), so it is never a double and
///   the rounding is never exact, in any mode. That includes the tiny
///   arguments whose result is `x` or its neighbor, and the very negative
///   ones whose result is -1.
/// - Overflow, with inexact, for `x` of at least 0x1.62e42fefa39fp+9, the
///   least double above 1024 ln 2: e^x - 1 exceeds 2^1024 - 2^970 there, so
///   the result rounded with an unbounded exponent range is beyond the
///   largest double in every mode (the largest finite double itself is the
///   result toward zero and downward, but the flag is raised all the same).
///   The double before it has an e^x below 2^1024 by a relative 2.4e-14.
/// - Underflow, with inexact, for a result below 2^-1022 in magnitude (only
///   the arguments with |x| below 2^-1022, whose result is `x` or its
///   neighbor toward zero), with one more case: the largest subnormal,
///   0x0.fffffffffffffp-1022, upward, whose result is 2^-1022 itself. The
///   exact value is a hair above `x`, and rounded upward to 53 bits with an
///   unbounded exponent it is the next number above `x` on the grid of
///   [2^-1023, 2^-1022), still below 2^-1022: tiny after rounding, so the
///   flag is raised although the double returned (the next one on the
///   subnormal grid) is the least normal.
pub fn expm1_status<R: Rounding>(x: f64) -> (f64, Status) {
    let result = expm1_with::<R>(x);
    (result, flags::<R>(x, result))
}

/// The flags of e^`x` - 1 given its rounded result.
fn flags<R: Rounding>(x: f64, result: f64) -> Status {
    let ix = x.to_bits();
    let aix = ix & (!0u64 >> 1);
    if aix > 0x7ff0_0000_0000_0000 {
        // NaN: a signaling one (quiet bit clear) is invalid.
        return if ix & (1 << 51) == 0 {
            Status::INVALID
        } else {
            Status::NONE
        };
    }
    if aix == 0x7ff0_0000_0000_0000 || aix == 0 {
        // expm1(+-inf) and expm1(+-0) are exact.
        return Status::NONE;
    }
    let mut status = Status::INEXACT;
    // x >= 0x1.62e42fefa39fp+9 (positive, so the sign bit is clear).
    if ix >= 0x4086_2e42_fefa_39f0 && ix >> 63 == 0 {
        status |= Status::OVERFLOW;
    }
    // |result| < 2^-1022, or the largest subnormal rounded up to 2^-1022.
    if result.to_bits() & (!0u64 >> 1) < 0x0010_0000_0000_0000
        || (R::MODE == RoundingMode::Upward && ix == 0x000f_ffff_ffff_ffff)
    {
        status |= Status::UNDERFLOW;
    }
    status
}
