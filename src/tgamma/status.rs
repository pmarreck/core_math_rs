// Correctly-rounded true gamma function for binary64 value.
//
// Copyright (c) 2024 Alexei Sibidanov <sibid@uvic.ca>.
//
// This file is part of the CORE-MATH project
// (https://core-math.gitlabpages.inria.fr/).
//
// Permission is hereby granted, free of charge, to any person obtaining a copy
// of this software and associated documentation files (the "Software"), to deal
// in the Software without restriction, including without limitation the rights
// to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
// copies of the Software, and to permit persons to whom the Software is
// furnished to do so, subject to the following conditions:
//
// The above copyright notice and this permission notice shall be included in all
// copies or substantial portions of the Software.
//
// THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
// IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
// FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
// AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
// LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
// OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
// SOFTWARE.
//
// ExNative translated this file into Rust from src/binary64/tgamma/tgamma.c of CORE-MATH at the revision pinned in flake.nix.
// Source map: the flags the C raises in `cr_tgamma` (lines 631-856) and its accurate path (`raise_underflow`, lines 290-303), decided from the argument and the result.

//! The exception flags of `tgamma`, computed from its own logic.
//!
//! The C raises them in the hardware status word as a side effect of the
//! arithmetic it runs; none of that can be read back from Rust (see
//! `crate::status`). Each flag is decided here from what the function knows,
//! and the oracle compares the result with the C's flags under `fesetround` of
//! each of the four modes, on every input of the rounding-mode comparison.

use super::tgamma_with;
use crate::b;
use crate::rounding::{Rounding, RoundingMode};
use crate::status::Status;

/// The least positive normal double, 2^-1022.
const LEAST_NORMAL: f64 = f64::MIN_POSITIVE;

/// The overflow threshold of the C: `tgamma(x)` is out of range from here on.
const OVERFLOW_FROM: f64 = b(0x406573fae561f648);

/// `tgamma(x)` in the rounding mode `R` and the exception flags it raises: the
/// result is bit for bit that of [`tgamma_with`], and the flags are those that
/// CORE-MATH's `cr_tgamma` raises under `fesetround` of the mode (read there
/// with `fetestexcept`).
///
/// - A NaN argument gives a NaN: invalid for a signaling NaN (quiet bit
///   clear), silent for a quiet one. `tgamma(+inf)` is +inf, exact.
/// - `tgamma(+-0)` is `+-inf`, an exact infinite result of a finite operand:
///   division by zero.
/// - A negative integer (and -inf, an integer for `floor`) has no gamma function: invalid.
/// - A positive integer `n` gives `(n - 1)!`, a double (exact: no flag) up to
///   `n = 23`, and inexact above.
/// - For 0 < |x| < 2^-1024 (and for -2^-1024) the result `1/x - gamma(1)` is
///   beyond the largest double in every mode: overflow, with inexact. For
///   +2^-1024 it is just below 2^1024, which is an overflow only where the
///   mode rounds that up to infinity (nearest and upward).
/// - From `x` of 0x1.573fae561f648p+7 (about 171.62) the result overflows, in
///   every mode (the C's `0x1.fp1023 + 0x1.fp1023`).
/// - For a negative non-integer the result is subnormal or zero (underflow,
///   with inexact) from about -170.6 down; every other result of a
///   non-integer is inexact, since the gamma function of a non-integer is
///   never a double there.
pub fn tgamma_status<R: Rounding>(x: f64) -> (f64, Status) {
    let result = tgamma_with::<R>(x);
    (result, flags::<R>(x, result))
}

/// The flags of `tgamma(x)`, whose result in the mode is `result`.
fn flags<R: Rounding>(x: f64, result: f64) -> Status {
    let bits = x.to_bits();
    let magnitude = bits & (!0u64 >> 1);
    if magnitude > 0x7ff0_0000_0000_0000 {
        // NaN: a signaling one (quiet bit clear) is invalid.
        return if bits & (1 << 51) == 0 {
            Status::INVALID
        } else {
            Status::NONE
        };
    }
    if bits == 0x7ff0_0000_0000_0000 {
        return Status::NONE;
    }
    if magnitude == 0 {
        return Status::DIVIDE_BY_ZERO;
    }
    // |x| < 2^-1024, or x = -2^-1024: 1/x overflows in every mode.
    if magnitude < 0x0004_0000_0000_0000 || bits == 0x8004_0000_0000_0000 {
        return Status::OVERFLOW | Status::INEXACT;
    }
    if bits == 0x0004_0000_0000_0000 {
        // 2^1024 - 0.577: rounded up, an overflow; rounded down, DBL_MAX.
        return if matches!(R::MODE, RoundingMode::Nearest | RoundingMode::Upward) {
            Status::OVERFLOW | Status::INEXACT
        } else {
            Status::INEXACT
        };
    }
    if x >= OVERFLOW_FROM {
        return Status::OVERFLOW | Status::INEXACT;
    }
    if x == x.floor() {
        if x < 0.0 {
            return Status::INVALID;
        }
        // (x - 1)! is a double (its odd part has at most 53 bits) up to 22!.
        return if x <= 23.0 {
            Status::NONE
        } else {
            Status::INEXACT
        };
    }
    if x < 0.0 && result.abs() < LEAST_NORMAL {
        return Status::UNDERFLOW | Status::INEXACT;
    }
    Status::INEXACT
}
