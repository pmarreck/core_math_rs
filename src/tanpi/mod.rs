// Correctly-rounded tangent function for binary64 half-revolution arguments
//
// Copyright (c) 2023-2025 Alexei Sibidanov.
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
// ExNative translated this file into Rust from src/binary64/tanpi/tanpi.c of CORE-MATH at the revision pinned in flake.nix.
// Source map: `fasttwosub`, `fastsumddd` and `divdd` are tanpi.c lines 38-97, `tanpi_in` is `cr_tanpi` (lines 154-391, without `errno`); the tables `c` and `s2` are here, `T` and the table of hard cases in tables.rs, the accurate path of the moderate branch and `as_tanpi_database` in accurate.rs and the branch for |x| < 0x1p-12 in small.rs. The other helpers (`muldd_acc`, `mulddd`, `polydd`) are those of sinpi.c (src/sinpi/mod.rs), which tanpi.c repeats. The modes: `div` is a division in the mode, the accurate paths do each operation in the mode and the fast paths decide with `decide`.

//! Correctly rounded tan(pi x) of a binary64 value.

use crate::b;
use crate::nan::{DEFAULT_NAN, quieted};

mod accurate;
mod small;
mod status;
mod tables;

use crate::fma::fma;
use crate::rounding::{Downward, Nearest, Rounding, RoundingMode, TowardZero, Upward, round_sum};
use crate::sinpi::{add, decide, fasttwosum, fm, mul, muldd_acc, mulddd, sub};
use accurate::{tanpi_accurate, tanpi_database};
use small::tanpi_small;
pub use status::tanpi_status;
use tables::T;

/// `fasttwosub` of CORE-MATH: the difference and its rounding error.
#[inline(always)]
fn fasttwosub<R: Rounding>(x: f64, y: f64) -> (f64, f64) {
    let s = sub::<R>(x, y);
    let z = sub::<R>(x, s);
    (s, sub::<R>(z, y))
}

/// `fastsumddd` of CORE-MATH: the sum of a double-double and a double.
#[inline(always)]
fn fastsumddd<R: Rounding>(xh: f64, xl: f64, ch: f64) -> (f64, f64) {
    let (th, tl) = fasttwosum::<R>(xh, ch);
    (th, add::<R>(xl, tl))
}

/// The quotient `a / b` in the mode `R`, for finite nonzero `a` and `b` with a
/// normal quotient: the nearest quotient moved one step toward the exact one
/// when the mode asks, by the sign of the exact remainder `a - q b`.
#[inline(always)]
fn div<R: Rounding>(a: f64, b: f64) -> f64 {
    let q = a / b;
    if R::MODE == RoundingMode::Nearest {
        return q;
    }
    let r = fma(-q, b, a);
    // The exact quotient is above q when r and b have the same sign.
    let above = r != 0.0 && ((r > 0.0) == (b > 0.0));
    let below = r != 0.0 && !above;
    let bits = q.to_bits();
    // The next double up or down, as a change to the bits of q (q is nonzero).
    let up = if q > 0.0 { bits + 1 } else { bits - 1 };
    let down = if q > 0.0 { bits - 1 } else { bits + 1 };
    let result = match R::MODE {
        RoundingMode::Upward if above => up,
        RoundingMode::Downward if below => down,
        RoundingMode::TowardZero if above && q < 0.0 => up,
        RoundingMode::TowardZero if below && q > 0.0 => down,
        _ => bits,
    };
    f64::from_bits(result)
}

/// `divdd` of CORE-MATH: `(th, tl)`, the quotient of the double-doubles
/// `nh + nl` and `mh + ml`.
#[inline(always)]
fn divdd<R: Rounding>(nh: f64, nl: f64, mh: f64, ml: f64) -> (f64, f64) {
    let imh = div::<R>(1.0, mh);
    let th = mul::<R>(nh, imh);
    let tl = add::<R>(
        fm::<R>(nh, imh, -th),
        mul::<R>(
            add::<R>(
                nl,
                mul::<R>(nh, sub::<R>(fm::<R>(-mh, imh, 1.0), mul::<R>(ml, imh))),
            ),
            imh,
        ),
    );
    (th, tl)
}

