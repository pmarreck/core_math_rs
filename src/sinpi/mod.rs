// Correctly-rounded sine of binary64 value for angles in half-revolutions
//
// Copyright (c) 2023-2026 Alexei Sibidanov <sibid@uvic.ca>.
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
// ExNative translated this file into Rust from src/binary64/sinpi/sinpi.c of CORE-MATH at the revision pinned in flake.nix.
// Source map: `fasttwosum`, `adddd`, `muldd_acc`, `mulddd` and `polydd` are sinpi.c lines 46-86 (shared with cospi and tanpi), `sinpi_in` is `cr_sinpi` (lines 157-240, without `feraiseexcept` and `errno`) and the tiny range is `tiny`. The tables `sn`, `cn` and `c` are here, `sincosn` is in sincosn.rs and the accurate paths in refine.rs. The modes: `decide` is the rounding test of the mode (the C's own in round-to-nearest) and every last sum is `round_sum`.

//! Correctly rounded sin(pi x) of a binary64 value.

use crate::b;
use crate::nan::{DEFAULT_NAN, quieted};

pub(crate) mod refine;
pub(crate) mod sincosn;
pub(crate) mod status;
mod tables;

use crate::fma::fma;
use crate::rounding::scaled::{MIN_FIELD, ULPS};
use crate::rounding::{
    Downward, Nearest, Rounding, RoundingMode, TowardZero, Upward, round_fma, round_pair_scaled,
    round_product, round_sum,
};
use refine::{sinpi_refine, sinpi_zero};
use sincosn::sincosn;
pub use status::sinpi_status;
use tables::{CM, SM, SN};

/// The four operations of the C in the mode `R`: the C's arithmetic runs
/// under `fesetround`, so each `+`, `-`, `*` and `fma` of an accurate path is
/// the rounding of that mode (a plain operation in round-to-nearest).
#[inline(always)]
pub(crate) fn add<R: Rounding>(a: f64, b: f64) -> f64 {
    round_sum::<R>(a, b)
}

#[inline(always)]
pub(crate) fn sub<R: Rounding>(a: f64, b: f64) -> f64 {
    round_sum::<R>(a, -b)
}

#[inline(always)]
pub(crate) fn mul<R: Rounding>(a: f64, b: f64) -> f64 {
    round_product::<R>(a, b)
}

#[inline(always)]
pub(crate) fn fm<R: Rounding>(a: f64, b: f64, c: f64) -> f64 {
    round_fma::<R>(a, b, c)
}

/// `fasttwosum` of CORE-MATH: the sum and its rounding error, for |x| >= |y|.
#[inline(always)]
pub(crate) fn fasttwosum<R: Rounding>(x: f64, y: f64) -> (f64, f64) {
    let s = add::<R>(x, y);
    let z = sub::<R>(s, x);
    (s, sub::<R>(y, z))
}

/// `adddd` of CORE-MATH: the sum of two double-doubles.
#[inline(always)]
pub(crate) fn adddd<R: Rounding>(xh: f64, xl: f64, ch: f64, cl: f64) -> (f64, f64) {
    let s = add::<R>(xh, ch);
    let d = sub::<R>(s, xh);
    let l = add::<R>(
        add::<R>(sub::<R>(ch, d), add::<R>(xh, sub::<R>(d, s))),
        add::<R>(xl, cl),
    );
    (s, l)
}

/// `muldd_acc` of CORE-MATH: the product of two double-doubles.
#[inline(always)]
pub(crate) fn muldd_acc<R: Rounding>(xh: f64, xl: f64, ch: f64, cl: f64) -> (f64, f64) {
    let ahlh = mul::<R>(ch, xl);
    let alhh = mul::<R>(cl, xh);
    let ahhh = mul::<R>(ch, xh);
    let ahhl = fm::<R>(ch, xh, -ahhh);
    let ahhl = add::<R>(ahhl, add::<R>(alhh, ahlh));
    fasttwosum::<R>(ahhh, ahhl)
}

/// `mulddd` of CORE-MATH: the product of a double-double and a double.
#[inline(always)]
pub(crate) fn mulddd<R: Rounding>(xh: f64, xl: f64, ch: f64) -> (f64, f64) {
    let ahlh = mul::<R>(ch, xl);
    let ahhh = mul::<R>(ch, xh);
    let ahhl = fm::<R>(ch, xh, -ahhh);
    let ahhl = add::<R>(ahhl, ahlh);
    let h = add::<R>(ahhh, ahhl);
    (h, add::<R>(sub::<R>(ahhh, h), ahhl))
}

