//! The exception flags of `tanh`, computed from its own logic.
//!
//! The C raises them in the hardware status word as a side effect of the
//! arithmetic it runs; none of that can be read back from Rust (see
//! `crate::status`). Each flag is decided here from what the function knows,
//! in the same places the C raises it, and the oracle compares the result
//! with the C's flags under `fesetround` of each of the four modes, on every
//! input of the rounding-mode comparison.

use super::tanh_with;
use crate::rounding::Rounding;
use crate::status::Status;

/// `tanh(x)` in the rounding mode `R` and the exception flags it raises: the
/// result is bit for bit that of [`tanh_with`], and the flags are those that
/// CORE-MATH's `cr_tanh` raises under `fesetround` of the mode (read there
/// with `fetestexcept`), with underflow after rounding as the type
/// [`Status`] documents.
///
/// - A NaN argument gives a NaN: invalid for a signaling NaN (quiet bit
///   clear), silent for a quiet one. The infinities give +-1 and the zeros
///   themselves, exactly, and raise nothing.
/// - Every other argument raises inexact: tanh(x) is transcendental for each
///   nonzero finite x (it is a rational function, with rational coefficients,
///   of e^(2x), which Lindemann-Weierstrass makes transcendental), so it is
///   never a double and the rounding is never exact, in any mode. That
///   includes the tiny arguments whose result rounds to `x` and the large
///   ones whose result rounds to +-1.
/// - Underflow, with inexact, when the result is below 2^-1022 in magnitude
///   (a subnormal or a zero): tanh(x) = x - x^3/3 + ... is below `x` in
///   magnitude, so for a subnormal `x` the result with an unbounded exponent
///   range (rounded to 53 bits: `x` or the double toward zero on the grid of
///   the binade below 2^-1022) is tiny, and it is the result itself. For
///   `x` = +-2^-1022 the exact value is just below 2^-1022 in magnitude: the
///   modes that round toward zero give the double below 2^-1022 (underflow),
///   and the others give 2^-1022 (none), as the C's comment says. For every
///   larger |x| the result is at least 2^-1022, the neighbor toward zero of
///   `x` included.
/// - Never overflow (|tanh(x)| < 1) and never divide by zero.
pub fn tanh_status<R: Rounding>(x: f64) -> (f64, Status) {
    let result = tanh_with::<R>(x);
    (result, flags(x, result))
}

/// The flags of `tanh(x)` given its rounded result.
fn flags(x: f64, result: f64) -> Status {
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
        // tanh(+-inf) and tanh(+-0) are exact.
        return Status::NONE;
    }
    let mut status = Status::INEXACT;
    // |result| < 2^-1022.
    if result.to_bits() & (!0u64 >> 1) < 0x0010_0000_0000_0000 {
        status |= Status::UNDERFLOW;
    }
    status
}