/// The table value `T[iq]` with the sign `s2[ms + 1]` of the C.
#[inline(always)]
fn signed_t(iq: usize, ms: i64) -> (f64, f64) {
    let s = S2[(ms + 1) as usize];
    (T[iq][1] * s, T[iq][0] * s)
}

/// The final test of `cr_tanpi`: where the low part `tl` has the pattern of a
/// hard case (its mantissa within 6 units of zero, or an exponent more than 102
/// below the high part's) the table of hard cases decides.
#[inline(always)]
fn finish<R: Rounding>(x: f64, res: f64, th: f64, tl: f64) -> f64 {
    let ul = tl.to_bits();
    let uh = th.to_bits();
    let er = ul.wrapping_add(6) & (!0u64 >> 12);
    let de = (uh.wrapping_sub(ul) >> 52) & 0x7ff;
    if er <= 12 || de > 102 {
        return tanpi_database::<R>(x, res);
    }
    res
}

/// `tanpi(x)` in the rounding mode `R`.
#[inline(always)]
pub(crate) fn tanpi_in<R: Rounding>(x: f64) -> f64 {
    let ph = b(0x3ba921fb54442d18);
    let pl = b(0x3841a62633145c07);
    let ix = x.to_bits();
    let ax = ix & (!0u64 >> 1);
    if ax >= (0x3f3 << 52) {
        // |x| >= 0x1p-12
        if ax >= (0x42d << 52) {
            // |x| >= 0x1p+46
            if ax >= (0x7ff << 52) {
                // NaN, Inf
                if ax > (0x7ff << 52) {
                    return quieted(x); // NaN
                }
                return DEFAULT_NAN; // x = Inf (the C raises the invalid exception)
            }
            let e = (ax >> 52) as i32;
            let s = e - 1069;
            if s > 6 {
                return 0.0f64.copysign(x);
            }
            let sgn = (ix as i64) >> 63;
            let m = ax as i64;
            let iq = (((m ^ sgn).wrapping_sub(sgn)) as u64).wrapping_shl(s as u32) & 127;
            if iq & 31 == 0 {
                let jq = (iq >> 5) as i64;
                return if jq & 1 != 0 {
                    // an odd multiple of 1/2: an infinity (division by zero)
                    if jq & 2 != 0 {
                        f64::NEG_INFINITY
                    } else {
                        f64::INFINITY
                    }
                } else if (jq ^ sgn) & 2 != 0 {
                    -0.0
                } else {
                    0.0
                };
            }
            let (nl, nh) = if iq & 32 != 0 {
                let t = &T[32 - (iq & 31) as usize];
                (-t[0], -t[1])
            } else {
                let t = &T[(iq & 31) as usize];
                (t[0], t[1])
            };
            return round_sum::<R>(nh, nl);
        }
        // now 0x1p-12 <= |x| < 0x1p+46, we have 1011 <= e <= 1068
        let e = (ax >> 52) as i32;
        let s = 1068 - e;
        let s1 = e - 1011;
        let m = ((ax & (!0u64 >> 12)) | (1u64 << 52)) as i64;
        let ms = ((m as u64) << s1) as i64 >> 63;
        let sgn = (ix as i64) >> 63;
        // m is the significand, 2^52 <= m < 2^53
        // 0 <= s1 <= 57 is a biased exponent, with s1=0 for 2^-12 <= |x| < 2^-11
        // 0 <= s <= 57 is another biased exponent, with s=0 for 2^45 <= |x| < 2^46
        // ms is the bit of weight 1/2 in x
        let iq = (((m ^ ms) >> s) & 63) as usize;
        let iq = (iq + 1) >> 1;
        let ms = ms ^ sgn;
        let sm = (m ^ sgn).wrapping_sub(sgn); // sm = sign(x)*m
        let k = ((sm as u64) << (e - 1005)) as i64; // 6 <= e-1005 <= 63
        let mut z = k as f64;
        if ((k as u64) << 1) == 0 {
            // x mod 2^-8 = 0
            if k == 0 {
                // x mod 2^-7 = 0
                if iq & 31 == 0 {
                    let jq = sm >> (s + 6);
                    return if jq & 1 != 0 {
                        if jq & 2 != 0 {
                            f64::NEG_INFINITY
                        } else {
                            f64::INFINITY
                        }
                    } else if (jq ^ sgn) & 2 != 0 {
                        -0.0
                    } else {
                        0.0
                    };
                }
                // avoid spurious inexact exception for x = 1/4 mod 1/2
                let kq = ((m as u64) << s1) >> 58;
                if kq == 0x10 {
                    // |x| = 1/4 mod 1
                    return 1.0f64.copysign(x);
                }
                if kq == 0x30 {
                    // |x| = 3/4 mod 1
                    return -1.0f64.copysign(x);
                }
            }
            z *= 1.0f64.copysign(x);
        }
        let z2 = z * z;
        let z4 = z2 * z2;
        let z3 = z * z2;
        let f = z3 * ((C[0] + z2 * C[1]) + z4 * (C[2] + z2 * C[3]));
        let mut eps = z3 * b(0x2ff0000000000000) + b(0x3970000000000000).copysign(z);
        let (th, tl) = mulddd::<Nearest>(ph, pl, z);
        let (mut th, mut tl) = fastsumddd::<Nearest>(th, tl, f);
        if iq == 32 {
            let ith = -1.0 / th;
            tl = (fma(ith, th, 1.0) + tl * ith) * ith;
            th = ith;
        } else {
            let (nh, nl) = signed_t(iq, ms);
            let (mh, ml) = muldd_acc::<Nearest>(th, tl, nh, nl);
            let (mh, dm) = fasttwosub::<Nearest>(1.0, mh);
            let ml = dm - ml;
            let (nh, dn) = fasttwosum::<Nearest>(nh, th);
            let nl = nl + (dn + tl);
            let imh = 1.0 / mh;
            th = nh * imh;
            tl = fma(nh, imh, -th) + (nl + nh * (fma(-mh, imh, 1.0) - ml * imh)) * imh;
        }
        eps += eps * (th * th);
        if let Some(r) = decide::<R>(th, tl, eps.abs()) {
            return r;
        }
        let (th, tl) = tanpi_accurate::<R>(z, iq, ms);
        return finish::<R>(x, th, th, tl);
    }
    // |x| < 0x1p-12
    if ax == 0 {
        return x;
    }
    match tanpi_small::<R>(x) {
        Ok((res, th, tl)) => finish::<R>(x, res, th, tl),
        Err(result) => result,
    }
}