/// `polydd` of CORE-MATH: the polynomial with the double-double coefficients
/// `c` at the double-double `xh + xl`, for a tail `l` of lower terms.
#[inline(always)]
pub(crate) fn polydd<R: Rounding>(xh: f64, xl: f64, c: &[[f64; 2]], l: f64) -> (f64, f64) {
    let mut i = c.len() - 1;
    let mut ch = add::<R>(c[i][0], l);
    let mut cl = add::<R>(add::<R>(sub::<R>(c[i][0], ch), l), c[i][1]);
    while i > 0 {
        i -= 1;
        (ch, cl) = muldd_acc::<R>(xh, xl, ch, cl);
        let th = add::<R>(ch, c[i][0]);
        let tl = add::<R>(sub::<R>(c[i][0], th), ch);
        ch = th;
        cl = add::<R>(cl, add::<R>(tl, c[i][1]));
    }
    (ch, cl)
}
/// The result of the mode `R` for a value within `eps` of `fh + fl`, when that
/// is certain, with the C's own test (`lb == ub`) in round-to-nearest; `None`
/// when `fh + fl` is within `eps` of a double (the accurate path decides).
///
/// For a directed mode the fast form is `round_pair_scaled` (the same two
/// additions as the C's test with the interval moved half a gap in the
/// direction of the mode, a chain two additions long), and where it declines
/// (the sum leaves the binade of `fh` or lands on its power of two, or the
/// arguments are outside `round_pair_scaled`'s conditions, a zero `fh`
/// among them), `decide_exact` splits the sum by Fast2Sum. `eps` is positive.
#[inline(always)]
pub(crate) fn decide<R: Rounding>(fh: f64, fl: f64, eps: f64) -> Option<f64> {
    match scaled_test::<R>(fh, fl, eps) {
        Some(r) => Some(r),
        None if R::MODE == RoundingMode::Nearest => None,
        None => decide_exact::<R>(fh, fl, eps),
    }
}

/// `round_pair_scaled` (src/rounding/scaled.rs, whose documentation has the
/// argument) with the interval's two ends each formed by one fused
/// multiply-add, `shift +- 2 eps`, instead of two sums (`eps + eps` is exact,
/// then one more rounding): each end is rounded once, so it is as close to the
/// exact `shift +- 2 eps` as the sums' ends, which is all the argument needs,
/// and one operation shorter.
#[inline(always)]
pub(crate) fn scaled_test<R: Rounding>(fh: f64, fl: f64, eps: f64) -> Option<f64> {
    if R::MODE == RoundingMode::Nearest {
        return round_pair_scaled::<R>(fh, fl, eps);
    }
    const SIGN: u64 = 1 << 63;
    const EXPONENT: u64 = 0x7ff << 52;
    const MANTISSA: u64 = (1 << 52) - 1;
    let bits = fh.to_bits();
    let half_gap = (bits & EXPONENT).wrapping_sub(53 << 52);
    // round_pair_scaled's conditions, checked as it checks them: without them
    // SMT finds inputs where this test gives a result the C's test does not
    // (scaled_test_gives_only_the_c_tests_result holds them).
    let s = fl.abs() + f64::from_bits(half_gap);
    if !(bits & EXPONENT >= MIN_FIELD && eps >= ULPS * f64::from_bits(s.to_bits() & EXPONENT)) {
        return None;
    }
    let shift = match R::MODE {
        RoundingMode::Upward => f64::from_bits(half_gap),
        RoundingMode::Downward => f64::from_bits(half_gap | SIGN),
        _ => f64::from_bits(half_gap | (!bits & SIGN)),
    };
    let w = b(0x4000000000000000); // 2
    let ub = fh + (fl + fma(eps, w, shift));
    let lb = fh + (fl + fma(-eps, w, shift));
    let base = bits & (SIGN | EXPONENT);
    let field = ub.to_bits().wrapping_sub(base).wrapping_sub(1);
    if ub == lb && field < MANTISSA {
        Some(ub)
    } else {
        None
    }
}

