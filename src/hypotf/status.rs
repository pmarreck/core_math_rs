//! The exception flags of `hypotf`, computed from its own logic.
//!
//! The C raises them in the hardware status word as a side effect of the
//! arithmetic it runs; none of that can be read back from Rust (see
//! `crate::status`). Each flag is decided here from what the function knows,
//! and the oracle compares the result with the C's flags under `fesetround` of
//! each of the four modes, on every input of the rounding-mode comparison.

use super::hypotf_with;
use crate::rounding::{Rounding, RoundingMode};
use crate::status::Status;
use std::cmp::Ordering;

/// `hypotf(x, y)` in the rounding mode `R` and the exception flags it raises:
/// the result is bit for bit that of [`hypotf_with`], and the flags are those
/// that CORE-MATH's `cr_hypotf` raises under `fesetround` of the mode (read
/// there with `fetestexcept`), with underflow after rounding as the type
/// [`Status`] documents (for binary32: below 2^-126).
///
/// - A signaling NaN argument (quiet bit clear) is invalid, beside an
///   infinity too, and gives a NaN. A quiet NaN argument gives a NaN
///   silently, unless the other is an infinity, whose result is `+inf`.
/// - A result that is a float is exact and raises nothing: a zero argument
///   (the result is the absolute value of the other), an infinity, and the
///   Pythagorean pairs whose hypotenuse has at most 24 bits. Every other finite
///   pair has an irrational hypotenuse or one that needs more bits, so the
///   call is inexact in every mode.
/// - Overflow, with inexact, when the result rounded with an unbounded
///   exponent range exceeds the largest float: the hypotenuse is at least
///   `0x1.ffffffp+127` to nearest, above the largest float upward, and at
///   least 2^128 downward and toward zero.
/// - Underflow, with inexact, when that rounded result is below 2^-126: below
///   `0x1.ffffffp-127` to nearest, `0x1.fffffep-127` upward and 2^-126
///   downward and toward zero (the least float below 2^-126 is
///   `0x1.fffffcp-127`, the rounding grid there has a spacing of 2^-150).
pub fn hypotf_status<R: Rounding>(x: f32, y: f32) -> (f32, Status) {
    let result = hypotf_with::<R>(x, y);
    (result, flags::<R>(x, y, result))
}

/// 2^-126 minus half a float: the least value that rounds to 2^-126 or above
/// to nearest.
const TINY_NEAREST: f64 = f64::from_bits(0x380f_ffff_f000_0000);
/// 2^-126 minus a float: the least value that rounds to 2^-126 or above upward.
const TINY_UPWARD: f64 = f64::from_bits(0x380f_ffff_e000_0000);
/// 2^-126.
const LEAST_NORMAL: f64 = f64::from_bits(0x3810_0000_0000_0000);
/// 2^128 minus half a float: the least value that overflows to nearest.
const HUGE_NEAREST: f64 = f64::from_bits(0x47ef_ffff_f000_0000);
/// The largest float.
const LARGEST: f64 = f64::from_bits(0x47ef_ffff_e000_0000);
/// 2^128.
const TWO_128: f64 = f64::from_bits(0x47f0_0000_0000_0000);

/// The order of `s + e` against the double `bound`, for `s` the nearest double
/// to the exact sum and `e` its (exact) error: `s` and `bound` differ by at
/// least a unit in the last place of the smaller, which `e` cannot reach.
fn compare(s: f64, e: f64, bound: f64) -> Ordering {
    s.partial_cmp(&bound)
        .filter(|order| order.is_ne())
        .unwrap_or_else(|| e.partial_cmp(&0.0).unwrap())
}

/// The flags of `hypotf(x, y)` given its rounded result.
fn flags<R: Rounding>(x: f32, y: f32, result: f32) -> Status {
    let (ax, ay) = (x.abs(), y.abs());
    let (tx, ty) = (ax.to_bits(), ay.to_bits());
    let signaling = |bits: u32| bits > 0x7f80_0000 && bits & (1 << 22) == 0;
    if signaling(tx) || signaling(ty) {
        return Status::INVALID;
    }
    if tx >= 0x7f80_0000 || ty >= 0x7f80_0000 {
        // An infinity (+inf, beside a quiet NaN too) or a quiet NaN.
        return Status::NONE;
    }
    // x^2 + y^2 exactly as s + e (the squares are exact doubles, and TwoSum is
    // exact for them: no intermediate overflows).
    let (x2, y2) = (f64::from(ax) * f64::from(ax), f64::from(ay) * f64::from(ay));
    let s = x2 + y2;
    let z = s - x2;
    let e = (x2 - (s - z)) + (y2 - z);
    let versus = |bound: f64| compare(s, e, bound * bound);
    // The result is a float whose square is x^2 + y^2.
    if result.is_finite() && versus(f64::from(result)) == Ordering::Equal {
        return Status::NONE;
    }
    let mut status = Status::INEXACT;
    let (tiny_bound, huge) = match R::MODE {
        RoundingMode::Nearest => (TINY_NEAREST, versus(HUGE_NEAREST).is_ge()),
        RoundingMode::Upward => (TINY_UPWARD, versus(LARGEST).is_gt()),
        RoundingMode::Downward | RoundingMode::TowardZero => {
            (LEAST_NORMAL, versus(TWO_128).is_ge())
        }
    };
    if huge {
        status |= Status::OVERFLOW;
    }
    if versus(tiny_bound).is_lt() {
        status |= Status::UNDERFLOW;
    }
    status
}