/// The correctly rounded `tanpi(x)` = tan(pi x) (`cr_tanpi` of CORE-MATH), with
/// round-to-nearest.
pub fn tanpi(x: f64) -> f64 {
    tanpi_in::<Nearest>(x)
}

/// The correctly rounded `tanpi(x)` in the rounding mode `R`: the result of
/// CORE-MATH's `cr_tanpi` run under `fesetround` of that mode, bit for bit,
/// with the mode chosen by the type `R` ([`Nearest`], [`Upward`], [`Downward`]
/// or [`TowardZero`]) and never by the hardware.
///
/// `tanpi` of an integer is a zero (+0 for an even one and -0 for an odd
/// one, with the sign of `x` applied), of n + 1/2 an infinity (the sign of
/// `x`, or its opposite when n is odd), of n + 1/4 +-1: exact, in every mode.
/// An infinity gives a NaN, and a NaN gives a NaN.
pub fn tanpi_with<R: Rounding>(x: f64) -> f64 {
    // One function for each mode, each a copy of the body with the mode
    // folded in.
    match R::MODE {
        RoundingMode::Nearest => tanpi(x),
        RoundingMode::Upward => tanpi_upward(x),
        RoundingMode::Downward => tanpi_downward(x),
        RoundingMode::TowardZero => tanpi_toward_zero(x),
    }
}

#[inline(never)]
fn tanpi_upward(x: f64) -> f64 {
    tanpi_in::<Upward>(x)
}

