//! The exception flags of `sinh`, computed from its own logic.
//!
//! The C raises them in the hardware status word as a side effect of the
//! arithmetic it runs; none of that can be read back from Rust (see
//! `crate::status`). Each flag is decided here from what the function knows,
//! in the same places the C raises it, and the oracle compares the result
//! with the C's flags under `fesetround` of each of the four modes, on every
//! input of the rounding-mode comparison.

use super::sinh_with;
use crate::rounding::Rounding;
use crate::status::Status;

/// `sinh(x)` in the rounding mode `R` and the exception flags it raises: the
/// result is bit for bit that of [`sinh_with`], and the flags are those that
/// CORE-MATH's `cr_sinh` raises under `fesetround` of the mode (read there
/// with `fetestexcept`), with underflow after rounding as the type
/// [`Status`] documents.
///
/// - A NaN argument gives a NaN: invalid for a signaling NaN (quiet bit
///   clear), silent for a quiet one. The infinities give themselves and the
///   zeros themselves, exactly, and raise nothing.
/// - Every other argument raises inexact: sinh(x) is transcendental for each
///   nonzero finite x (Lindemann-Weierstrass), so it is never a double and
///   the rounding is never exact, in any mode. That includes the tiny
///   arguments whose result rounds to `x`.
/// - Overflow, with inexact, for |x| of at least 0x1.633ce8fb9f87ep+9, the
///   least double above 1025 ln 2 = 710.4758600739...: |sinh(x)| exceeds
///   2^1024 there, so the result rounded with an unbounded exponent range is
///   beyond the largest double in every mode (the largest finite double itself
///   is the result toward zero and, for a positive `x`, downward, but the flag
///   is raised all the same). The double before it has a sinh below 2^1024 by
///   a relative 7.9e-14, which no mode rounds up (MPFR, 2000 bits).
/// - Underflow, with inexact, for every nonzero subnormal argument (|x| <
///   2^-1022) and no other. sinh(x) = x + x^3/6 + ... is beyond `x` in
///   magnitude by far less than the least subnormal; rounded to 53 bits with
///   an unbounded exponent range (tininess after rounding) it is `x` or the
///   double beyond it on the grid of the binade below 2^-1022, so below
///   2^-1022: tiny. This includes the largest subnormal rounded away from
///   zero, whose result is the normal number 2^-1022 (so the test is on the
///   argument, not on the result). For |x| = 2^-1022 the value is not below
///   2^-1022 in any mode.
/// - Never divide by zero.
pub fn sinh_status<R: Rounding>(x: f64) -> (f64, Status) {
    (sinh_with::<R>(x), flags(x))
}

/// The flags of `sinh(x)`.
fn flags(x: f64) -> Status {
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
        // sinh(+-inf) and sinh(+-0) are exact.
        return Status::NONE;
    }
    let mut status = Status::INEXACT;
    // |x| >= 0x1.633ce8fb9f87ep+9 (the infinity is handled above).
    if aix >= 0x4086_33ce_8fb9_f87e {
        status |= Status::OVERFLOW;
    }
    // 0 < |x| < 2^-1022.
    if aix < 0x0010_0000_0000_0000 {
        status |= Status::UNDERFLOW;
    }
    status
}
