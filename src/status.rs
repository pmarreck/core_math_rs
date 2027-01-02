//! The five exception flags of IEEE 754, as a value a function returns.
//!
//! CORE-MATH's C raises the flags in the hardware status word, which a caller
//! reads with `fetestexcept`. Rust cannot offer that: LLVM treats floating
//! point operations as free of side effects, so it folds, reorders and drops
//! them, and the hardware flags after Rust code say nothing reliable (and
//! WebAssembly has none). Here each function that reports flags computes them
//! from its own logic, and returns them with the result: inexact from the
//! rounding decision (or, for a function whose result is never exact, from
//! the argument), overflow and underflow from the thresholds and the rounded
//! result, invalid and division by zero from the special cases. The flags are
//! the same on every platform. The oracle checks them against CORE-MATH
//! in the same rounding mode and records known discrepancies separately.

use core::fmt;
use core::ops::{BitOr, BitOrAssign};

/// A set of IEEE 754's five exception flags: what an operation raised.
///
/// A [`Status`] is a plain value. Combine them with `|` to accumulate flags
/// across calls the way the sticky flags of a processor do, and ask with
/// [`contains`](Status::contains).
///
/// # Underflow
///
/// Underflow requires both inexactness and tininess after rounding.
/// To test for tininess, round to the destination precision as if the
/// exponent range were unbounded. Compare the magnitude of that result
/// with the format's smallest positive normal value.
///
/// | Format | Precision | Tiny when the magnitude is below |
/// | --- | --- | --- |
/// | binary16 | 11 bits | 2^-14 |
/// | binary32 | 24 bits | 2^-126 |
/// | binary64 | 53 bits | 2^-1022 |
///
/// Exact subnormal results never raise underflow. A value that rounds to
/// the least normal in the unbounded exponent range also escapes underflow,
/// even on hardware that detects tininess before rounding.
///
/// The stored value alone cannot tell you whether underflow occurred.
/// In binary64, both `2^-1022 - 2^-1075` and `2^-1022 - 2^-1076` round
/// to the smallest normal value in round-to-nearest mode. At 53 bits with
/// an unbounded exponent, only the first stays below `2^-1022`. Both
/// raise inexact, but only the first raises underflow.
///
/// A C interface can derive `errno` from the flags separately.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Status(u8);

impl Status {
    /// No flag raised.
    pub const NONE: Status = Status(0);
    /// Invalid operation: a signaling NaN argument, or an operation with no
    /// defined result.
    pub const INVALID: Status = Status(1);
    /// Division by zero: an exact infinite result from finite arguments.
    pub const DIVIDE_BY_ZERO: Status = Status(2);
    /// Overflow occurs when rounding with an unbounded exponent range
    /// gives a magnitude beyond the format's largest finite value.
    pub const OVERFLOW: Status = Status(4);
    /// Underflow: a tiny inexact result (see the type's documentation).
    pub const UNDERFLOW: Status = Status(8);
    /// Inexact: the result is not exactly the mathematical value.
    pub const INEXACT: Status = Status(16);

    /// Whether every flag of `other` is in this status (true for
    /// [`Status::NONE`]).
    pub const fn contains(self, other: Status) -> bool {
        self.0 & other.0 == other.0
    }

    /// Whether no flag is raised.
    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }
}

impl BitOr for Status {
    type Output = Status;

    fn bitor(self, other: Status) -> Status {
        Status(self.0 | other.0)
    }
}

impl BitOrAssign for Status {
    fn bitor_assign(&mut self, other: Status) {
        self.0 |= other.0;
    }
}

impl fmt::Debug for Status {
    /// `Status(NONE)`, or `Status(` the names of the flags set, joined by
    /// ` | `, `)`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        const NAMES: [(Status, &str); 5] = [
            (Status::INVALID, "INVALID"),
            (Status::DIVIDE_BY_ZERO, "DIVIDE_BY_ZERO"),
            (Status::OVERFLOW, "OVERFLOW"),
            (Status::UNDERFLOW, "UNDERFLOW"),
            (Status::INEXACT, "INEXACT"),
        ];
        f.write_str("Status(")?;
        if self.is_empty() {
            f.write_str("NONE")?;
        }
        let mut first = true;
        for (flag, name) in NAMES {
            if self.contains(flag) {
                if !first {
                    f.write_str(" | ")?;
                }
                f.write_str(name)?;
                first = false;
            }
        }
        f.write_str(")")
    }
}
