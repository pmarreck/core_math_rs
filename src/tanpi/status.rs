//! The exception flags of `tanpi`, computed from its own logic.
//!
//! The C raises them in the hardware status word as a side effect of the
//! arithmetic it runs; none of that can be read back from Rust (see
//! `crate::status`). Each flag is decided here from what the function knows,
//! and the oracle compares the result with the C's flags under `fesetround` of
//! each of the four modes, on every input of the rounding-mode comparison.

use super::tanpi_with;
use crate::rounding::Rounding;
use crate::status::Status;

/// `tanpi(x)` in the rounding mode `R` and the exception flags it raises: the
/// result is bit for bit that of [`tanpi_with`], and the flags are those that
/// CORE-MATH's `cr_tanpi` raises under `fesetround` of the mode (read there
/// with `fetestexcept`), with underflow after rounding as the type
/// [`Status`] documents.
///
/// - A NaN argument gives a NaN: invalid for a signaling NaN (quiet bit
///   clear), silent for a quiet one. An infinity has no tangent: invalid, and
///   a NaN. The zeros give themselves, exactly.
/// - An integer gives a zero: exact, no flag. n + 1/2 gives an infinity from
///   finite arguments: division by zero, nothing else. n + 1/4 gives +-1:
///   exact, no flag. Every double of magnitude 2^52 and up is an integer
///   (and 2^50 and up a multiple of 1/4).
/// - Every other argument raises inexact: tan(pi x) is transcendental for
///   each rational x that is not a multiple of 1/4 (Lindemann-Weierstrass and
///   Niven's theorem), so it is never a double.
/// - Underflow, with inexact, when the result is below 2^-1022 in magnitude:
///   only a tiny argument has such a result. The exact value is just above
///   pi |x|, and no result rounds to exactly 2^-1022 from below, so the test
///   on the result is the test of tininess after rounding.
/// - tanpi never overflows: its largest finite results are next to the
///   half-integers, about 1 / (pi 2^-53).
pub fn tanpi_status<R: Rounding>(x: f64) -> (f64, Status) {
    let result = tanpi_with::<R>(x);
    (result, flags(x, result))
}

/// The flags of `tanpi(x)` given its rounded result.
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
    if aix == 0x7ff0_0000_0000_0000 {
        return Status::INVALID;
    }
    if aix == 0 || is_multiple_of(aix, Exact::Integer) {
        return Status::NONE;
    }
    if is_multiple_of(aix, Exact::OddHalf) {
        // An odd multiple of 1/2: an infinity.
        return Status::DIVIDE_BY_ZERO;
    }
    if is_multiple_of(aix, Exact::OddQuarter) {
        // An odd multiple of 1/4: +-1.
        return Status::NONE;
    }
    let mut status = Status::INEXACT;
    // |result| < 2^-1022.
    if result.to_bits() & (!0u64 >> 1) < 0x0010_0000_0000_0000 {
        status |= Status::UNDERFLOW;
    }
    status
}

/// The arguments whose tangent is exact.
#[derive(Clone, Copy)]
enum Exact {
    /// An integer: the tangent is a zero.
    Integer,
    /// An odd multiple of 1/2: the tangent is an infinity.
    OddHalf,
    /// An odd multiple of 1/4: the tangent is +-1.
    OddQuarter,
}

/// Whether the finite |x| with the bits `aix` is of the given kind.
fn is_multiple_of(aix: u64, kind: Exact) -> bool {
    let e = (aix >> 52) as i32;
    let m = (aix & ((1 << 52) - 1)) | (1 << 52);
    // |x| = m 2^(e - 1075): a multiple of 2^w exactly when the bits of m
    // below the weight 2^w are zero.
    let multiple_of = |w: i32| -> bool {
        let n = w - (e - 1075);
        if n <= 0 {
            true
        } else if n >= 64 {
            false
        } else {
            m & ((1u64 << n) - 1) == 0
        }
    };
    match kind {
        Exact::Integer => multiple_of(0),
        Exact::OddHalf => multiple_of(-1) && !multiple_of(0),
        Exact::OddQuarter => multiple_of(-2) && !multiple_of(-1),
    }
}
