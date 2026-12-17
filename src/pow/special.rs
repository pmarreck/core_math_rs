// Correctly-rounded power function for two binary64 values.
//
// Copyright (c) 2022-2025 CERN and Inria
// Authors: Tom Hubrecht and Paul Zimmermann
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
// ExNative translated this file into Rust from src/binary64/pow/pow.c of CORE-MATH at the pinned revision 4531625f19bbc37c122cb3a6d3084c00db98a70a.
// Source map: `special_cases` is the first part of cr_pow (pow.c lines 1507-1698: the NaNs, the infinities, the zeros and the negative arguments, without `errno`), with the exception flags that part raises (`feraiseexcept`, and the invalid exception of the comparisons of a signaling NaN).

//! The special cases of `cr_pow`, in the generic form that records the
//! exception flags (`pow_in`). The round-to-nearest functions have their own
//! copy in mod.rs, which keeps their machine code; the digests of the tests
//! show that the two agree.

use super::pow_h::is_int;
use super::status::Flags;
use super::{CS, is_signaling};
use crate::b;
use crate::nan::{DEFAULT_NAN, quieted, quieted_of_two};
use crate::status::Status;

/// What the special cases leave to the rest of `cr_pow`.
pub(super) enum Special {
    /// The result.
    Done(f64),
    /// A finite nonzero `x`, replaced by its absolute value, and the sign of
    /// the result.
    Continue { x: f64, s: f64 },
}