/// The exact decision for a directed mode: `fh + fl = s + e` exactly (TwoSum),
/// `s` the double nearest to the sum, so `|e|` is at most half the gap between
/// `s` and its neighbor on `e`'s side. If `|e| > eps`, the value is within
/// `eps` of `s + e`, so strictly on `e`'s side of `s` and short of that
/// neighbor, and it is not a double (it is a sine, a cosine or a tangent of
/// an argument that is not exact): the result is `s` or that neighbor as the
/// mode chooses. The choice is a change to the bits of `s`: one more is the
/// next double away from zero, one less the next toward zero.
#[inline(always)]
pub(crate) fn decide_exact<R: Rounding>(fh: f64, fl: f64, eps: f64) -> Option<f64> {
    let s = fh + fl;
    // Fast2Sum with the operand of larger magnitude first (as `round_sum`):
    // exact for every pair of doubles whose sum is finite.
    let (big, small) = if fh.abs() >= fl.abs() {
        (fh, fl)
    } else {
        (fl, fh)
    };
    let e = small - (s - big);
    // Only a tail above `eps` of a finite sum decides: a NaN tail (a NaN `fh`
    // or `fl`, or an infinite one) fails the comparison and declines, as any
    // does against a NaN `eps`; where a finite pair overflows, `s` is infinite
    // and `e` too, and the test of `s` declines.
    let decides = e.abs() > eps && s.is_finite();
    if !decides {
        return None;
    }
    let s_positive = s > 0.0;
    let e_positive = e > 0.0;
    let sign = 2 * i64::from(s_positive) - 1;
    let delta = match R::MODE {
        RoundingMode::Nearest => 0,
        RoundingMode::Upward => i64::from(e_positive) * sign,
        RoundingMode::Downward => i64::from(!e_positive) * -sign,
        RoundingMode::TowardZero => -i64::from(s_positive != e_positive),
    };
    Some(f64::from_bits(s.to_bits().wrapping_add(delta as u64)))
}

/// `sinpi(x)` in the rounding mode `R`.
#[inline(always)]
pub(crate) fn sinpi_in<R: Rounding>(x: f64) -> f64 {
    let ix = x.to_bits();
    let ax = ix & (!0u64 >> 1);
    if ax == 0 {
        return x;
    }
    let e = (ax >> 52) as i32;
    // ax = e * 2^52 + fraction. Replacing e by 1 gives the C's m0,
    // even for e = 0 (the subtraction wraps). This avoids the partial
    // register write for the 52-bit mask on x86-64 with BMI2.
    let m0 = ax.wrapping_sub(((e - 1) as u64) << 52);
    let sgn = (ix as i64) >> 63;
    let m = ((m0 as i64) ^ sgn).wrapping_sub(sgn);
    let mut s = 1063 - e;
    if s < 0 {
        if e == 0x7ff {
            if ax == f64::INFINITY.to_bits() {
                // x is an infinity (the C raises the invalid exception).
                return DEFAULT_NAN;
            }
            return quieted(x); // x is a NaN
        }
        s = -s - 1;
        if s > 10 {
            return 0.0f64.copysign(x);
        }
        let iq = (m as u64) << s;
        if iq & 2047 == 0 {
            return 0.0f64.copysign(x);
        }
        let (sh, sl, _, _) = sincosn(iq as i32, &SN, &SM, &CM);
        return round_sum::<R>(sh, sl);
    }

    if ax <= 0x3fa2000000000000 {
        // |x| <= 0x1.2p-5
        let ph = b(0x400921fb54442d18);
        let pl = b(0x3ca1a62633145c07);
        if x.abs() < b(0x3c90000000000000) {
            // |x| < 0x1p-54
            if x.abs() < b(0x03f0000000000000) {
                // |x| < 0x1p-960
                return tiny::<R>(x, ph, pl);
            }
            let zh = ph * x;
            let zl = fma(ph, x, -zh) + pl * x;
            return round_sum::<R>(zh, zl);
        }
        let zh = ph * x;
        let mut zl = fma(ph, x, -zh) + pl * x;
        let x2 = x * x;
        let x3 = x2 * x;
        let x4 = x2 * x2;
        let eps = x * (x2 * b(0x3d00000000000000) + b(0x3990000000000000));
        let c = &SMALL_C;
        zl += x3 * ((c[0] + x2 * c[1]) + x4 * (c[2] + x2 * c[3]));
        if let Some(r) = decide::<R>(zh, zl, eps.abs()) {
            return r;
        }
        return sinpi_zero::<R>(x);
    }

    let si = e - 1011;
    // we always have si >= 0 here
    if m0 << (si + 1) == 0 {
        // x is an integer or a half-integer
        if m0 << si == 0 {
            return 0.0f64.copysign(x); // x is an integer
        }
        let t = (m0 << (si - 1)) >> 63;
        // t = 0 if |x| = 1/2 mod 2, t = 1 if |x| = 3/2 mod 2
        return if t == 0 {
            1.0f64.copysign(x)
        } else {
            -(1.0f64.copysign(x))
        };
    }

    let iq = ((m >> s) & 8191) as u64;
    let iq = (iq + 1) >> 1;
    let k = ((m as u64) << (e - 1000)) as i64;
    let z = k as f64;
    let z2 = z * z;
    let fs = SN_C[0] + z2 * (SN_C[1] + z2 * SN_C[2]);
    let fc = CN_C[0] + z2 * CN_C[1];
    let (sh, sl, ch, _cl) = sincosn(iq as i32, &SN, &SM, &CM);
    let er = z.abs() * b(0x3840000000000000) + b(0x3b10000000000000);
    let r = sl + sh * (z2 * fc) + ch * (z * fs);
    if let Some(r) = decide::<R>(sh, r, er) {
        return r;
    }
    sinpi_refine::<R>(iq as i32, z)
}

