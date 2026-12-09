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
// Source map: `exact_pow` is pow.c lines 1194-1358 and `is_exact` is lines 1360-1505 (without `errno` and the exception flags; the dead computation of `m^y` in the first branch of `is_exact` is left out).

//! `exact_pow` and `is_exact` of `cr_pow`: the cases where x^y is exact.

use super::dint::{Dint, add_dint, cmp_dint_abs};
use super::pow_h::{extract, is_int, round_54};
use super::status::Flags;
use crate::rounding::{Rounding, int_to_f64, overflow, scale_pow2, underflow};
use crate::status::Status;

/// `exact_pow` of CORE-MATH: if x^y is exact, its value, given the
/// approximation `z` of x^y (`exact` is whether x^y is exact, as `is_exact`
/// says).
pub(super) fn exact_pow<R: Rounding, F: Flags>(
    x: f64,
    y: f64,
    z: &Dint,
    exact: bool,
    flags: &mut F,
) -> Option<f64> {
    let s: i64 = if z.sgn != 0 { -1 } else { 1 };

    // x = 2^e * m with m odd.
    let (e, mut m) = extract(x);

    // If m = 1, x^y = 2^(e*y), exact if e*y is an integer.
    if m == 1 {
        let g_f = e as f64 * y;

        if is_int(g_f) {
            let r = if z.sgn != 0 { -1.0 } else { 1.0 };
            if g_f <= -1075.0 {
                // _s * 0x1p-1074 * 0.5: a product that underflows.
                raise(flags, Status::UNDERFLOW | Status::INEXACT);
                return Some(underflow::<R>(z.sgn != 0));
            }
            if 1024.0 <= g_f {
                // The C computes `_s * (0x1p1023 + 0x1p1023)`: the sum overflows
                // in the mode, and only then takes the sign, which is the wrong
                // infinity or largest double for a negative result in a directed
                // mode (upward gives -inf where -DBL_MAX is correct, and
                // downward the opposite). The overflow of the sign's own result
                // is what IEEE 754 requires, and what this does. It is reached
                // for x = -2^-1024 and y = -1, whose result -2^1024 the first
                // phase leaves to this one.
                raise(flags, Status::OVERFLOW | Status::INEXACT);
                return Some(overflow::<R>(z.sgn != 0));
            }
            return Some(pow2::<R, F>(r, g_f as i64, flags));
        }
        return None;
    }

    // Now x is not a power of 2: y must be a non-negative integer or a half,
    // quarter... at most 34 (see `is_exact`).
    if y < 0.0 || y > 34.0 {
        return None;
    }

    // y = 2^f * n with n odd.
    let (f, n) = extract(y);

    // Not exact if n > 34 or f < -5.
    if n > 34 || f < -5 {
        return None;
    }

    if f < 0 {
        // The exponent of x must be a multiple of 2^-f.
        if (e as u64 & (!0u64 >> (64 + f))) != 0 {
            return None;
        }

        let g = ((e >> -f) as u64).wrapping_mul(n) as i64;

        let (big_g, k) = round_54(z);

        // Check that z is exactly representable on 54 bits.
        if !exact {
            let cnt = (k as u64).leading_zeros();
            let d = Dint {
                hi: (k as u64) << cnt,
                lo: 0,
                ex: big_g + 63 - i64::from(cnt),
                sgn: 1 - z.sgn,
            };
            let mut d = add_dint(z, &d);
            d.ex += 116;
            if cmp_dint_abs(&d, z) >= 0 {
                return None;
            }
        }

        if big_g > g {
            return None;
        }

        // k must end with a one followed by zeros only (g - G bits). The shift
        // counts are taken modulo 64, as the C's shifts are on x86 and arm64.
        let sh = (g - big_g) as u32;
        if (k as u64 & !(!1u64).wrapping_shl(sh)) == 1u64.wrapping_shl(sh) {
            let r = to_double::<R, F>(k.wrapping_shr(sh) * s, flags);
            return Some(pow2::<R, F>(r, g, flags));
        }
        return None;
    }

    // Now y = n * 2^f with f >= 0, thus y is an integer: compute m^y exactly
    // by repeated squaring, failing if it does not fit.
    let mut t = n << f;
    let mut k: i64 = 1;

    while t != 0 {
        if (t & 0x1) != 0 {
            // k = m * k, failing on overflow of a signed 64-bit integer.
            let p = i128::from(m) * i128::from(k);
            if p > i128::from(i64::MAX) || p < i128::from(i64::MIN) {
                return None;
            }
            k = p as i64;
        }
        t >>= 1;

        if t != 0 {
            m = m.checked_mul(m)?;
        }
    }

    // Does k fit in 54 bits?
    if (k >> 54) != 0 {
        return None;
    }

    let r = to_double::<R, F>(k * s, flags);
    let g = (e as u64).wrapping_mul(n << f) as i64;
    Some(pow2::<R, F>(r, g, flags))
}

