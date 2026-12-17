// Correctly rounded log2(1+x) for binary64 values.
//
// Copyright (c) 2022-2025 INRIA and CERN.
// Authors: Paul Zimmermann and Tom Hubrecht.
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
// ExNative translated this file into Rust from src/binary64/log2p1/log2p1.c of CORE-MATH at the pinned revision 2a0cf1c8ae22c36ac3e6877ecad88447d8b18b1d.
// Source map: `fast_two_sum` is lines 552-573, `a_mul` lines 1042-1045, `s_mul` lines 1048-1054, `d_mul` lines 1057-1062, `p_1` lines 1068-1083, `p_1a` lines 1088-1108 and `cr_log_fast` lines 1113-1180; `cr_log2p1_fast` is lines 1870-1990; `log2p1_with` is `cr_log2p1` (lines 1993-2057) with the mode of `fesetround` as the type `R`, and `log2p1` is `log2p1_with::<Nearest>`. The tables are in `tables.rs` (`_INVERSE`, `P`, `Pa`, `Pacc` and the exact arguments `T`), `log_tables.rs` (`_LOG_INV`), `exceptions.rs` and `exceptions_rnd.rs`, `dint_tables.rs` and `dint_log_tables.rs`; the accurate path (`cr_log2p1_accurate_small`, `cr_log2p1_accurate`, lines 1244-1862) is in `accurate.rs`, its tiny range (`cr_log2p1_accurate_tiny`, lines 1192-1219) in `tiny.rs`, and the code from line 2063 on (`p_2`, `log_2`, `dint_tod`) in `dint_log.rs`, with `dint_log2p1.h` in `dint.rs`. Rounding modes: the operations of the C that the mode decides are the rounding test of the fast path (the sums of `h`, `l` and the error bound, lines 2052-2054), the last sum of `dint_tod` and of the small range, the two sums of an exceptional case and the value returned for a power of two (line 1850); everything else the C computes stays in round-to-nearest here, except the polynomial of the small range and the tiny range, which run in the mode operation by operation (`accurate.rs`, `tiny.rs`).

//! Correctly rounded log2(1+x) of a binary64 value, in each rounding mode.

mod accurate;
mod dint;
mod dint_log;
mod dint_log_tables;
mod dint_tables;
mod exceptions;
mod exceptions_rnd;
mod log_tables;
mod status;
mod tables;
mod tiny;

pub use status::log2p1_status;

use crate::b;
use crate::fma::fma;
use crate::nan::{DEFAULT_NAN, quieted};
use crate::rounding::{Rounding, c_test, round_pair_scaled};
use accurate::cr_log2p1_accurate;
use log_tables::LOG_INV;
use tables::{INVERSE, P, PA, T};

/// `fast_two_sum` of CORE-MATH: `hi + lo` is `a + b` exactly for |a| >= |b|
/// in round-to-nearest.
#[inline(always)]
fn fast_two_sum(a: f64, b: f64) -> (f64, f64) {
    let hi = a + b;
    let e = hi - a; // exact
    (hi, b - e) // exact
}

/// `a_mul`: `hi + lo` is `a * b` exactly.
#[inline(always)]
fn a_mul(a: f64, b: f64) -> (f64, f64) {
    let hi = a * b;
    (hi, fma(a, b, -hi))
}

/// `s_mul`: the product `a * (bh + bl)` as a double-double (round-to-nearest; the
/// code runs `s_mul_in`, and tests use this as the C's plain arithmetic).
#[cfg(test)]
#[inline(always)]
fn s_mul(a: f64, bh: f64, bl: f64) -> (f64, f64) {
    let (hi, s) = a_mul(a, bh); // exact
    (hi, fma(a, bl, s))
}

/// `d_mul`: `(ah + al) * (bh + bl) - (al * bl)`.
#[inline(always)]
fn d_mul(ah: f64, al: f64, bh: f64, bl: f64) -> (f64, f64) {
    let (hi, lo) = a_mul(ah, bh);
    let lo = fma(ah, bl, lo);
    (hi, fma(al, bh, lo))
}