#[inline(never)]
fn tanpi_downward(x: f64) -> f64 {
    tanpi_in::<Downward>(x)
}

#[inline(never)]
fn tanpi_toward_zero(x: f64) -> f64 {
    tanpi_in::<TowardZero>(x)
}

/// The table `c` of tanpi/tanpi.c.
// BEGIN GENERATED C from tanpi/tanpi.c c (tools/tables)
const C: [f64; 4] = [
    b(0x3304abbce625be51),
    b(0x2a6466bc6776a9b1),
    b(0x21c45fff6eb26045),
    b(0x1924627663861052),
];
// END GENERATED C

/// The table `s2` of tanpi/tanpi.c.
// BEGIN GENERATED S2 from tanpi/tanpi.c s2 (tools/tables)
const S2: [f64; 2] = [b(0xbff0000000000000), b(0x3ff0000000000000)];
// END GENERATED S2

#[cfg(test)]
mod tests {
    use super::*;

    /// The sign of `v - a / b` for finite nonzero `b`, exact: the sign of
    /// `v b - a` (one fused rounding keeps the sign) times that of `b`.
    fn error_sign(v: f64, a: f64, b: f64) -> i32 {
        let r = fma(v, b, -a);
        let s = if r > 0.0 {
            1
        } else if r < 0.0 {
            -1
        } else {
            0
        };
        if b < 0.0 { -s } else { s }
    }

    fn next(v: f64, up: bool) -> f64 {
        let toward_larger_bits = (v > 0.0) == up;
        f64::from_bits(if toward_larger_bits {
            v.to_bits() + 1
        } else {
            v.to_bits() - 1
        })
    }

    /// `div::<R>(a, b)` is the double that the mode rounds `a / b` to: the
    /// least one at or above it (upward), the greatest one at or below it
    /// (downward), the one toward zero (toward zero), checked with the exact
    /// sign of its error and of its neighbors' errors.
    fn check<R: Rounding>(a: f64, b: f64) {
        let q = div::<R>(a, b);
        let exact_positive = (a > 0.0) == (b > 0.0);
        let up = match R::MODE {
            RoundingMode::Upward => true,
            RoundingMode::Downward => false,
            RoundingMode::TowardZero => !exact_positive,
            RoundingMode::Nearest => unreachable!(),
        };
        if up {
            assert!(
                error_sign(q, a, b) >= 0,
                "{a:e} / {b:e} = {q:e} is below the quotient"
            );
            let below = next(q, false);
            assert!(
                error_sign(below, a, b) < 0,
                "{a:e} / {b:e}: {q:e} is not the least double at or above it"
            );
        } else {
            assert!(
                error_sign(q, a, b) <= 0,
                "{a:e} / {b:e} = {q:e} is above the quotient"
            );
            let above = next(q, true);
            assert!(
                error_sign(above, a, b) > 0,
                "{a:e} / {b:e}: {q:e} is not the greatest double at or below it"
            );
        }
    }

    #[test]
    fn division_is_rounded_in_each_directed_mode() {
        let mut state = 0x7461_6e70_6900_0001_u64;
        let mut next_bits = || {
            state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
            let mut z = state;
            z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
            z ^ (z >> 31)
        };
        for _ in 0..200_000 {
            // Moderate magnitudes and any signs, as the divisions of the accurate paths.
            let a = f64::from_bits(
                (next_bits() & !(0x7ff << 52)) | ((0x3f0 + next_bits() % 0x20) << 52),
            );
            let b = f64::from_bits(
                (next_bits() & !(0x7ff << 52)) | ((0x3f0 + next_bits() % 0x20) << 52),
            );
            check::<Upward>(a, b);
            check::<Downward>(a, b);
            check::<TowardZero>(a, b);
        }
        // Exact quotients stay as they are.
        for (a, b) in [(1.0, 2.0), (-1.0, 4.0), (6.0, -3.0), (-0.75, -0.25)] {
            let exact = a / b;
            assert_eq!(div::<Upward>(a, b), exact);
            assert_eq!(div::<Downward>(a, b), exact);
            assert_eq!(div::<TowardZero>(a, b), exact);
        }
    }
}
