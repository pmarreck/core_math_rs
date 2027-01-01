// Correctly-rounded square root function for binary16 value.
//
// Copyright (c) 2025 Maxence Ponsardin.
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
// ExNative translated this file into Rust from src/binary16/sqrt/sqrtf16.c of CORE-MATH at the revision pinned in flake.nix.
// Source map: sqrtf16_with follows cr_sqrtf16, widening x to float,
// computing sqrtf in the selected mode, then narrowing to binary16.
// The NaN bits follow crate::nan and status.rs computes the IEEE flags.

//! Correctly rounded square root of a binary16 value.

mod status;
pub use status::sqrtf16_status;

use crate::nan::{DEFAULT_NAN16, quieted16};
use crate::rounding::{Nearest, Rounding, RoundingMode, step32, to_f16};

/// Return the square root of `x`, rounded to nearest with ties to even.
pub fn sqrtf16(x: f16) -> f16 {
    sqrtf16_with::<Nearest>(x)
}

/// Return the square root of `x` in mode `R`. Both signs of zero and
/// positive infinity are unchanged. Negative nonzero inputs give the
/// default NaN. A NaN input keeps its sign and payload and is quieted.
#[inline]
pub fn sqrtf16_with<R: Rounding>(x: f16) -> f16 {
    let u = x.to_bits();
    if u & 0x7fff > 0x7c00 {
        return f16::from_bits(quieted16(u));
    }
    if u > 0x8000 {
        return f16::from_bits(DEFAULT_NAN16);
    }
    to_f16::<R>(sqrt32::<R>(x as f32))
}

/// Emulate the C's sqrtf, including the rounding before conversion to
/// binary16. The nearest root is one of the two adjacent candidates.
/// Squaring it in binary64 is exact (at most 48 significant bits). This
/// orders it against the true root, including equality at zero and +inf.
#[inline(always)]
fn sqrt32<R: Rounding>(x: f32) -> f32 {
    let y = x.sqrt();
    let square = f64::from(y) * f64::from(y);
    match R::MODE {
        RoundingMode::Nearest => y,
        RoundingMode::Upward => step32(y, square < f64::from(x), false),
        RoundingMode::Downward | RoundingMode::TowardZero => {
            step32(y, false, square > f64::from(x))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::sqrt32;
    use crate::{Downward, Nearest, TowardZero, Upward};

    /// The final half can hide a one-ulp error in the intermediate float.
    /// Check the adjacent floats and the exact square of their midpoint
    /// (at most 50 bits) for every positive finite binary16 argument.
    #[test]
    fn float_root_brackets_every_input() {
        for u in 1..0x7c00 {
            let x = f16::from_bits(u) as f32;
            let lo = sqrt32::<Downward>(x);
            let hi = sqrt32::<Upward>(x);
            assert_eq!(lo, sqrt32::<TowardZero>(x));
            let (l, h, v) = (f64::from(lo), f64::from(hi), f64::from(x));
            assert!(l * l <= v && h * h >= v, "x={u:04x}");
            if l == h {
                assert_eq!(l * l, v);
            } else {
                assert!(l * l < v && v < h * h);
                assert_eq!(lo.to_bits() + 1, hi.to_bits());
            }
            let mid = (l + h) * 0.5;
            let lower = v < mid * mid || (v == mid * mid && lo.to_bits() & 1 == 0);
            assert_eq!(sqrt32::<Nearest>(x), if lower { lo } else { hi });
        }
    }
}
