// Correctly-rounded natural logarithm of the gamma function for binary64 value.
//
// Copyright (c) 2025 Alexei Sibidanov <sibid@uvic.ca>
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
// ExNative translated this file into Rust from src/binary64/lgamma/lgamma.c of CORE-MATH at the revision pinned in flake.nix.
// Source map: the flags the C raises in `cr_lgamma` (lines 758-1030) and its accurate path, decided from the argument.

//! The exception flags of `lgamma`, computed from its own logic.
//!
//! The C raises them in the hardware status word as a side effect of the
//! arithmetic it runs; none of that can be read back from Rust (see
//! `crate::status`). Each flag is decided here from what the function knows,
//! and the oracle compares the result with the C's flags under `fesetround` of
//! each of the four modes, on every input of the rounding-mode comparison.

use super::lgamma_with;
use crate::rounding::Rounding;
use crate::status::Status;

/// `lgamma(x)` in the rounding mode `R` and the exception flags it raises: the
/// result is bit for bit that of [`lgamma_with`], and the flags are those that
/// CORE-MATH's `cr_lgamma` raises under `fesetround` of the mode (read there
/// with `fetestexcept`).
///
/// - A NaN argument gives a NaN: invalid for a signaling NaN (quiet bit
///   clear), silent for a quiet one. `lgamma(+-inf)` is +inf, exact.
/// - `lgamma(1)` and `lgamma(2)` are +0, exact: no flag.
/// - `lgamma(+-0)` and the logarithm of the gamma function at a negative
///   integer are +inf, an exact infinite result of a finite operand:
///   division by zero.
/// - For the arguments from 2^1014.5 (about 2.5e305) up, `x ln x` exceeds the
///   largest double: overflow, with inexact, in every mode (the C's
///   `0x1.fp1023 * 0x1.fp1023`), except at the two arguments just below where
///   the C returns a finite value (inexact).
/// - Every other argument has an irrational result: inexact, in any mode. It
///   is never tiny (the least magnitude at a double is about 1e-16, near the
///   roots of lgamma), so there is no underflow.
pub fn lgamma_status<R: Rounding>(x: f64) -> (f64, Status) {
    (lgamma_with::<R>(x), flags(x))
}

/// The flags of `lgamma(x)`.
fn flags(x: f64) -> Status {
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
    if magnitude == 0x7ff0_0000_0000_0000 || x == 1.0 || x == 2.0 {
        return Status::NONE;
    }
    if x == x.floor() && x <= 0.0 {
        // zero and the negative integers (the huge negative arguments are integers)
        return Status::DIVIDE_BY_ZERO;
    }
    if bits >= 0x7f57_54d9_278b_51a8 && bits >> 63 == 0 {
        return Status::OVERFLOW | Status::INEXACT;
    }
    Status::INEXACT
}