/// `INVLOG2H + INVLOG2L` is a double-double approximation of 1/log(2), with
/// | INVLOG2H + INVLOG2L - 1/log(2) | < 2^-109.53.
const INVLOG2H: f64 = b(0x3ff71547652b82fe); // 0x1.71547652b82fep+0
const INVLOG2L: f64 = b(0x3c7777d0ffda0d24); // 0x1.777d0ffda0d24p-56

/// `p_1`: a double-double approximation `(h, l)` of log(z)-z for
/// |z| < 0.00212097167968735, with absolute error bounded by 2^-78.25.
#[inline(always)]
fn p_1(z: f64) -> (f64, f64) {
    let (z2h, z2l) = a_mul(z, z); // exact: z2h+z2l = z*z
    let p56 = fma(P[6], z, P[5]);
    let p34 = fma(P[4], z, P[3]);
    let mut ph = fma(p56, z2h, p34);
    // ph approximates P[3]+P[4]*z+P[5]*z^2+P[6]*z^3
    ph = fma(ph, z, P[2]);
    // ph approximates P[2]+P[3]*z+P[4]*z^2+P[5]*z^3+P[6]*z^4
    ph *= z2h;
    // ph approximates P[2]*z^2+P[3]*z^3+P[4]*z^4+P[5]*z^5+P[6]*z^6
    let (h, l) = fast_two_sum(-0.5 * z2h, ph * z);
    (h, l + -0.5 * z2l)
}

/// `p_1a`: a double-double approximation `(h, l)` of log(z)-z for |z| < 0.03125,
/// with absolute error bounded by 2^-67.14.
#[inline(always)]
fn p_1a(z: f64) -> (f64, f64) {
    let (z2h, z2l) = if z.abs() >= b(0x3000000000000000) {
        // 0x1p-255
        a_mul(z, z)
    } else {
        // avoid spurious underflow
        (0.0, 0.0)
    };
    let z4h = z2h * z2h;
    let p910 = fma(PA[10], z, PA[9]);
    let p78 = fma(PA[8], z, PA[7]);
    let p56 = fma(PA[6], z, PA[5]);
    let p34 = fma(PA[4], z, PA[3]);
    let p710 = fma(p910, z2h, p78);
    let p36 = fma(p56, z2h, p34);
    let mut ph = fma(p710, z4h, p36);
    ph = fma(ph, z, PA[2]);
    ph *= z2h;
    let (h, l) = fast_two_sum(-0.5 * z2h, ph * z);
    (h, l + -0.5 * z2l)
}