/// The integer `N`, a floor or a ceiling, of `a + bb` for `0 <= a < 2^53` and
/// `|bb| < 1`: the number of units of 2^-1074 of a result rounded to the
/// subnormal grid, from a double-double whose value in those units is
/// `a + bb` (`a` exact). `up` asks for the ceiling (rounding away from zero
/// for the magnitude), else the floor. Exact: every comparison is of doubles,
/// and the sum `a + bb` is never formed.
#[inline(always)]
pub(crate) fn round_to_grid(a: f64, bb: f64, up: bool) -> u64 {
    let f = a.floor();
    let fa = a - f;
    let n = if up {
        if bb >= 0.0 {
            if fa == 0.0 && bb == 0.0 {
                f
            } else if bb > 1.0 - fa {
                f + 2.0
            } else {
                f + 1.0
            }
        } else if fa > -bb {
            f + 1.0
        } else {
            f
        }
    } else if bb >= 0.0 {
        if bb >= 1.0 - fa { f + 1.0 } else { f }
    } else if fa >= -bb {
        f
    } else {
        f - 1.0
    };
    n as u64
}

/// Whether the mode `R` rounds the magnitude of a result of the given sign
/// away from zero (upward for a positive result, downward for a negative one).
#[inline(always)]
pub(crate) fn away_from_zero<R: Rounding>(negative: bool) -> bool {
    match R::MODE {
        RoundingMode::Upward => !negative,
        RoundingMode::Downward => negative,
        _ => false,
    }
}

/// The tiny range of `sinpi`, 0 < |x| < 2^-960: the C scales `x` by 2^106
/// so that its products do not underflow, and rounds the scaled
/// double-double `zh + zl` back with a single fused multiply-add.
///
/// In a directed mode that single rounding is the result of the mode for the
/// double-double. For a result that stays normal it is `round_sum` of the pair
/// scaled by 2^-106 (exact). Below 2^-915 in the scaled domain the result is
/// a multiple of 2^-1074, an integer `N` of units of 2^-968 in the scaled
/// domain: `N` is the floor or the ceiling of `|zh + zl|` in those units, and
/// the result is the double with the bits `N` (its sign aside). The pair is
/// then `a + b` with `a < 2^53` exactly representable and the sign of `b`
/// relative to it, and the floor and the ceiling are decided by comparisons
/// that are exact. No product of the helpers (with their 2^-969 limit) is used.
#[inline(always)]
fn tiny<R: Rounding>(x: f64, ph: f64, pl: f64) -> f64 {
    let t = x * b(0x4690000000000000); // 2^106
    let zh = ph * t;
    let zl = fma(ph, t, -zh) + pl * t;
    if R::MODE == RoundingMode::Nearest {
        let r = zh + zl;
        let rs = r * b(0x3950000000000000); // 2^-106
        let rt = rs * b(0x4690000000000000);
        return fma((zh - rt) + zl, b(0x3950000000000000), rs);
    }
    if zh.abs() >= b(0x06c0000000000000) {
        // 2^-915: the scaled result is normal, and the scaling exact.
        return round_sum::<R>(zh, zl) * b(0x3950000000000000);
    }
    let negative = x < 0.0;
    // |zh| * 2^968 < 2^53, exact; the tail with the sign of the sum.
    let a = zh.abs() * b(0x7c70000000000000);
    let bb = (if negative { -zl } else { zl }) * b(0x7c70000000000000);
    let n = round_to_grid(a, bb, away_from_zero::<R>(negative));
    f64::from_bits(n | (x.to_bits() & (1 << 63)))
}

