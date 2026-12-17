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
// Source map: `is_signaling` is pow.h lines 98-104; `pow_rounded` is cr_pow (pow.c lines 1507-1956, without `errno`, the exception flags `get_flag` and `set_flag`, and the `POW_ITERATION` switches, whose default 15 enables every phase). `last_phase_tod` is the end of cr_pow, lines 1957-1983, whose give-up (`printf` and `exit(1)`) returns the closest result as the error; `pow` and `try_pow` are the two public forms. The phases are in fast.rs (phase 1), ziv2.rs (phase 2, with exact_pow in exact.rs) and ziv3.rs (the last phase).

//! Correctly rounded `x^y` of two binary64 values.

mod convert;
mod dint;
mod dint_inverse_tables;
mod dint_log_tables;
mod dint_tables;
mod exact;
mod fast;
mod generic;
mod log_tables;
mod pow_h;
mod qint;
mod qint_inverse_1;
mod qint_inverse_2;
mod qint_log_inv_1;
mod qint_log_inv_1_1;
mod qint_log_inv_1_2;
mod qint_log_inv_2;
mod qint_log_inv_2_1;
mod qint_log_inv_2_2;
mod qint_log_inv_2_3;
mod qint_t1;
mod qint_t1_1;
mod qint_t1_2;
mod qint_t2;
mod qint_t2_1;
mod qint_t2_2;
mod qint_tables;
mod special;
mod status;
mod tables;
mod ziv2;
mod ziv3;

use crate::fma::fma;
use crate::nan::{DEFAULT_NAN, quieted, quieted_of_two};
use crate::rounding::{Nearest, Rounding, round_sum};
use crate::status::Status;
use crate::{RoundingUnproven, b};
use convert::{dint_tod, qint_tod};
use dint::{dint_fromd, mul_dint_21};
use exact::{exact_pow, is_exact};
use fast::{exp_1, log_1};
use pow_h::{is_int, qint_fromd, s_mul};
use qint::{Qint, mul_qint_41};
use status::Flags;
pub use status::{pow_status, pow_with};
use ziv2::{exp_2, log_2};
use ziv3::{exp_3, log_3};

// The sign of the result for an even and an odd integer y.
// BEGIN GENERATED CS from pow/pow.c cs (tools/tables)
const CS: [f64; 2] = [b(0x3ff0000000000000), b(0xbff0000000000000)];
// END GENERATED CS

// The error bounds of the first phase's rounding test: exp_1 gives a relative
// error of 2^-63.78597, the two sources add up to err[cancel].
// BEGIN GENERATED ERR from pow/pow.c err (tools/tables)
const ERR: [f64; 2] = [
    b(0x3bf2700000000000), // 2^-63.797 < 0x1.27p-64
    b(0x3c55700000000000), // 2^-57.579 < 0x1.57p-58
];
// END GENERATED ERR

/// `is_signaling` of CORE-MATH: for a NaN `x`, whether it is a signaling NaN.
fn is_signaling(x: f64) -> bool {
    (x.to_bits() & (1u64 << 51)) == 0
}

/// The correctly rounded `x^y` (`cr_pow` of CORE-MATH).
///
/// Where CORE-MATH cannot establish the rounding (no input of its worst-case
/// file at the pinned revision), this is the closest result its last phase
/// reached: the correctly rounded result or a double next to it.
/// [`try_pow`] reports such inputs.
pub fn pow(x: f64, y: f64) -> f64 {
    let (Ok(r) | Err(r)) = pow_rounded(x, y);
    r
}

/// The correctly rounded `x^y`, or [`RoundingUnproven`] with the closest
/// result the last phase reached where CORE-MATH cannot establish the
/// rounding (where its C prints a request to report the input and exits).
pub fn try_pow(x: f64, y: f64) -> Result<f64, RoundingUnproven> {
    pow_rounded(x, y).map_err(RoundingUnproven::new)
}