/// `cr_log_fast`: given 1 <= x < 2, where x = `v` as a double, a
/// double-double approximation `(h, l)` of log(2^e*x), with absolute error
/// bounded by 2^-69.99.
#[inline(always)]
fn cr_log_fast(e: i32, v: u64) -> (f64, f64) {
    let m = 0x10000000000000 + (v & 0xfffffffffffff);
    // x = m/2^52
    // if x > sqrt(2), we divide it by 2 to avoid cancellation
    let c = (m >= 0x16a09e667f3bcd) as usize;
    let e = e + c as i32; // now -1074 <= e <= 1024
    // BEGIN GENERATED CY from log2p1/log2p1.c cy (tools/tables)
    const CY: [f64; 2] = [b(0x3ff0000000000000), b(0x3fe0000000000000)];
    // END GENERATED CY
    // BEGIN GENERATED CM from log2p1/log2p1.c cm (tools/tables)
    const CM: [u64; 2] = [43, 44];
    // END GENERATED CM

    let i = (m >> CM[c]) as usize;
    let y = b(v) * CY[c];
    const OFFSET: usize = 362;
    let r = INVERSE[i - OFFSET];
    let l1 = LOG_INV[i - OFFSET][0];
    let l2 = LOG_INV[i - OFFSET][1];
    let z = fma(r, y, -1.0); // exact
    // evaluate P(z), for |z| < 0.00212097167968735
    let (ph, pl) = p_1(z);

    // Add e*log(2) to (h,l), where -1074 <= e <= 1023, thus e has at most
    // 11 bits. log2_h is an integer multiple of 2^-42, so that e*log2_h
    // is exact.
    const LOG2_H: f64 = b(0x3fe62e42fefa3800); // 0x1.62e42fefa38p-1
    const LOG2_L: f64 = b(0x3d2ef35793c76730); // 0x1.ef35793c7673p-45

    // e, exactly, from the bits of 2^52 + (e + 1075), not `e as f64`. Measured (log10p1, one core): with
    // the conversion instruction the directed modes took 22 ns per call against 11 ns for round-to-nearest, and
    // 12 ns with this form; why (a false dependency of the conversion on a register left by the caller) is
    // argued, not shown.
    let ee = b(0x4330000000000000 | (e + 1075) as u64) - b(0x4330000000000433);
    let (h, l) = fast_two_sum(fma(ee, LOG2_H, l1), z);
    // add ph + pl + l2 to l
    let l = ph + (l + (l2 + pl));
    let l = fma(ee, LOG2_L, l);
    (h, l)
}

/// `cr_log2p1_fast`: given x > -1, a double-double approximation `(h, l)` of
/// log2(1+x) and a bound `err` on its error, as the C's return value: the
/// bound may be negative (it is added and subtracted in the rounding test).
/// For |x| < 2^-5 the bound is relative to `h`.
#[inline(always)]
fn cr_log2p1_fast(x: f64, e: i32) -> (f64, f64, f64) {
    if e < -5 {
        // e <= -6 thus |x| < 2^-5
        if e <= -920 {
            // For e <= -969, |x| might be as small as 2^-969, thus h=x/log(2)
            // might be in the binade [2^-969,2^-968), with ulp(h) = 2^-1021, and
            // if |l| < ulp(h), then l.ulp() might be smaller than 2^-1074. We defer
            // that case to the accurate path.
            return (0.0, 0.0, 1.0);
        }
        let (ph, lo) = p_1a(x);
        let (h, l) = fast_two_sum(x, ph);
        let l = l + lo;
        // from analyze_x_plus_p1a(rel=true,Xmax=2^-5.) in the accompanying file
        // log1p.sage, the relative error is bounded by 2^-61.14 with respect to
        // h; now we multiply h+l by 1/log(2)
        let (h, l) = d_mul(h, l, INVLOG2H, INVLOG2L);
        return (h, l, b(0x3c1d400000000000) * h); // 0x1.d4p-62 * h
    }

    // (xh,xl) <- 1+x
    let (xh, xl) = if x > 1.0 {
        if x < b(0x7fefffffffffffff) {
            // 0x1.fffffffffffffp+1023
            fast_two_sum(x, 1.0)
        } else {
            // avoid spurious overflow for RNDU
            (x, 1.0)
        }
    } else {
        fast_two_sum(1.0, x)
    };

    let vb = xh.to_bits();
    let e = (vb >> 52) as i32 - 0x3ff;
    let v = (0x3ffu64 << 52) | (vb & 0xfffffffffffff);
    let (h, l) = cr_log_fast(e, v);

    // log(xh+xl) = log(xh) + log(1+xl/xh)
    let c = if xh <= b(0x7fd0000000000000) || xl.abs() >= 4.0 {
        // 0x1p1022
        xl / xh
    } else {
        0.0 // avoid spurious underflow
    };
    let l = l + c;
    // now multiply h+l by 1/log(2)
    let (h, l) = d_mul(h, l, INVLOG2H, INVLOG2L);
    (h, l, b(0x3bb2300000000000)) // 0x1.23p-68
}

/// The correctly rounded log2(1+x) (`cr_log2p1` of CORE-MATH, in
/// round-to-nearest).
pub fn log2p1(x: f64) -> f64 {
    log2p1_with::<crate::Nearest>(x)
}