/// The correctly rounded `sinpi(x)` = sin(pi x) (`cr_sinpi` of CORE-MATH), with
/// round-to-nearest.
pub fn sinpi(x: f64) -> f64 {
    sinpi_in::<Nearest>(x)
}

/// The correctly rounded `sinpi(x)` in the rounding mode `R`: the result of
/// CORE-MATH's `cr_sinpi` run under `fesetround` of that mode, bit for bit,
/// with the mode chosen by the type `R` ([`Nearest`], [`Upward`], [`Downward`]
/// or [`TowardZero`]) and never by the hardware.
///
/// `sinpi` of an integer is a zero with the sign of `x`, `sinpi` of
/// n + 1/2 is +-1 (the sign of `x`, or its opposite when n is odd): exact,
/// in every mode. An infinity gives a NaN, and a NaN gives a NaN.
pub fn sinpi_with<R: Rounding>(x: f64) -> f64 {
    // One function for each mode, each a copy of the body with the mode
    // folded in.
    match R::MODE {
        RoundingMode::Nearest => sinpi(x),
        RoundingMode::Upward => sinpi_upward(x),
        RoundingMode::Downward => sinpi_downward(x),
        RoundingMode::TowardZero => sinpi_toward_zero(x),
    }
}

#[inline(never)]
fn sinpi_upward(x: f64) -> f64 {
    sinpi_in::<Upward>(x)
}

#[inline(never)]
fn sinpi_downward(x: f64) -> f64 {
    sinpi_in::<Downward>(x)
}

#[inline(never)]
fn sinpi_toward_zero(x: f64) -> f64 {
    sinpi_in::<TowardZero>(x)
}

/// The table `sn` of sinpi/sinpi.c.
// BEGIN GENERATED SN_C from sinpi/sinpi.c sn (tools/tables)
const SN_C: [f64; 3] = [
    b(0x3b5921fb54442d18),
    b(0xb204abbce625be51),
    b(0x289466bc6044ba16),
];
// END GENERATED SN_C

/// The table `cn` of sinpi/sinpi.c.
// BEGIN GENERATED CN_C from sinpi/sinpi.c cn (tools/tables)
const CN_C: [f64; 2] = [b(0xb6b3bd3cc9be45db), b(0x2d503c1f00186416)];
// END GENERATED CN_C

