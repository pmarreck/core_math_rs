//! The exception flags of `exp`, computed from its own logic.
//!
//! The C raises them in the hardware status word as a side effect of the
//! arithmetic it runs; none of that can be read back from Rust (see
//! `crate::status`). Each flag is decided here from what the function knows,
//! in the same places the C raises it, and the oracle compares the result
//! with the C's flags under `fesetround` of each of the four modes, on every
//! input of the rounding-mode comparison.

use super::exp_with;
use crate::rounding::Rounding;
use crate::status::Status;

/// `exp(x)` in the rounding mode `R` and the exception flags it raises: the
/// result is bit for bit that of [`exp_with`], and the flags are those that
/// CORE-MATH's `cr_exp` raises under `fesetround` of the mode (read there
/// with `fetestexcept`), with underflow after rounding as the type
/// [`Status`] documents.
///
/// - A NaN argument gives a NaN: invalid for a signaling NaN (quiet bit
///   clear), silent for a quiet one. The infinities and the zeros give exact
///   results (`exp(-inf)` is +0, `exp(+inf)` is +inf, `exp(+-0)` is 1) and
///   raise nothing.
/// - Every other argument raises inexact: exp(x) is transcendental for each
///   nonzero finite x (Lindemann-Weierstrass), so it is never a double and
///   the rounding is never exact, in any mode. That includes the tiny
///   arguments whose result rounds to 1.
/// - Overflow, with inexact, for x of at least 0x1.62e42fefa39fp+9, the least
///   double above 1024 ln 2: exp(x) exceeds 2^1024, so the result rounded with
///   an unbounded exponent range is beyond the largest double in every mode
///   (the largest finite double itself is the result toward zero and
///   downward, but the flag is raised all the same). The double before it has
///   an exp below 2^1024 by a relative 2.4e-14, which no mode rounds up.
/// - Underflow, with inexact, when the result is below 2^-1022 in magnitude
///   (a subnormal or a zero). A result that is subnormal as rounded to the
///   least subnormal's grid is also below 2^-1022 as rounded to 53 bits,
///   since the first is a subset of the second's grid and 2^-1022 is on both.
///   No argument has a result of exactly 2^-1022 (the doubles around
///   -1022 ln 2 give 0x1.00000000007cp-1022 and 0x0.ffffffffffe7cp-1022), so
///   this is also what tininess before rounding would give.
pub fn exp_status<R: Rounding>(x: f64) -> (f64, Status) {
    let result = exp_with::<R>(x);
    (result, flags(x, result))
}

/// The flags of `exp(x)` given its rounded result.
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
        // exp(+-inf) and exp(+-0) are exact.
        return Status::NONE;
    }
    let mut status = Status::INEXACT;
    // x >= 0x1.62e42fefa39fp+9 (positive, so the sign bit is clear).
    if ix >= 0x4086_2e42_fefa_39f0 && ix >> 63 == 0 {
        status |= Status::OVERFLOW;
    }
    // |result| < 2^-1022.
    if result.to_bits() & (!0u64 >> 1) < 0x0010_0000_0000_0000 {
        status |= Status::UNDERFLOW;
    }
    status
}
