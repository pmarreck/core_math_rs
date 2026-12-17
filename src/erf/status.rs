//! The exception flags of `erf`, computed from its own logic.
//!
//! The C raises them in the hardware status word as a side effect of the
//! arithmetic it runs; none of that can be read back from Rust (see
//! `crate::status`). Each flag is decided here from what the function knows,
//! and the oracle compares the result with the C's flags under `fesetround` of
//! each of the four modes, on every input of the rounding-mode comparison.

use super::erf_with;
use crate::rounding::{Rounding, RoundingMode};
use crate::status::Status;

/// The bits of X0 = 0x1.c5bf891b4ef6ap-1023, the largest argument at which
/// erf is tiny in some mode (see `flags`).
const LAST_TINY: u64 = 0x000e_2dfc_48da_77b5;

/// `erf(x)` in the rounding mode `R` and the exception flags it raises: the
/// result is bit for bit that of [`erf_with`], and the flags are those that
/// CORE-MATH's `cr_erf` raises under `fesetround` of the mode (read there
/// with `fetestexcept`), with underflow after rounding as the type
/// [`Status`] documents.
///
/// - A NaN argument gives a NaN: invalid for a signaling NaN (quiet bit
///   clear), silent for a quiet one. The zeros give themselves and the
///   infinities +-1, exactly, and raise nothing.
/// - Every other argument raises inexact: erf(x) is transcendental for each
///   nonzero finite algebraic x (Lindemann-Weierstrass), so it is never a
///   double and the rounding is never exact, in any mode. This includes the
///   large arguments, whose result is 1 (-1) or the double next to it: the
///   exact value is strictly between.
/// - Underflow, with inexact, where erf(x) rounded to 53 bits with an
///   unbounded exponent range (tininess after rounding) is below 2^-1022 in
///   magnitude. erf(x) is 2 x / sqrt(pi) to a relative 2^-123 there, 1.128 |x|,
///   so it is below 2^-1022 for the subnormal arguments up to X0 =
///   0x1.c5bf891b4ef6ap-1023, the nearest double to sqrt(pi) / 2 * 2^-1022.
///   MPFR (3000 bits, `mpfr-erf-underflow.c`): erf(X0) is 0.7388 of a step
///   (2^-1075, the gap of the 53-bit grid just below 2^-1022) below 2^-1022,
///   the double before X0 gives 2.99 steps below, the double after X0 gives
///   1.52 steps above 2^-1022. So every argument below X0 is tiny in every
///   mode (rounding up leaves the value at least 2 steps below 2^-1022), and
///   every argument above it is not. At X0 the value is rounded to the grid:
///   to nearest it is the step below 2^-1022 (0.74 > 1/2 step away from
///   2^-1022): tiny; rounded away from zero it is 2^-1022 itself, not tiny;
///   rounded toward zero it is the step below, tiny.
/// - erf never overflows and never divides by zero (|erf| < 1).
pub fn erf_status<R: Rounding>(x: f64) -> (f64, Status) {
    (erf_with::<R>(x), flags::<R>(x))
}

/// The flags of `erf(x)` in the mode `R`.
fn flags<R: Rounding>(x: f64) -> Status {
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
    // The infinities give +-1 exactly, the zeros themselves.
    if aix == 0x7ff0_0000_0000_0000 || aix == 0 {
        return Status::NONE;
    }
    let mut status = Status::INEXACT;
    // At X0 the mode that rounds the magnitude away from zero gives 2^-1022.
    let away = match R::MODE {
        RoundingMode::Nearest | RoundingMode::TowardZero => false,
        RoundingMode::Upward => x > 0.0,
        RoundingMode::Downward => x < 0.0,
    };
    if aix < LAST_TINY || (aix == LAST_TINY && !away) {
        status |= Status::UNDERFLOW;
    }
    status
}
