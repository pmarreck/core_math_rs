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
// Source map: `pow_in` is cr_pow (pow.c lines 1507-1956, without `errno` and the `POW_ITERATION` switches) for the rounding mode `R` and a recorder of the exception flags `F`; its special cases are in special.rs and its last phase in mod.rs. Rounding modes: the operations of the C that depend on the hardware mode are the helpers of src/rounding.rs, and the fast path's own arithmetic stays in round-to-nearest (see `directed_test` in status.rs). Exception flags: `flags` records what the C raises (`feraiseexcept`, and the hardware flags of its operations).

//! `cr_pow` for every rounding mode, with the exception flags: the body of
//! `pow_with` and `pow_status`. `pow` and `try_pow` have their own copy in
//! mod.rs, which keeps their machine code.

use super::convert::dint_tod;
use super::dint::{dint_fromd, mul_dint_21};
use super::exact::{exact_pow, is_exact};
use super::fast::{Range, exp_1, exp_1_unscaled, log_1, range};
use super::pow_h::{qint_fromd, s_mul};
use super::qint::mul_qint_41;
use super::special::{Special, special_cases};
use super::status::Flags;
use super::status::{directed_test, fast_path_flags};
use super::ziv2::{exp_2, log_2};
use super::ziv3::{exp_3, log_3};
use super::{ERR, last_phase_tod};
use crate::b;
use crate::fma::fma;
use crate::rounding::{Nearest, Rounding, RoundingMode, overflow, sqrt, square, underflow};
use crate::status::Status;

/// `cr_pow` in the rounding mode `R`: the result, or the closest result as
/// the error where the C gives up, with the exception flags recorded in
/// `flags`.
#[inline(always)]
pub(super) fn pow_in<R: Rounding, F: Flags>(x: f64, y: f64, flags: &mut F) -> Result<f64, f64> {
    let x0 = x; // the original x
    let yu = y.to_bits();
    let (x, s) = match special_cases(x, y, flags) {
        Special::Done(result) => return Ok(result),
        Special::Continue { x, s } => (x, s),
    };

    // Phase 1 (fast path), algorithm phase_1 of reference [5].
    // Approximate log(x).
    let (mut lh, mut ll, cancel) = log_1::<Nearest>(x);

    // Avoid a spurious underflow/overflow in y*log(x): require
    // 2^-969 <= |y| < 2^1014.
    let ey = (yu >> 52) & 0x7ff;
    let y_in_range = (0x36..0x7f5).contains(&ey);
    if !y_in_range {
        lh = f64::NAN;
        ll = f64::NAN;
    }

    // Approximate y * log(x).
    let (rh, rl) = s_mul::<Nearest>(y, lh, ll);

    // rh + rl approximates y log(x) with absolute error 2^-63.799 (2^-57.580
    // if x is in (1/sqrt(2), sqrt(2))). Compute exp(rh+rl), multiplied by s.
    if R::MODE == RoundingMode::Nearest {
        let (res_h, res_l) = exp_1(rh, rl, s);
        let res_min = res_h + fma(ERR[cancel], -res_h, res_l);
        let res_max = res_h + fma(ERR[cancel], res_h, res_l);

        if res_min == res_max {
            // The result is settled. Where x^y might be exact (`is_exact`) the
            // flags need the exact-case handling below, which decides whether
            // it is; the result is the same.
            let settled = !F::ON || !is_exact(x, y); // nearest
            if settled {
                if F::ON {
                    flags.raise(fast_path_flags(rh));
                }
                return Ok(res_max);
            }
        }
    } else {
        // In a directed mode the same test in that mode, by `directed_test`.
        match range(rh) {
            Range::Overflow => {
                // The sums of the C overflow: eh = el = +-DBL_MAX.
                if F::ON {
                    flags.raise(fast_path_flags(rh));
                }
                return Ok(overflow::<R>(s < 0.0));
            }
            Range::Underflow => {
                if F::ON {
                    flags.raise(fast_path_flags(rh));
                }
                return Ok(underflow::<R>(s < 0.0));
            }
            Range::Deferred => {}
            Range::Normal => {
                let (eh, el, d) = exp_1_unscaled::<Nearest>(rh, rl);
                if let Some(r) = directed_test::<R>(eh, el, ERR[cancel], s < 0.0) {
                    // An exact result never passes the test in a directed mode
                    // (the interval around it straddles the double), so the
                    // result is not exact, unlike in round-to-nearest above.
                    if F::ON {
                        flags.raise(fast_path_flags(rh));
                    }
                    return Ok(r * d);
                }
            }
        }
    }

    // Whether x^y might be exact (it then needs the exact-case handling
    // below).
    let exact = is_exact(x, y);

    // Here the rounding test failed: the exact cases y = 1, 2, 1/2 and 0 where
    // the fast path might not have been accurate enough.
    if y == 1.0 {
        return Ok(s * x);
    }

    if y == 2.0 {
        if R::MODE == RoundingMode::Nearest && !F::ON {
            return Ok(x * x);
        }
        let (z, status) = square::<R>(x);
        if F::ON {
            flags.raise(status);
        }
        return Ok(z);
    }

    if y == 0.5 {
        if R::MODE == RoundingMode::Nearest && !F::ON {
            return Ok(x.sqrt());
        }
        let (z, status) = sqrt::<R>(x);
        if F::ON {
            flags.raise(status);
        }
        return Ok(z);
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
        if F::ON {
            flags.raise(Status::UNDERFLOW | Status::INEXACT);
        }
        return Ok(if R::MODE == RoundingMode::Nearest {
            0.5 * (s * b(0x0000000000000001)) // 0.5 * (s * 0x1p-1074)
        } else {
            underflow::<R>(s < 0.0)
        });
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
        return Ok(dint_tod::<R, F>(&r, exact, flags));
    }

    // Phase 2, exact cases.
    if let Some(e) = exact_pow::<R, F>(x0, y, &r, exact, flags) {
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
        if F::ON {
            flags.raise(if qr.sgn == 0 {
                Status::OVERFLOW | Status::INEXACT
            } else {
                Status::UNDERFLOW | Status::INEXACT
            });
        }
        // The C's results here lose the sign of x^y (`0x1p1023 + 0x1p1023`
        // and `0x1p-1074 * 0.5`); a negative x^y has its own. Both cases are
        // out of reach in practice: the first phase settles a result that far
        // out of range, and a negative one is an odd integer power.
        return Ok(if qr.sgn == 0 {
            overflow::<R>(s < 0.0)
        } else {
            underflow::<R>(s < 0.0)
        });
    }

    last_phase_tod::<R, F>(exp_3(&qr), &qr, s, flags)
}