/// The correctly rounded log2(1+`x`) in the rounding mode `R`: the result of
/// CORE-MATH's `cr_log2p1` run under `fesetround` of that mode, bit for bit,
/// with the mode chosen by the type `R` ([`Nearest`](crate::Nearest),
/// [`Upward`](crate::Upward), [`Downward`](crate::Downward) or
/// [`TowardZero`](crate::TowardZero)) and never by the hardware.
///
/// The result is the double that mode rounds the exact log2(1+`x`) to.
/// `log2p1(+-0)` is `+-0`, `log2p1(-1)` is -inf, `log2p1(x)` for `x < -1`
/// (-inf included) is NaN, `log2p1(+inf)` is +inf, and the result is exact
/// (an integer) where 1+`x` is a power of two, in every mode.
#[inline]
pub fn log2p1_with<R: Rounding>(x: f64) -> f64 {
    let v = x.to_bits();
    let e = ((v >> 52) & 0x7ff) as i32 - 0x3ff;
    if e == 0x400 || x == 0.0 || x <= -1.0 {
        // case NaN/Inf, +/-0 or x <= -1
        if e == 0x400 && x != f64::NEG_INFINITY {
            // NaN or +Inf
            return if x.is_nan() { quieted(x) } else { x };
        }
        if x <= -1.0 {
            // log2p(x<-1) is NaN, log2p(-1) is -Inf and raises DivByZero
            if x < -1.0 {
                return DEFAULT_NAN;
            }
            return f64::NEG_INFINITY;
        }
        return x + x; // +/-0
    }

    // now x > -1

    // check x=2^n-1 for 0 <= n <= 53, where log2p1(x) is exact, and we
    // shouldn't raise the inexact flag: T[e]=2^(e+1)-1 is the unique value
    // of that form in the interval [2^e, 2^(e+1))
    if (0..=52).contains(&e) && x == T[e as usize] {
        return (e + 1) as f64;
    }

    // For x=2^k-1, -53 <= k <= -1, log2p1(x) = k is also exact.
    // (`e == -1 && x < 0.0` is the sign bit and the exponent field 0x3fe of the
    // bits, one comparison: the two tests kept apart mispredicted on the arguments of
    // [0.5, 1) of a benchmark's domain.)
    if v >> 52 == 0xbfe {
        // -1 < x <= -1/2
        let w = (1.0 + x).to_bits(); // 1+x is exact
        if w << 12 == 0 {
            // 1+x = 2^k
            return ((w >> 52) as i32 - 0x3ff) as f64;
        }
    }

    // now x = m*2^e with 1 <= m < 2 (m = v.f) and -1074 <= e <= 1023
    let (h, l, err) = cr_log2p1_fast(x, e);
    if let Some(result) = round_pair_scaled::<R>(h, l, err.abs()) {
        return result;
    }
    // The C's own test, as the C runs it, where `round_pair_scaled` declined.
    declined::<R>(x, h, l, err)
}

/// What `round_pair_scaled` could not settle: the C's own rounding test of the fast path, in the mode
/// (`c_test`), and the accurate path where that fails too. Out of line, so that the code of the
/// common case stays small.
#[inline(never)]
#[cold]
fn declined<R: Rounding>(x: f64, h: f64, l: f64, err: f64) -> f64 {
    match c_test::<R>(h, l, err) {
        Some(result) => result,
        None => cr_log2p1_accurate::<R>(x),
    }
}

#[cfg(test)]
mod tests {
    // Unit tests of `log2p1` that need no C: the tables against the mathematics
    // they stand for, the closed form of the tiny range against the C's own
    // arithmetic, the boundary of the tiny range against MPFR's answers, and the
    // reach of the accurate path.