/// The table `c` of sinpi/sinpi.c.
// BEGIN GENERATED SMALL_C from sinpi/sinpi.c c (tools/tables)
const SMALL_C: [f64; 4] = [
    b(0xc014abbce625be51),
    b(0x400466bc67754b46),
    b(0xbfe32d2cc12a51f4),
    b(0x3fb5060540058476),
];
// END GENERATED SMALL_C

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rounding::c_test;

    /// A small deterministic generator (splitmix64).
    struct Rng(u64);

    impl Rng {
        fn next(&mut self) -> u64 {
            self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
            let mut z = self.0;
            z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
            z ^ (z >> 31)
        }
    }

    /// `round_to_grid(a, bb, up)` is the ceiling or the floor of `a + bb`, checked
    /// against exact integer arithmetic: `a = j 2^-10` and `bb = i 2^-60` give
    /// `(a + bb) 2^60 = j 2^50 + i`, an integer of at most 113 bits.
    #[test]
    fn round_to_grid_is_the_floor_and_the_ceiling() {
        let mut rng = Rng(0x7369_6e70_6900_0001);
        for n in 0..400_000u32 {
            // Integers (an exact `a`), halves, and anything else, with a zero, a tiny,
            // a small and a negative tail.
            let j = match n % 4 {
                0 => (rng.next() >> 12) & !0x3ff,
                1 => (rng.next() >> 12) & !0x1ff | 0x200,
                _ => rng.next() >> 12,
            };
            let i = match (n / 4) % 7 {
                0 => 0i64,
                1 => (rng.next() % 5) as i64 - 2,
                2 => (rng.next() >> 14) as i64 % (1 << 40),
                3 => -((rng.next() >> 14) as i64 % (1 << 40)),
                4 => -(((rng.next() % 4) as i64) << 50), // the tail cancels a multiple of 2^-10
                5 => ((rng.next() % 4) as i64) << 50,
                _ => (rng.next() >> 11) as i64 % (1 << 52) - (1 << 51),
            };
            let a = j as f64 * b(0x3f50000000000000); // 2^-10
            let bb = i as f64 * b(0x3c30000000000000); // 2^-60
            let total = (i128::from(j) << 50) + i128::from(i);
            let floor = total >> 60;
            let ceiling = (total + (1 << 60) - 1) >> 60;
            assert_eq!(
                i128::from(round_to_grid(a, bb, false)),
                floor,
                "floor of {a:e} + {bb:e}"
            );
            assert_eq!(
                i128::from(round_to_grid(a, bb, true)),
                ceiling,
                "ceiling of {a:e} + {bb:e}"
            );
        }
    }

    /// Where `scaled_test` gives a result, the C's test gives the same one.
    /// Before it checked `round_pair_scaled`'s conditions it did not: SMT found
    /// these inputs (Bitwuzla: a negative `eps` upward, an `eps` far below the
    /// gap at `fh` downward, an `fl` far above `fh` toward zero; cvc5: another
    /// negative `eps` upward).
    #[test]
    fn scaled_test_gives_only_the_c_tests_result() {
        fn agrees<R: Rounding>(fh: u64, fl: u64, eps: u64) {
            let (fh, fl, eps) = (f64::from_bits(fh), f64::from_bits(fl), f64::from_bits(eps));
            if let Some(r) = scaled_test::<R>(fh, fl, eps) {
                let c = c_test::<R>(fh, fl, eps);
                assert_eq!(
                    Some(r.to_bits()),
                    c.map(f64::to_bits),
                    "scaled_test({fh:e}, {fl:e}, {eps:e}) in {:?}",
                    R::MODE
                );
            }
        }
        agrees::<Upward>(
            0x035b_0018_2000_4000,
            0x0004_0000_0001_1556,
            0x8000_0000_0001_0000,
        );
        agrees::<Downward>(
            0xd340_0000_0001_0001,
            0x8000_0000_0000_0000,
            0x4b74_0084_0000_0101,
        );
        agrees::<TowardZero>(
            0x014a_0017_b140_0001,
            0x7df0_0000_0000_0000,
            0x0000_0000_0000_0100,
        );
        agrees::<Upward>(
            0x3f98_0003_fdf7_fffd,
            0xbe70_0000_0000_0000,
            0xb910_0400_0000_0000,
        );
    }

    /// The check at 4 units in the last place of `|fl|` + the half gap, as
    /// `round_pair_scaled`'s (the_check_is_at_four_units there): `fl` = 2^-30 +
    /// 2^-54 at `fh` = 1.5 puts the least `eps` at 2^-80. At it the test settles
    /// on the C's result; one place below it, it declines.
    #[test]
    fn scaled_test_checks_eps_at_four_units() {
        let (fh, fl, least) = (1.5, 2f64.powi(-30) + 2f64.powi(-54), 2f64.powi(-80));
        let below = f64::from_bits(least.to_bits() - 1);
        fn at<R: Rounding>(fh: f64, fl: f64, least: f64, below: f64) {
            assert!(scaled_test::<R>(fh, fl, least).is_some(), "{:?}", R::MODE);
            assert_eq!(scaled_test::<R>(fh, fl, least), c_test::<R>(fh, fl, least));
            assert_eq!(scaled_test::<R>(fh, fl, below), None, "{:?}", R::MODE);
        }
        at::<Upward>(fh, fl, least, below);
        at::<Downward>(fh, fl, least, below);
        at::<TowardZero>(fh, fl, least, below);
    }

    /// decide_exact declines a tail that is not a number (an infinite or NaN
    /// `fh` or `fl`, or a TwoSum that overflows), as sin's does
    /// (a_tail_that_is_not_a_number_is_declined in src/sin/modes/tests.rs).
    #[test]
    fn decide_exact_declines_a_tail_that_is_not_a_number() {
        let nan = f64::from_bits(0xfff0_0000_0002_0000);
        assert_eq!(decide_exact::<Upward>(-1.0, nan, 1e-300), None);
        assert_eq!(
            decide_exact::<Downward>(f64::INFINITY, f64::INFINITY, 1.7),
            None
        );
        assert_eq!(
            decide_exact::<TowardZero>(f64::NEG_INFINITY, f64::INFINITY, 0.0),
            None
        );
        assert_eq!(decide_exact::<Upward>(f64::MAX, f64::MAX, 1.0), None);
    }

    fn neighbor(x: f64, up: bool) -> f64 {
        let larger_bits = (x > 0.0) == up;
        f64::from_bits(if larger_bits {
            x.to_bits() + 1
        } else {
            x.to_bits() - 1
        })
    }

    /// `check` asserts that `r` is what the mode `R` rounds the exact value `exact` (in units of
    /// `unit` of a double, so that doubles of the range are integers) to: for upward the least
    /// double at or above it, for downward the greatest at or below it, for toward zero the one
    /// toward zero. `scale` converts a double to the integer of the same units as `exact`.
    fn check<R: Rounding>(r: f64, exact: i128, scale: impl Fn(f64) -> i128, what: &str) {
        let up = match R::MODE {
            RoundingMode::Upward => true,
            RoundingMode::Downward => false,
            RoundingMode::TowardZero => exact < 0,
            RoundingMode::Nearest => unreachable!(),
        };
        if up {
            assert!(scale(r) >= exact, "{what}: {r:e} is below the exact value");
            assert!(
                scale(neighbor(r, false)) < exact,
                "{what}: {r:e} is not the least double at or above it"
            );
        } else {
            assert!(scale(r) <= exact, "{what}: {r:e} is above the exact value");
            assert!(
                scale(neighbor(r, true)) > exact,
                "{what}: {r:e} is not the greatest double at or below it"
            );
        }
    }

    /// `add`, `sub`, `mul` and `fm` round as the mode says, against exact integer arithmetic
    /// (operands in `[2^-4, 2^4)` with 53-bit significands: sums and fused products are integers
    /// in units of 2^-112, below 2^120).
    #[test]
    fn the_operations_round_in_each_directed_mode() {
        let mut rng = Rng(0x7369_6e70_6900_0002);
        let operand = |rng: &mut Rng| {
            let exponent = 1019 + rng.next() % 8; // 2^-4 .. 2^4
            let sign = (rng.next() & 1) << 63;
            f64::from_bits(sign | exponent << 52 | (rng.next() & ((1 << 52) - 1)))
        };
        // A double of the range as an integer of units of 2^-112 (its ulp is at least 2^-56).
        let wide = |x: f64| (x * b(0x46f0000000000000)) as i128; // 2^112
        for _ in 0..100_000 {
            let (x, y, z) = (operand(&mut rng), operand(&mut rng), operand(&mut rng));
            let sum = wide(x) + wide(y);
            let difference = wide(x) - wide(y);
            let (xs, ys) = (x * b(0x4370000000000000), y * b(0x4370000000000000)); // 2^56
            // The product in units of 2^-112 (x = xs 2^-56 and y = ys 2^-56, integers xs and ys).
            let product = (xs as i128) * (ys as i128);
            let fused = product + wide(z);
            macro_rules! each {
                ($mode:ty) => {
                    check::<$mode>(add::<$mode>(x, y), sum, wide, "add");
                    check::<$mode>(sub::<$mode>(x, y), difference, wide, "sub");
                    check::<$mode>(mul::<$mode>(x, y), product, wide, "mul");
                    check::<$mode>(fm::<$mode>(x, y, z), fused, wide, "fm");
                };
            }
            each!(Upward);
            each!(Downward);
            each!(TowardZero);
        }
    }
}