/// `cr_pow`: the result, or the closest result as the error where the C
/// gives up. Both public forms inline it, so neither pays for the other.
#[inline(always)]
fn pow_rounded(x: f64, y: f64) -> Result<f64, f64> {
    let mut x = x;
    let mut s = 1.0f64; // the sign of the result
    let x0 = x; // the original x

    let xu = x.to_bits();
    let yu = y.to_bits();

    if xu >= 0x7ff0000000000000 || yu >= 0x7ff0000000000000 {
        // x or y is negative, an infinity or a NaN.
        if x.is_nan() {
            // IEEE 754-2019: pow(x, +/-0) = 1 if x is not a signaling NaN.
            if y == 0.0 && !is_signaling(x) {
                return Ok(1.0);
            }

            // pow(sNaN, y) = qNaN: the C's x + x quiets the signaling NaN
            // (and its bits are the target's). Of two NaNs, a signaling one
            // before a quiet one, else x (nan.rs); the C's x + x keeps x.
            return Ok(quieted_of_two(x, y));
        }

        if y.is_nan() {
            // IEEE 754-2019: pow(1, y) = 1 for any y (even a quiet NaN).
            if x == 1.0 && !is_signaling(y) {
                return Ok(1.0);
            }

            // pow(x, sNaN) = qNaN.
            return Ok(quieted(y));
        }

        match xu {
            // x = +Inf
            0x7ff0000000000000 => {
                if y == 0.0 {
                    return Ok(1.0);
                }
                if y < 0.0 {
                    return Ok(0.0);
                }
                if y > 0.0 {
                    return Ok(f64::INFINITY);
                }
            }

            // x = -Inf
            0xfff0000000000000 => {
                // pow(-Inf, +Inf) = +Inf.
                if yu == 0x7ff0000000000000 {
                    return Ok(y);
                }

                // pow(-Inf, -Inf) = +0.
                if yu == 0xfff0000000000000 {
                    return Ok(0.0);
                }

                // y is an odd integer.
                if is_int(y) && !is_int(y * 0.5) {
                    // pow(-Inf, y) = -0 for y a negative odd integer.
                    if y < 0.0 {
                        return Ok(-0.0);
                    }
                    // pow(-Inf, y) = -Inf for y a positive odd integer.
                    return Ok(f64::NEG_INFINITY);
                }

                // pow(-Inf, y) = +0 for y < 0 not an odd integer.
                if y < 0.0 {
                    return Ok(0.0);
                }

                // pow(-Inf, y) = +Inf for y > 0 not an odd integer.
                if y > 0.0 {
                    return Ok(f64::INFINITY);
                }
            }
            _ => {}
        }

        match yu {
            // y = +Inf
            0x7ff0000000000000 => {
                if x == 0.0 {
                    return Ok(0.0);
                }

                if x == -1.0 || x == 1.0 {
                    return Ok(1.0);
                }

                if -1.0 < x && x < 1.0 {
                    return Ok(0.0);
                }

                if x < -1.0 || 1.0 < x {
                    return Ok(f64::INFINITY);
                }
            }

            // y = -Inf
            0xfff0000000000000 => {
                if x == 0.0 {
                    return Ok(f64::INFINITY);
                }

                if x == -1.0 || x == 1.0 {
                    return Ok(1.0);
                }

                if -1.0 < x && x < 1.0 {
                    return Ok(f64::INFINITY);
                }

                if x < -1.0 || 1.0 < x {
                    return Ok(0.0);
                }
            }
            _ => {}
        }
    }

    // Now x and y are finite or infinite as the previous tests left them.
    if x <= 0.0 {
        // pow(x, +/-0) is 1 if x is not a signaling NaN.
        if y == 0.0 {
            return Ok(1.0);
        }

        match xu {
            // x = +0.0
            0x0 => {
                // y is an odd integer.
                if is_int(y) && !is_int(y * 0.5) {
                    // y is a negative odd integer: the divide-by-zero exception.
                    if y < 0.0 {
                        return Ok(f64::INFINITY);
                    }

                    // y is a positive odd integer.
                    return Ok(0.0);
                }

                // y > 0 not an odd integer.
                if y > 0.0 {
                    return Ok(0.0);
                }

                // y < 0 not an odd integer: the divide-by-zero exception.
                return Ok(f64::INFINITY);
            }

            // x = -0.0
            0x8000000000000000 => {
                // y is an odd integer.
                if is_int(y) && !is_int(y * 0.5) {
                    // y is a negative odd integer.
                    if y < 0.0 {
                        return Ok(f64::NEG_INFINITY);
                    }

                    // y is a positive odd integer.
                    return Ok(-0.0);
                }

                // y > 0 not an odd integer.
                if y > 0.0 {
                    return Ok(0.0);
                }

                // y < 0 not an odd integer: the divide-by-zero exception.
                return Ok(f64::INFINITY);
            }
            _ => {}
        }

        // x < 0 (or NaN, which returned above): y must be an integer.
        if !is_int(y) {
            // The invalid exception.
            return Ok(DEFAULT_NAN);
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

    // Phase 1 (fast path), algorithm phase_1 of reference [5].
    // Approximate log(x).
    let (mut lh, mut ll, cancel) = log_1::<Nearest>(x);

    // Avoid a spurious underflow/overflow in y*log(x): require
    // 2^-969 <= |y| < 2^1014.
    let ey = (yu >> 52) & 0x7ff;
    if !(0x36..0x7f5).contains(&ey) {
        lh = f64::NAN;
        ll = f64::NAN;
    }

    // Approximate y * log(x).
    let (rh, rl) = s_mul::<Nearest>(y, lh, ll);

    // rh + rl approximates y log(x) with absolute error 2^-63.799 (2^-57.580
    // if x is in (1/sqrt(2), sqrt(2))). Compute exp(rh+rl), multiplied by s.
    let (res_h, res_l) = exp_1(rh, rl, s);

    // The error bounds: exp_1 gives a relative error of 2^-63.78597, the two
    // sources add up to err[cancel] (ERR, above).
    let res_min = res_h + fma(ERR[cancel], -res_h, res_l);
    let res_max = res_h + fma(ERR[cancel], res_h, res_l);

    if res_min == res_max {
        return Ok(res_max);
    }

    // Whether x^y is exact (it then needs the exact-case handling below). The
    // C computes it before the rounding test, to restore the inexact flag that
    // the port does not keep; computed there, it is a call on every pow.
    let exact = is_exact(x, y);

    // Here the rounding test failed: the exact cases y = 1, 2, 1/2 and 0 where
    // the fast path might not have been accurate enough.
    if y == 1.0 {
        return Ok(s * x);
    }

    if y == 2.0 {
        return Ok(x * x);
    }

    if y == 0.5 {
        return Ok(x.sqrt());
    }

    if y == 0.0 {
        return Ok(1.0);
    }

    // Phase 2: dint64_t arithmetic.
    let mut xd = dint_fromd(x);
    let yd = dint_fromd(y);

    xd.sgn = 0x0; // we compute the logarithm of |x|

    // log(|x|), then y*log(|x|).
    let mut r = log_2(&xd);
    r = mul_dint_21(&r, &yd);

    // exp(y*log(|x|)).
    r = exp_2(&r);

    // The rounding test of phase 2; first the subnormal and underflow cases.
    if r.ex < -1075 {
        return Ok(0.5 * (s * b(0x0000000000000001))); // 0.5 * (s * 0x1p-1074)
    }

    let rd = if r.ex < -1022 {
        // The result is in the subnormal range: the low bits of the 64-bit
        // limb are the rounding information.
        let ex = (-(1022 + r.ex)) as u64; // 1 <= ex <= 53
        let m = r.lo >> (10 + ex) | r.hi << (54 - ex);
        m.wrapping_add(14) > (2 * 14)
    } else {
        const ERR_BND_2: u64 = 28;
        let lo = r.lo >> 10 | r.hi << 54;
        lo.wrapping_add(ERR_BND_2) > (2 * ERR_BND_2)
    };

    r.sgn = u64::from(s == -1.0);

    if rd {
        return Ok(dint_tod::<Nearest, ()>(&r, exact, &mut ()));
    }

    // Phase 2, exact cases.
    if let Some(e) = exact_pow::<Nearest, ()>(x0, y, &r, exact, &mut ()) {
        return Ok(e);
    }

    // Phase 3: qint64_t arithmetic.
    let mut qx = qint_fromd(x);
    let qy = qint_fromd(y);

    qx.sgn = 0x0; // we compute the logarithm of |x|

    let mut qr = log_3(&qx);

    qr = mul_qint_41(&qr, &qy);

    // Overflow and underflow: exp(qr) is out of range.
    if qr.ex >= 10 {
        return Ok(if qr.sgn == 0 {
            b(0x7fe0000000000000) + b(0x7fe0000000000000) // 0x1p1023 + 0x1p1023
        } else {
            b(0x0000000000000001) * 0.5 // 0x1p-1074 * 0.5
        });
    }

    last_phase_tod::<Nearest, ()>(exp_3(&qr), &qr, s, &mut ())
}

/// The end of `cr_pow`: the rounding test of the last phase on `qz`, which
/// approximates |x|^y, and its conversion to a double of sign `s`; `qr` is
/// y*log|x|. Where the C cannot decide the rounding, prints the inputs with a
/// request to report them and exits, the error is the same conversion of
/// `qz`: the closest result.
fn last_phase_tod<R: Rounding, F: Flags>(
    mut qz: Qint,
    qr: &Qint,
    s: f64,
    flags: &mut F,
) -> Result<f64, f64> {
    // The rounding test of the last phase.
    const ERR_BND_3: u64 = 60;
    let r1 = qz.hh() << 54 | qz.hl() >> 10;
    let r2 = qz.hl() << 54 | qz.lh() >> 10;
    let r3 = qz.lh() << 54 | qz.ll() >> 10;
    let rd = !((r1 == 0 && r2 == 0 && r3 <= ERR_BND_3)
        || (!r1 == 0 && !r2 == 0 && r3.wrapping_add(2 * ERR_BND_3) <= ERR_BND_3));

    if rd {
        qz.sgn = u64::from(s == -1.0);
        qz.rl &= !0x3ffu128; // ll = ll & (~0ull << 10)
        return Ok(qint_tod::<R, F>(&qz, flags));
    }

    // The result is exact or extremely close to a midpoint: only x^y with y*log(x) tiny
    // (x^y rounds to 1 - or 1 + - to nearest) is left.
    if qr.ex < -56 {
        flags.raise(Status::INEXACT);
        let tiny = b(0x39b0000000000000); // 0x1p-100
        return Ok(round_sum::<R>(1.0, if qr.sgn == 0 { tiny } else { -tiny }));
    }

    // The C prints a request to report this worst case and calls exit(1).
    qz.sgn = u64::from(s == -1.0);
    qz.rl &= !0x3ffu128;
    Err(qint_tod::<R, F>(&qz, flags))
}

#[cfg(test)]
mod tests {
    use super::qint::q;
    use super::{Nearest, Rounding};
    use crate::rounding::{Downward, TowardZero, Upward};

    fn last_phase_tod(qz: super::Qint, qr: &super::Qint, s: f64) -> Result<f64, f64> {
        super::last_phase_tod::<Nearest, ()>(qz, qr, s, &mut ())
    }

    // A last-phase result of 1.5 (hh/2^63 with ex = 0) plus a few units of the
    // last limb: the bits after the 54th are zero up to the error bound, so
    // the rounding cannot be decided, and the C gives up.
    const UNDECIDED: (u64, u64, u64, u64) = (0xc000_0000_0000_0000, 0, 0, 5);
    // The same with a bit set in the third limb, beyond the error bound.
    const DECIDED: (u64, u64, u64, u64) = (0xc000_0000_0000_0000, 0, 1, 0);

    #[test]
    fn the_give_up_returns_the_closest_result() {
        let (hh, hl, lh, ll) = UNDECIDED;
        let qr = q(0x8000_0000_0000_0000, 0, 0, 0, 0, 0); // y*log|x| = 1
        assert_eq!(last_phase_tod(q(hh, hl, lh, ll, 0, 0), &qr, 1.0), Err(1.5));
        assert_eq!(
            last_phase_tod(q(hh, hl, lh, ll, 0, 0), &qr, -1.0),
            Err(-1.5)
        );
        assert_eq!(last_phase_tod(q(hh, hl, lh, ll, 3, 0), &qr, 1.0), Err(12.0));
    }

    /// `last_phase_tod` in each mode on one last-phase result.
    fn in_each_mode(
        limbs: (u64, u64, u64, u64),
        qr: &super::Qint,
        s: f64,
    ) -> [Result<f64, f64>; 4] {
        fn one<R: Rounding>(
            limbs: (u64, u64, u64, u64),
            qr: &super::Qint,
            s: f64,
        ) -> Result<f64, f64> {
            let (hh, hl, lh, ll) = limbs;
            super::last_phase_tod::<R, ()>(q(hh, hl, lh, ll, 0, 0), qr, s, &mut ())
        }
        [
            one::<Nearest>(limbs, qr, s),
            one::<Upward>(limbs, qr, s),
            one::<Downward>(limbs, qr, s),
            one::<TowardZero>(limbs, qr, s),
        ]
    }

    #[test]
    fn the_give_up_is_the_same_in_every_mode() {
        // The undecided last phase (its sticky bits are cleared before the
        // conversion): 1.5 exactly, in each mode, for either sign.
        let qr = q(0x8000_0000_0000_0000, 0, 0, 0, 0, 0);
        assert_eq!(in_each_mode(UNDECIDED, &qr, 1.0), [Err(1.5); 4]);
        assert_eq!(in_each_mode(UNDECIDED, &qr, -1.0), [Err(-1.5); 4]);
    }

    #[test]
    fn decided_results_are_rounded_in_each_mode() {
        // 1.5 plus a bit far below its last place: up moves a positive
        // result to the next double, down a negative one, and the modes that
        // go the other way, or to nearest, keep 1.5.
        let qr = q(0x8000_0000_0000_0000, 0, 0, 0, 0, 0);
        let next = f64::from_bits(1.5f64.to_bits() + 1);
        assert_eq!(
            in_each_mode(DECIDED, &qr, 1.0),
            [Ok(1.5), Ok(next), Ok(1.5), Ok(1.5)]
        );
        assert_eq!(
            in_each_mode(DECIDED, &qr, -1.0),
            [Ok(-1.5), Ok(-1.5), Ok(-next), Ok(-1.5)]
        );
        // y*log|x| below 2^-56: x^y rounds to 1 + 2^-100 or 1 - 2^-100 in
        // the mode.
        let tiny = q(0x8000_0000_0000_0000, 0, 0, 0, -60, 0);
        let above = f64::from_bits(1.0f64.to_bits() + 1);
        let below = f64::from_bits(1.0f64.to_bits() - 1);
        assert_eq!(
            in_each_mode(UNDECIDED, &tiny, 1.0),
            [Ok(1.0), Ok(above), Ok(1.0), Ok(1.0)]
        );
        let tiny_negative = q(0x8000_0000_0000_0000, 0, 0, 0, -60, 1);
        assert_eq!(
            in_each_mode(UNDECIDED, &tiny_negative, 1.0),
            [Ok(1.0), Ok(1.0), Ok(below), Ok(below)]
        );
    }

    #[test]
    fn decided_results_are_rounded() {
        let (hh, hl, lh, ll) = DECIDED;
        let qr = q(0x8000_0000_0000_0000, 0, 0, 0, 0, 0);
        assert_eq!(last_phase_tod(q(hh, hl, lh, ll, 0, 0), &qr, 1.0), Ok(1.5));
        assert_eq!(last_phase_tod(q(hh, hl, lh, ll, 0, 0), &qr, -1.0), Ok(-1.5));
        // y*log|x| below 2^-56: x^y rounds to 1 however undecided qz is.
        let (hh, hl, lh, ll) = UNDECIDED;
        let tiny = q(0x8000_0000_0000_0000, 0, 0, 0, -60, 0);
        assert_eq!(last_phase_tod(q(hh, hl, lh, ll, 0, 0), &tiny, 1.0), Ok(1.0));
    }
}