/// Records the flags of an operation the C does in the hardware.
#[inline(always)]
fn raise<F: Flags>(flags: &mut F, status: Status) {
    if F::ON {
        flags.raise(status);
    }
}

/// The C's `(double) v` in the mode, raising what the conversion raises.
fn to_double<R: Rounding, F: Flags>(v: i64, flags: &mut F) -> f64 {
    let (r, status) = int_to_f64::<R>(v);
    raise(flags, status);
    r
}

/// `pow2` of CORE-MATH in the mode: `x` times 2^`e`, rounded once (the first
/// of the C's two products is exact), raising what the products raise.
fn pow2<R: Rounding, F: Flags>(x: f64, e: i64, flags: &mut F) -> f64 {
    let (r, status) = scale_pow2::<R>(x, e);
    raise(flags, status);
    r
}

/// `is_exact` of CORE-MATH: whether x^y might be exact (a necessary condition
/// that is also sufficient except for the roundings checked by `exact_pow`).
pub(super) fn is_exact(x: f64, y: f64) -> bool {
    // All cases such that x^y might be exact are: (a) |x| = 1, (b) y integer,
    // 0 <= y <= 33, (c) y<0: x=1 or (x=2^e and |y|=n*2^-k with 2^k dividing
    // e), (d) y>0: y=n*2^f with -5 <= f <= -1 and 1 <= n <= 33. In cases
    // (b)-(d), the low 42 bits of the encoding of y are zero.
    let v = x.to_bits();
    let w = y.to_bits();
    if (v << 1) != 0x7fe0000000000000 && (w << 22) != 0 {
        return false;
    }

    if (v << 1) == 0x7fe0000000000000 {
        return true; // |x| = 1
    }

    // xmax[y] for 1 <= y <= 33 is the largest odd m such that m^y fits in 53 bits.
    // BEGIN GENERATED XMAX from pow/pow.c xmax (tools/tables)
    const XMAX: [u64; 34] = [
        0,
        0xffffffffffffffff,
        94906265,
        208063,
        9741,
        1551,
        455,
        189,
        97,
        59,
        39,
        27,
        21,
        15,
        13,
        11,
        9,
        7,
        7,
        5,
        5,
        5,
        5,
        4,
        3,
        3,
        3,
        3,
        3,
        3,
        3,
        3,
        3,
        3,
    ];
    // END GENERATED XMAX
    if y >= 0.0 && is_int(y) {
        // Let x = m*2^e with m an odd integer: x^y is exact when y = 0 or
        // y = 1, when m = 1 and -1074 <= e*y < 1024, or when |x| is not a
        // power of 2, 2 <= y <= 33 and m^y fits in 53 bits.
        let mut m = v & 0xfffffffffffff;
        let mut e = ((v << 1) >> 53) as i64 - 0x433;
        if e >= -1074 {
            m |= 0x10000000000000;
        } else {
            // Subnormal numbers.
            e += 1;
        }
        let t = m.trailing_zeros();
        m >>= t;
        e += i64::from(t);
        // For normal numbers, x = m*2^e.
        if y == 0.0 || y == 1.0 {
            return true;
        }
        if m == 1 {
            return -1074.0 <= y * e as f64 && y * (e as f64) < 1024.0;
        }
        // Now for y < 0 or 33 < y it cannot be exact.
        if y < 0.0 || 33.0 < y {
            return false;
        }
        // Now 2 <= y <= 33.
        let y_int = y as i64;
        if m > XMAX[y_int as usize] {
            return false;
        }
        // |x^y| = m^y * 2^(e*y); 2^(t-1) <= m^y < 2^t.
        let t = 64 - i64::from(m.leading_zeros());
        let ez = e * y_int + t;
        if ez <= -1074 || 1024 < ez {
            return false;
        }
        // Since m is odd, x^y is an odd multiple of 2^(e*y).
        return e * y_int >= -1074;
    }

    let mut n = w & 0xfffffffffffff;
    let mut f = ((w << 1) >> 53) as i64 - 0x433;
    if f >= -1074 {
        n |= 0x10000000000000;
    } else {
        // Subnormal numbers.
        f += 1;
    }
    let t = n.trailing_zeros();
    n >>= t;
    f += i64::from(t);
    // |y| = n*2^f with n odd.

    let mut m = v & 0xfffffffffffff;
    let mut e = ((v << 1) >> 53) as i64 - 0x433;
    if e >= -1074 {
        m |= 0x10000000000000;
    } else {
        // Subnormal numbers.
        e += 1;
    }
    let t = m.trailing_zeros();
    m >>= t;
    e += i64::from(t);
    // |x| = m*2^e with m odd.

    // If y < 0 and y is not an integer, the only case where x^y might be
    // exact is when x = 2^e and n*e*2^f is an integer.
    if y < 0.0 {
        if m != 1 {
            return false;
        }
        // Now e <> 0 since the case |x| = 1 has already been treated.
        let ez: i64 = if f >= 0 {
            // If f >= 12, since n*e <> 0, (n*e)<<f cannot be in [-1074,1024).
            if f < 12 {
                (n.wrapping_neg().wrapping_mul(e as u64) << f) as i64
            } else {
                1024
            }
        } else {
            // f < 0 thus 2^-f should divide e.
            let t = (e as u64).trailing_zeros();
            if i64::from(t) < -f {
                return false; // 2^-f does not divide e
            }
            (((-e) >> (-f)) as u64).wrapping_mul(n) as i64
        };
        return (-1074..1024).contains(&ez);
    }

    // Now y > 0, y is not an integer, y = n*2^f with n odd and f < 0. Since
    // x^(n*2^f) = (x^(2^f))^n and n is odd, necessarily x is an exact (2^k)th
    // power with k=-f, thus a square: m is a square and e is even.
    loop {
        let more = f != 0;
        f += 1;
        if !more {
            break;
        }
        // Try to extract a square from m*2^e.
        if (e & 1) != 0 {
            return false;
        }
        e /= 2;
        let dm = m as f64;
        let sq = dm.sqrt().round();
        if sq * sq != dm {
            return false;
        }
        m = sq as u64; // m remains odd (square root of an odd number)
    }

    // Now |x^y| = (m*2^e)^n with m, n odd integers. For 33 < n it cannot be
    // exact, unless m = 1.
    if m > 1 {
        if 33 < n {
            return false;
        }
        // Now n <= 33.
        if m > XMAX[n as usize] {
            return false;
        }
    }
    // |x^y| = m^n * 2^(e*n) with m odd.
    let mut my = m;
    let mut n0 = n;
    while n0 > 1 {
        n0 -= 1;
        my = my.wrapping_mul(m);
    }
    // |x^y| = my * 2^(e*n).
    let t = 64 - i64::from(my.leading_zeros()); // the number of significant bits of m^n
    // x^y is an odd multiple of 2^(e*n) thus we should have e*n >= -1074; we
    // also have 2^(e*n+t-1) <= |x^y| < 2^(e*n+t) and we need e*n+t <= 1024.
    -1074 <= e * (n as i64) && e * (n as i64) + t <= 1024
}