    use super::exceptions::EXCEPTIONS;
    use super::exceptions_rnd::EXCEPTIONS_RND;
    use super::tiny::{C_INT, K, shortcut, tiny};
    use super::*;
    use crate::rounding::{Downward, Nearest, TowardZero, Upward};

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

    /// The integer significand and the exponent of a positive normal double.
    fn significand(x: f64) -> (u128, i32) {
        let bits = x.to_bits();
        (
            ((bits & ((1 << 52) - 1)) | (1 << 52)) as u128,
            ((bits >> 52) & 0x7ff) as i32 - 1075,
        )
    }

    /// The binary search of `cr_log2p1_accurate_small` needs the table sorted by
    /// argument, every argument in the range of the polynomial, and a rounding
    /// flag for each.
    #[test]
    fn the_exceptional_cases_are_sorted_and_in_range() {
        assert_eq!(EXCEPTIONS.len(), EXCEPTIONS_RND.len());
        for pair in EXCEPTIONS.windows(2) {
            assert!(
                pair[0][0] < pair[1][0],
                "{:e} is not below {:e}",
                pair[0][0],
                pair[1][0]
            );
        }
        for (case, &flag) in EXCEPTIONS.iter().zip(&EXCEPTIONS_RND) {
            // Four entries (|x| about 2^-106) lie below 2^-105, where the C's accurate path
            // takes its tiny branch before it reads the table: they are never read, and
            // the port gives the results of MPFR there (the oracle's worst cases).
            let magnitude = case[0].abs();
            assert!((b(0x3940000000000000)..b(0x3fa0000000000000)).contains(&magnitude));
            assert!((-1..=1).contains(&flag));
            // The rounded result is about x / log(2).
            assert!((case[1] / case[0] - std::f64::consts::LOG2_E).abs() < 0.05);
        }
    }

    /// The integer constant of the closed form is exactly `INVLOG2H + INVLOG2L`
    /// (the two doubles of the C), at the scale `2^-K`.
    #[test]
    fn the_tiny_constant_is_the_double_double_of_the_c() {
        let (h, eh) = significand(INVLOG2H);
        let (l, el) = significand(INVLOG2L);
        assert_eq!(K as i32, -el);
        assert_eq!(C_INT, (h << (eh - el)) + l);
    }

    /// The values the tests below call: `T[e]` is `2^(e+1) - 1`, the one argument
    /// of its binade whose result is exact.
    #[test]
    fn the_table_of_exact_arguments_is_two_to_the_n_minus_one() {
        for (e, &x) in T.iter().enumerate() {
            assert_eq!(x, ((1u64 << (e + 1)) - 1) as f64, "T[{e}]");
            assert_eq!((x.to_bits() >> 52) as usize, 0x3ff + e);
        }
        assert_eq!(T.len(), 53);
    }

    /// `log2p1(2^n - 1) = n` and `log2p1(2^-k - 1) = -k`, in every mode.
    #[test]
    fn the_results_are_exact_where_one_plus_x_is_a_power_of_two() {
        fn check<R: Rounding>() {
            for n in 1..=53 {
                let x = ((1u64 << n) - 1) as f64;
                assert_eq!(log2p1_with::<R>(x), n as f64, "2^{n} - 1");
            }
            for k in 1..=53 {
                let x = -1.0 + 0.5f64.powi(k);
                assert_eq!(log2p1_with::<R>(x), -k as f64, "2^-{k} - 1");
            }
        }
        check::<Nearest>();
        check::<Upward>();
        check::<Downward>();
        check::<TowardZero>();
    }

    /// The C's `cr_log2p1_accurate_tiny` as written, in round-to-nearest (every
    /// operation of it is one there), for a nonzero subnormal `x`.
    fn tiny_as_the_c_writes_it(x: f64) -> f64 {
        if x.abs() == f64::from_bits(0x0002c316a14459d8) {
            let c = b(0x0003fc1ce8b1583f);
            return if x > 0.0 { c } else { -c };
        }
        let sx = x * b(0x4690000000000000);
        let (h, l) = s_mul(sx, INVLOG2H, INVLOG2L);
        let res = (h + l) * b(0x3950000000000000);
        let l = fma(-res, b(0x4690000000000000), h) + l;
        fma(l, b(0x3950000000000000), res)
    }