/// The special cases of `cr_pow`: NaNs, infinities, zeros and negative `x`.
#[inline(always)]
pub(super) fn special_cases<F: Flags>(x: f64, y: f64, flags: &mut F) -> Special {
    let mut x = x;
    let mut s = 1.0f64; // the sign of the result

    let xu = x.to_bits();
    let yu = y.to_bits();

    if xu >= 0x7ff0000000000000 || yu >= 0x7ff0000000000000 {
        // x or y is negative, an infinity or a NaN.
        if x.is_nan() {
            // The C's comparison `y == 0.0` raises invalid for a signaling y.
            if F::ON && y.is_nan() && is_signaling(y) {
                flags.raise(Status::INVALID); // y a signaling NaN, x a NaN
            }
            // IEEE 754-2019: pow(x, +/-0) = 1 if x is not a signaling NaN.
            if y == 0.0 && !is_signaling(x) {
                return Special::Done(1.0);
            }

            // pow(sNaN, y) = qNaN: x + x quiets the signaling NaN (and raises
            // invalid). A quiet x gives no flag, whatever y is. Of two NaNs, a
            // signaling one before a quiet one, else x (nan.rs); the C's x + x
            // keeps x.
            if F::ON && is_signaling(x) {
                flags.raise(Status::INVALID); // x a signaling NaN
            }
            return Special::Done(quieted_of_two(x, y));
        }

        if y.is_nan() {
            // IEEE 754-2019: pow(1, y) = 1 for any y (even a quiet NaN).
            if x == 1.0 && !is_signaling(y) {
                return Special::Done(1.0);
            }

            // pow(x, sNaN) = qNaN.
            if F::ON && is_signaling(y) {
                flags.raise(Status::INVALID); // y a signaling NaN, x not
            }
            return Special::Done(quieted(y));
        }

        match xu {
            // x = +Inf
            0x7ff0000000000000 => {
                if y == 0.0 {
                    return Special::Done(1.0);
                }
                if y < 0.0 {
                    return Special::Done(0.0);
                }
                if y > 0.0 {
                    return Special::Done(f64::INFINITY);
                }
            }

            // x = -Inf
            0xfff0000000000000 => {
                // pow(-Inf, +Inf) = +Inf.
                if yu == 0x7ff0000000000000 {
                    return Special::Done(y);
                }

                // pow(-Inf, -Inf) = +0.
                if yu == 0xfff0000000000000 {
                    return Special::Done(0.0);
                }

                // y is an odd integer.
                if is_int(y) && !is_int(y * 0.5) {
                    // pow(-Inf, y) = -0 for y a negative odd integer.
                    if y < 0.0 {
                        return Special::Done(-0.0);
                    }
                    // pow(-Inf, y) = -Inf for y a positive odd integer.
                    return Special::Done(f64::NEG_INFINITY);
                }

                // pow(-Inf, y) = +0 for y < 0 not an odd integer.
                if y < 0.0 {
                    return Special::Done(0.0);
                }

                // pow(-Inf, y) = +Inf for y > 0 not an odd integer.
                if y > 0.0 {
                    return Special::Done(f64::INFINITY);
                }
            }
            _ => {}
        }

        match yu {
            // y = +Inf
            0x7ff0000000000000 => {
                if x == 0.0 {
                    return Special::Done(0.0);
                }

                if x == -1.0 || x == 1.0 {
                    return Special::Done(1.0);
                }

                if -1.0 < x && x < 1.0 {
                    return Special::Done(0.0);
                }

                if x < -1.0 || 1.0 < x {
                    return Special::Done(f64::INFINITY);
                }
            }

            // y = -Inf
            0xfff0000000000000 => {
                if x == 0.0 {
                    return Special::Done(f64::INFINITY);
                }

                if x == -1.0 || x == 1.0 {
                    return Special::Done(1.0);
                }

                if -1.0 < x && x < 1.0 {
                    return Special::Done(f64::INFINITY);
                }

                if x < -1.0 || 1.0 < x {
                    return Special::Done(0.0);
                }
            }
            _ => {}
        }
    }

    // Now x and y are finite or infinite as the previous tests left them.
    if x <= 0.0 {
        // pow(x, +/-0) is 1 if x is not a signaling NaN.
        if y == 0.0 {
            return Special::Done(1.0);
        }

        match xu {
            // x = +0.0
            0x0 => {
                // y is an odd integer.
                if is_int(y) && !is_int(y * 0.5) {
                    // y is a negative odd integer: the divide-by-zero exception.
                    if y < 0.0 {
                        if F::ON {
                            flags.raise(Status::DIVIDE_BY_ZERO); // x = +0, y a negative odd integer
                        }
                        return Special::Done(f64::INFINITY);
                    }

                    // y is a positive odd integer.
                    return Special::Done(0.0);
                }

                // y > 0 not an odd integer.
                if y > 0.0 {
                    return Special::Done(0.0);
                }

                // y < 0 not an odd integer: the divide-by-zero exception.
                if F::ON {
                    flags.raise(Status::DIVIDE_BY_ZERO); // x = +0, y < 0 not an odd integer
                }
                return Special::Done(f64::INFINITY);
            }

            // x = -0.0
            0x8000000000000000 => {
                // y is an odd integer.
                if is_int(y) && !is_int(y * 0.5) {
                    // y is a negative odd integer.
                    if y < 0.0 {
                        if F::ON {
                            flags.raise(Status::DIVIDE_BY_ZERO); // x = -0, y a negative odd integer
                        }
                        return Special::Done(f64::NEG_INFINITY);
                    }

                    // y is a positive odd integer.
                    return Special::Done(-0.0);
                }

                // y > 0 not an odd integer.
                if y > 0.0 {
                    return Special::Done(0.0);
                }

                // y < 0 not an odd integer: the divide-by-zero exception.
                if F::ON {
                    flags.raise(Status::DIVIDE_BY_ZERO); // x = -0, y < 0 not an odd integer
                }
                return Special::Done(f64::INFINITY);
            }
            _ => {}
        }

        // x < 0 (or NaN, which returned above): y must be an integer.
        if !is_int(y) {
            // The invalid exception.
            if F::ON {
                flags.raise(Status::INVALID); // x < 0, y not an integer
            }
            return Special::Done(DEFAULT_NAN);
        }

        // Set the sign to 1 for y even, to -1 for y odd.
        let y_parity = if y.abs() >= b(0x4340000000000000) {
            0
        } else {
            (y as i64 & 0x1) as usize
        };
        s = CS[y_parity];

        // Set x to |x| for the rest of the computation.
        x = -x;
    } // end of case x <= 0

    Special::Continue { x, s }
}