#[cfg(test)]
mod tests {
    use super::pow_in;
    use crate::rounding::Nearest;

    /// The generic body in round-to-nearest, with or without flags, is the
    /// plain `pow` (which has its own copy of the body, to keep its machine
    /// code), results and give-ups alike, on the special values and on
    /// pairs of every kind.
    #[test]
    fn the_generic_body_in_nearest_is_the_plain_pow() {
        let specials = [
            0.0,
            -0.0,
            1.0,
            -1.0,
            0.5,
            -0.5,
            2.0,
            -2.0,
            3.0,
            34.0,
            1e300,
            -1e300,
            5e-324,
            -5e-324,
            f64::MAX,
            f64::MIN_POSITIVE,
            f64::INFINITY,
            f64::NEG_INFINITY,
            f64::NAN,
            f64::from_bits(0x7ff0_0000_0000_0001),
            0.1,
            1.0 + f64::EPSILON,
            1.0 - f64::EPSILON / 2.0,
        ];
        let mut pairs: Vec<(f64, f64)> = Vec::new();
        for &x in &specials {
            for &y in &specials {
                pairs.push((x, y));
            }
        }
        let mut state = 0x0123_4567_89ab_cdefu64;
        let mut next = move || {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            state ^ (state >> 29)
        };
        for _ in 0..60_000 {
            let x = f64::from_bits(next());
            let y = f64::from_bits(next());
            pairs.push((x, y));
            // Moderate exponents, so that most results are finite.
            let m = |bits: u64, exponent: u64| {
                f64::from_bits(bits & ((1 << 63) | ((1 << 52) - 1)) | (exponent << 52))
            };
            pairs.push((
                m(next(), 0x380 + next() % 0x100),
                m(next(), 0x3e0 + next() % 0x40),
            ));
        }
        for (x, y) in pairs {
            let plain = crate::pow::pow_rounded(x, y);
            let general = pow_in::<Nearest, ()>(x, y, &mut ());
            let mut flags = crate::Status::NONE;
            let with_flags = pow_in::<Nearest, crate::Status>(x, y, &mut flags);
            for answer in [general, with_flags] {
                match (plain, answer) {
                    (Ok(a), Ok(b)) | (Err(a), Err(b)) => {
                        assert!(
                            a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan()),
                            "pow({x:e}, {y:e}) is {a:e}, not {b:e}"
                        )
                    }
                    _ => panic!("pow({x:e}, {y:e}): {plain:?} and {answer:?}"),
                }
            }
        }
    }
}

#[cfg(test)]
mod debug_checks {
    use crate::rounding::{Downward, Nearest, TowardZero, Upward};

    /// The helpers of `src/rounding.rs` assert their preconditions in a debug
    /// build (a product of at least 2^-969, say): no argument may break them,
    /// whatever the mode and whether the flags are recorded or not.
    #[test]
    fn no_pair_breaks_a_precondition_of_a_helper() {
        let mut state = 0xfeed_beef_1234_5678u64;
        let mut next = move || {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            state ^ (state >> 29)
        };
        let mut pairs = vec![
            (5e-324, 2.0),
            (5e-324, 1e300),
            (1.0 + f64::EPSILON, 5e-324),
            (1.0 - f64::EPSILON / 2.0, 1e300),
            (f64::MAX, f64::MAX),
            (2.0, -1074.5),
            (f64::from_bits(0x416f_ffff_ffff_fffe), -39.0),
            (3.0, 34.0),
        ];
        for _ in 0..40_000 {
            let x = f64::from_bits(next());
            let y = f64::from_bits(next());
            pairs.push((x, y));
            let near = |bits: u64, exponent: u64| {
                f64::from_bits(bits & ((1 << 63) | ((1 << 52) - 1)) | (exponent << 52))
            };
            pairs.push((
                near(next(), 0x380 + next() % 0x100),
                near(next(), 0x3e0 + next() % 0x40),
            ));
            // Powers of two and near them, with short exponents.
            pairs.push((
                f64::from_bits(((next() % 0x7fe) + 1) << 52 | (next() % 4)),
                f64::from_bits(0x3fe0_0000_0000_0000 + ((next() % 0x40) << 46)),
            ));
        }
        for (x, y) in pairs {
            let _ = crate::pow_status::<Nearest>(x, y);
            let _ = crate::pow_status::<Upward>(x, y);
            let _ = crate::pow_status::<Downward>(x, y);
            let _ = crate::pow_status::<TowardZero>(x, y);
            let _ = crate::pow_with::<Upward>(x, y);
            let _ = crate::pow_with::<Downward>(x, y);
            let _ = crate::pow_with::<TowardZero>(x, y);
        }
    }
}
