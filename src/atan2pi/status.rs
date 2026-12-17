//! The exception flags of `atan2pi`, computed from its own logic.
//!
//! The C raises them in the hardware status word as a side effect of the
//! arithmetic it runs; none of that can be read back from Rust (see
//! `crate::status`). Each flag is decided here from what the function knows,
//! and the oracle compares the result with the C's flags under `fesetround` of
//! each of the four modes, on every input of the rounding-mode comparison.

use super::atan2pi_in;
use crate::RoundingUnproven;
use crate::rounding::Rounding;
use crate::status::Status;

/// `atan2pi(y, x)` in the rounding mode `R` and the exception flags it
/// raises: the result is bit for bit that of [`atan2pi_with`](super::atan2pi_with),
/// and the flags are those that CORE-MATH's `cr_atan2pi` raises under
/// `fesetround` of the mode (read there with `fetestexcept`), with underflow
/// after rounding as the type [`Status`] documents; or the error
/// [`RoundingUnproven`] where the C cannot establish the rounding (it prints
/// a request to report the input and exits).
///
/// - A NaN argument gives a NaN: invalid for a signaling NaN (quiet bit
///   clear) in either argument, silent for a quiet one.
/// - The zeros and the infinities (`atan2pi(+-0, +-0)`, `atan2pi(+-y, +-0)`,
///   `atan2pi(+-0, x)`, `atan2pi(+-inf, +-inf)`, `atan2pi(+-inf, x)`,
///   `atan2pi(y, +-inf)`) and the arguments with |y| = |x| (+-1/4, +-3/4) give
///   exact results: no flag. They are IEEE 754-2019's atan2Pi values (9.2.1).
/// - Every other pair raises inexact: atan2(y, x)/pi is irrational when y/x is
///   rational (Niven's theorem) and it is not one of the exact results above.
/// - The result is tiny, and underflow is raised, when it is below 2^-1022
///   after rounding to 53 bits: a quotient |y/x| below about 2^-1021 pi (a
///   result of 0 or a subnormal). No overflow or division by zero.
pub fn atan2pi_status<R: Rounding>(y: f64, x: f64) -> Result<(f64, Status), RoundingUnproven> {
    let result = atan2pi_in::<R>(y, x).map_err(RoundingUnproven::new)?;
    Ok((result, flags(y, x, result)))
}

/// The flags of `atan2pi(y, x)` given its rounded result.
fn flags(y: f64, x: f64, result: f64) -> Status {
    const EXPONENT: u64 = 0x7ff0_0000_0000_0000;
    let (iy, ix) = (y.to_bits(), x.to_bits());
    let (ay, ax) = (iy & (!0u64 >> 1), ix & (!0u64 >> 1));
    if ay > EXPONENT || ax > EXPONENT {
        // A NaN: a signaling one (quiet bit clear) in either argument is invalid.
        let signaling = |bits: u64, abs: u64| abs > EXPONENT && bits & (1 << 51) == 0;
        return if signaling(iy, ay) || signaling(ix, ax) {
            Status::INVALID
        } else {
            Status::NONE
        };
    }
    // An infinity, a zero, or |y| = |x|: exact.
    if ay == EXPONENT || ax == EXPONENT || ay == 0 || ax == 0 || ay == ax {
        return Status::NONE;
    }
    let mut status = Status::INEXACT;
    // |result| < 2^-1022.
    if result.to_bits() & (!0u64 >> 1) < 0x0010_0000_0000_0000 {
        status |= Status::UNDERFLOW;
    }
    status
}