    /// For every subnormal argument tried, `tiny` is the C's arithmetic
    /// in round-to-nearest: the least ones, the neighborhood of the largest, and a
    /// random sample.
    #[test]
    fn the_emulation_of_the_tiny_range_is_the_arithmetic_of_the_c_in_nearest() {
        let mut rng = Rng(0x6c6f_6732_7031_0001);
        let mut bits: Vec<u64> = (1..=300_000).collect();
        bits.extend((0..300_000).map(|n| 0x000f_ffff_ffff_ffff - n));
        bits.extend((0..600_000).map(|_| rng.next() & 0x000f_ffff_ffff_ffff));
        bits.extend((0..100_000).map(|n| 0x000b_1721_7f7d_1cf8 - 50_000 + n));
        for bits in bits {
            for x in [f64::from_bits(bits), -f64::from_bits(bits)] {
                if x == 0.0 {
                    continue;
                }
                assert_eq!(
                    tiny::<Nearest>(x).to_bits(),
                    tiny_as_the_c_writes_it(x).to_bits(),
                    "x = {:#018x}",
                    x.to_bits()
                );
            }
        }
    }

    const TINY_LIMIT: f64 = b(0x3960000000000000); // 2^-105

    /// In each of the four modes, `tiny` (the C's operations one by one, with
    /// the helpers) gives the result the exact position of the product gives
    /// (`shortcut`, the closed form this port used before the emulation): for
    /// subnormal arguments (the least ones, the neighborhood of the largest, a random
    /// sample, and the arguments around the least normal result), and for
    /// random normal arguments of the whole range, both signs.
    #[test]
    fn the_emulation_of_the_tiny_range_is_the_exact_rounding_in_every_mode() {
        fn agree<R: Rounding>(x: f64) {
            assert_eq!(
                tiny::<R>(x).to_bits(),
                shortcut::<R>(x).to_bits(),
                "x = {:#018x}",
                x.to_bits()
            );
        }
        let mut rng = Rng(0x6c6f_6732_7031_0002);
        let mut bits: Vec<u64> = (1..=100_000).collect();
        bits.extend((0..100_000).map(|n| 0x000f_ffff_ffff_ffff - n));
        bits.extend((0..200_000).map(|_| rng.next() & 0x000f_ffff_ffff_ffff));
        bits.extend((0..100_000).map(|_| {
            let field = 1 + rng.next() % (0x396 - 1);
            (field << 52) | (rng.next() & 0x000f_ffff_ffff_ffff)
        }));
        bits.extend((0..100_000).map(|n| 0x000b_1721_7f7d_1cf8 - 50_000 + n));
        // the value the C special-cases, and its neighbors
        bits.extend((0..=64).map(|n| 0x0002_c316_a144_59d8 - 32 + n));
        bits.extend((0..100_000).map(|n| 0x0022_6bb1_bbb5_5515 - 50_000 + n));
        for bits in bits {
            for x in [f64::from_bits(bits), -f64::from_bits(bits)] {
                if x == 0.0 || x.abs() >= TINY_LIMIT {
                    continue;
                }
                agree::<Nearest>(x);
                agree::<Upward>(x);
                agree::<Downward>(x);
                agree::<TowardZero>(x);
            }
        }
    }

