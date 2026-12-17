//! The exception flags of `acos`, computed from its own logic.
//!
//! The C raises them in the hardware status word as a side effect of the
//! arithmetic it runs; none of that can be read back from Rust (see
//! `crate::status`). Each flag is decided here from what the function knows,
//! and the oracle compares the result with the C's flags under `fesetround` of
//! each of the four modes, on every input of the rounding-mode comparison.

use super::acos_with;
use crate::rounding::Rounding;
use crate::status::Status;

/// 1.0 as bits: a larger magnitude (up to the infinities) is outside the
/// domain.
const ONE: u64 = 0x3ff0_0000_0000_0000;

/// `acos(x)` in the rounding mode `R` and the exception flags it raises: the
/// result is bit for bit that of [`acos_with`], and the flags are those that
/// CORE-MATH's `cr_acos` raises under `fesetround` of the mode (read there
/// with `fetestexcept`).
///
/// - A NaN argument gives a NaN: invalid for a signaling NaN (quiet bit
///   clear), silent for a quiet one.
/// - An argument beyond 1 in magnitude, an infinity included, is outside the
///   domain: invalid, and a NaN.
/// - `acos(1)` is +0, exact: no flag.
/// - Every other argument raises inexact: acos(x) is transcendental for each
///   algebraic x in the domain other than 1 (Lindemann-Weierstrass; acos(0)
///   and acos(-1) are pi/2 and pi, which are not doubles), so it is never a
///   double, in any mode. That includes the zeros and the subnormal arguments
///   (acos(x) is pi/2 minus a tiny number there).
/// - acos never raises underflow (|acos(x)| is at least acos(1 - 2^-53),
///   about 1.5e-8, away from the subnormal range), never overflows (|acos(x)|
///   <= pi) and never divides by zero.
pub fn acos_status<R: Rounding>(x: f64) -> (f64, Status) {
    (acos_with::<R>(x), flags(x))
}

/// The flags of `acos(x)`.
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
    if aix > ONE {
        return Status::INVALID;
    }
    if ix == ONE {
        return Status::NONE;
    }
    Status::INEXACT
}
