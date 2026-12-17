//! The exception flags of `sincos`, computed from its own logic.
//!
//! The C raises them in the hardware status word as a side effect of the
//! arithmetic it runs; none of that can be read back from Rust (see
//! `crate::status`). Each flag is decided here from what the function knows,
//! and the oracle compares the results with the C's flags under `fesetround`
//! of each of the four modes, on every input of the rounding-mode comparison.

use super::sincos_with;
use crate::rounding::Rounding;
use crate::status::Status;

/// `(sin(x), cos(x))` in the rounding mode `R` and the exception flags the
/// call raises: the results are bit for bit those of [`sincos_with`], and the
/// flags are the union of those of the sine and the cosine, which is what
/// `fetestexcept` reads after one call of CORE-MATH's `cr_sincos` under
/// `fesetround` of the mode, with underflow after rounding as the type
/// [`Status`] documents.
///
/// - A NaN argument gives two NaN: invalid for a signaling NaN (quiet bit
///   clear), silent for a quiet one. An infinity has no sine or cosine:
///   invalid, and two NaN. `sincos(+-0)` is `(+-0, 1)`, exact, and raises
///   nothing.
/// - Every other argument raises inexact: sin(x) and cos(x) are
///   transcendental for each nonzero finite x (Lindemann-Weierstrass), so
///   neither is a double and the rounding is never exact, in any mode.
/// - Underflow, with inexact, when the sine is below 2^-1022 in magnitude (a
///   subnormal): only a subnormal or the least normal's argument can have
///   such a sine, as it is `x` or the double next to it toward zero; see
///   [`sin_status`](crate::sin_status) for the least normal. The cosine is
///   never below 0.5 in magnitude for such an argument.
/// - sincos never overflows or divides by zero.
pub fn sincos_status<R: Rounding>(x: f64) -> ((f64, f64), Status) {
    let results = sincos_with::<R>(x);
    (results, flags(x, results.0))
}

/// The flags of `sincos(x)` given its rounded sine.
fn flags(x: f64, sine: f64) -> Status {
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
    if aix == 0x7ff0_0000_0000_0000 {
        return Status::INVALID;
    }
    if aix == 0 {
        return Status::NONE;
    }
    let mut status = Status::INEXACT;
    // |sine| < 2^-1022.
    if sine.to_bits() & (!0u64 >> 1) < 0x0010_0000_0000_0000 {
        status |= Status::UNDERFLOW;
    }
    status
}