    /// The accurate path's `(xh, xl) = 1 + x` is the C's `fast_two_sum` in the mode: in a directed
    /// mode `xh` is the sum rounded there and `xl` is `x - (xh - 1)` (or `1 - (xh - x)`), which is
    /// not always `1 + x - xh` (the C's comment: "hi + lo = a + b exactly for rounding to nearest").
    /// For 1.25 + 2^-54, upward, the split is 1.25 + 2^-52 and 2^-54 - 2^-52; in the other modes it
    /// is 1.25 and 2^-54. The same for 1 + 2^-52 (the other branch, x > 1, a tie that rounds to
    /// even in round-to-nearest): upward 2 + 2^-51 and 2^-52 - 2^-51, otherwise 2 and 2^-52.
    #[test]
    fn the_accurate_path_splits_one_plus_x_as_the_c_does_in_the_mode() {
        use super::accurate::one_plus_x;
        let p = |k: u64| b((0x3ff - k) << 52); // 2^-k
        for (x, sum, lo, ulp) in [
            (0.25 + p(54), 1.25, p(54), p(52)),
            (1.0 + p(52), 2.0, p(52), p(51)),
        ] {
            assert_eq!(one_plus_x::<Nearest>(x), (sum, lo), "{x:e} nearest");
            assert_eq!(one_plus_x::<Downward>(x), (sum, lo), "{x:e} downward");
            assert_eq!(one_plus_x::<TowardZero>(x), (sum, lo), "{x:e} toward zero");
            assert_eq!(
                one_plus_x::<Upward>(x),
                (sum + ulp, lo - ulp),
                "{x:e} upward"
            );
        }
    }

    /// The argument where the exact result is just below 2^-1022 (0.872 of the
    /// least subnormal below it) and the next one, where it is just above (0.571),
    /// with MPFR's results in each mode (tests/mpfr/logp1.c, nearest, upward,
    /// downward, toward zero).
    #[test]
    fn the_results_at_the_least_normal_are_mpfrs() {
        let below = b(0x000b17217f7d1cf7);
        let above = b(0x000b17217f7d1cf8);
        let results = |x: f64| {
            [
                log2p1_with::<Nearest>(x).to_bits(),
                log2p1_with::<Upward>(x).to_bits(),
                log2p1_with::<Downward>(x).to_bits(),
                log2p1_with::<TowardZero>(x).to_bits(),
            ]
        };
        assert_eq!(
            results(below),
            [
                0x000f_ffff_ffff_ffff,
                0x0010_0000_0000_0000,
                0x000f_ffff_ffff_ffff,
                0x000f_ffff_ffff_ffff
            ]
        );
        assert_eq!(
            results(above),
            [
                0x0010_0000_0000_0001,
                0x0010_0000_0000_0001,
                0x0010_0000_0000_0000,
                0x0010_0000_0000_0000
            ]
        );
        // The negative arguments mirror them, upward and downward exchanged.
        let flip = |bits: [u64; 4]| {
            [
                bits[0] | 1 << 63,
                bits[2] | 1 << 63,
                bits[1] | 1 << 63,
                bits[3] | 1 << 63,
            ]
        };
        assert_eq!(results(-below), flip(results(below)));
        assert_eq!(results(-above), flip(results(above)));
    }

    /// The C's accurate path treats a power of two as an exact argument only
    /// with the argument's sign bit counted in its exponent (`t.u >> 52`): for
    /// -2^-k it would return garbage. It cannot be reached: the fast path's own
    /// test decides for each of the four such arguments of the range (|x| >= 2^-5
    /// and |x| < 1/2) in every mode.
    #[test]
    fn the_fast_path_decides_the_negative_powers_of_two_of_the_accurate_path() {
        fn decided<R: Rounding>(x: f64) -> bool {
            let e = ((x.to_bits() >> 52) & 0x7ff) as i32 - 0x3ff;
            let (h, l, err) = cr_log2p1_fast(x, e);
            c_test::<R>(h, l, err).is_some()
        }
        for k in 2..=5 {
            let x = -0.5f64.powi(k);
            assert!(decided::<Nearest>(x), "-2^-{k}, nearest");
            assert!(decided::<Upward>(x), "-2^-{k}, upward");
            assert!(decided::<Downward>(x), "-2^-{k}, downward");
            assert!(decided::<TowardZero>(x), "-2^-{k}, toward zero");
        }
    }
}
