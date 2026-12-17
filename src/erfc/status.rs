//! The exception flags of `erfc`, computed from its own logic.
//!
//! The C raises them in the hardware status word as a side effect of the
//! arithmetic it runs; none of that can be read back from Rust (see
//! `crate::status`). Each flag is decided here from what the function knows,
//! and the oracle compares the result with the C's flags under `fesetround` of
//! each of the four modes, on every input of the rounding-mode comparison.

use super::erfc_with;
use crate::rounding::Rounding;
use crate::status::Status;

/// The bits of 0x1.a8b12fc6e4892p+4, the least argument at which erfc(x)
/// is tiny (see `flags`).
const FIRST_TINY: u64 = 0x403a_8b12_fc6e_4892;

/// `erfc(x)` in the rounding mode `R` and the exception flags it raises: the
/// result is bit for bit that of [`erfc_with`], and the flags are those that
/// CORE-MATH's `cr_erfc` raises under `fesetround` of the mode (read there
/// with `fetestexcept`), with underflow after rounding as the type
/// [`Status`] documents.
///
/// - A NaN argument gives a NaN: invalid for a signaling NaN (quiet bit
///   clear), silent for a quiet one. The zeros give 1 and the infinities 0
///   (+infinity) and 2 (-infinity), exactly, and raise nothing.
/// - Every other argument raises inexact: erfc(x) is transcendental for each
///   nonzero finite algebraic x (Lindemann-Weierstrass), so it is never a
///   double and the rounding is never exact, in any mode. This includes the
///   arguments whose value is within half a unit of 1, of 2 or of 0, which
///   the C rounds with one operation in the mode (it raises inexact there).
/// - Underflow, with inexact, where erfc(x) rounded to 53 bits with an
///   unbounded exponent range (tininess after rounding) is below 2^-1022.
///   erfc decreases, so that is every argument from a threshold on. MPFR
///   (3000 bits, `mpfr-erfc-underflow.c`) finds the threshold, in each of
///   rounding to nearest, upward and downward (toward zero is downward for a
///   positive value), at the same double, X = 0x1.a8b12fc6e4892p+4: erfc(X)
///   is 63 steps (2^-1075, the gap of the 53-bit grid just below 2^-1022)
///   below 2^-1022, the double before X gives 1636 steps above. So no mode
///   moves it. Beyond 0x1.b39dc41e48bfdp+4 the result is 0 or the least
///   subnormal, which is the same case.
/// - erfc never overflows and never divides by zero (0 < erfc < 2).
pub fn erfc_status<R: Rounding>(x: f64) -> (f64, Status) {
    (erfc_with::<R>(x), flags(x))
}

/// The flags of `erfc(x)`; the same in every mode.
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
    // The infinities give 0 and 2 exactly, the zeros 1.
    if aix == 0x7ff0_0000_0000_0000 || aix == 0 {
        return Status::NONE;
    }
    let mut status = Status::INEXACT;
    if (FIRST_TINY..0x8000_0000_0000_0000).contains(&ix) {
        status |= Status::UNDERFLOW;
    }
    status
}
