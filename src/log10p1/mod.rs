// Correctly rounded log10(1+x) for binary64 values.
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
// ExNative translated this file into Rust from src/binary64/log10p1/log10p1.c of CORE-MATH at the pinned revision 2a0cf1c8ae22c36ac3e6877ecad88447d8b18b1d.
// Source map: `fast_two_sum` is lines 39-60, `a_mul` lines 529-532, `s_mul` lines 535-541, `d_mul` lines 544-549, `p_1` lines 555-570, `p_1a` lines 575-595 and `cr_log_fast` lines 600-668; `cr_log10p1_fast` is lines 1291-1413; `log10p1_with` is `cr_log10p1` (lines 1415-1472) with the mode of `fesetround` as the type `R`, and `log10p1` is `log10p1_with::<Nearest>`. The tables are in `tables.rs` (`_INVERSE`, `P`, `Pa`, `Pacc` and the exact arguments `T` and `U`), `log_tables.rs` (`_LOG_INV`), `exceptions.rs`, `exceptions_rnd.rs` and `hard.rs`, `dint_tables.rs` and `dint_log_tables.rs`; the accurate path (`cr_log10p1_accurate_small`, `cr_log10p1_accurate`, lines 725-1283) is in `accurate.rs`, its tiny range (`cr_log10p1_accurate_tiny`, lines 680-700) in `tiny.rs`, and the code from line 1478 on (`p_2`, `log_2`, `dint_tod`) in `dint_log.rs`, with `dint.h` in `dint.rs`. Rounding modes: the operations of the C that the mode decides are the rounding test of the fast path (the sums of `h`, `l` and the error bound, lines 1465-1467), the last sum of `dint_tod` and of the small range and the two sums of an exceptional case; everything else the C computes stays in round-to-nearest here, except the polynomial of the small range and the tiny range, which run in the mode operation by operation (`accurate.rs`, `tiny.rs`).

//! Correctly rounded log10(1+x) of a binary64 value, in each rounding mode.

mod accurate;
mod dint;
mod dint_log;
mod dint_log_tables;
mod dint_tables;
mod exceptions;
mod exceptions_rnd;
mod hard;
mod log_tables;
mod status;
mod tables;
mod tiny;

pub use status::log10p1_status;

use crate::b;
use crate::fma::fma;
use crate::nan::{DEFAULT_NAN, quieted};
use crate::rounding::{Rounding, c_test, round_pair_scaled};
use accurate::cr_log10p1_accurate;
use log_tables::LOG_INV;
use tables::{INVERSE, P, PA, T, U};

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

/// `INVLOG10H + INVLOG10L` is a double-double approximation of 1/log(10), with
/// | INVLOG10H + INVLOG10L - 1/log(10) | < 2^-111.051.
const INVLOG10H: f64 = b(0x3fdbcb7b1526e50e); // 0x1.bcb7b1526e50ep-2
const INVLOG10L: f64 = b(0x3c695355baaafad3); // 0x1.95355baaafad3p-57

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
    // BEGIN GENERATED CY from log10p1/log10p1.c cy (tools/tables)
    const CY: [f64; 2] = [b(0x3ff0000000000000), b(0x3fe0000000000000)];
    // END GENERATED CY
    // BEGIN GENERATED CM from log10p1/log10p1.c cm (tools/tables)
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

/// `cr_log10p1_fast`: given x > -1, a double-double approximation `(h, l)` of
/// log10(1+x) and a bound `err` on its error, as the C's return value: the
/// bound may be negative (it is added and subtracted in the rounding test).
/// For |x| < 2^-5 the bound is relative to `h`.
#[inline(always)]
fn cr_log10p1_fast(x: f64, e: i32) -> (f64, f64, f64) {
    if e < -5 {
        // e <= -6 thus |x| < 2^-5
        if e <= -918 {
            // For e <= -968, |x| might be as small as 2^-968, thus h=x/log(10)
            // might be in the binade [2^-970,2^-969), with ulp(h) = 2^-1022, and
            // if |l| < ulp(h), then l.ulp() might be smaller than 2^-1074; for
            // e <= -960, h might be as small as 0x1.bcbp-962, and the error
            // bound 0x1.d4p-62 * h might yield a spurious underflow; and the
            // d_mul() call might underflow for e <= -918. We defer all that to
            // the accurate path.
            return (0.0, 0.0, 1.0);
        }
        let (ph, lo) = p_1a(x);
        let (h, l) = fast_two_sum(x, ph);
        let l = l + lo;
        // from analyze_x_plus_p1a(rel=true,Xmax=2^-5.) in the accompanying file
        // log1p.sage, the relative error is bounded by 2^-61.14 with respect to
        // h; now we multiply h+l by 1/log(10)
        let (h, l) = d_mul(h, l, INVLOG10H, INVLOG10L);
        return (h, l, b(0x3c1d400000000000) * h); // 0x1.d4p-62 * h
    }

    // (xh,xl) <- 1+x
    let (xh, xl) = if x > 1.0 {
        if x < b(0x4340000000000000) {
            // 0x1p53
            fast_two_sum(x, 1.0)
        } else {
            // avoid spurious overflow in x + 1.0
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
    let c = if xh <= b(0x7fd0000000000000) {
        // 0x1p1022
        xl / xh
    } else {
        0.0 // avoid spurious underflow in xl / xh
    };
    let l = l + c;
    // now multiply h+l by 1/log(10)
    let (h, l) = d_mul(h, l, INVLOG10H, INVLOG10L);
    (h, l, b(0x3bb0a00000000000)) // 0x1.0ap-68
}

/// The correctly rounded log10(1+x) (`cr_log10p1` of CORE-MATH, in
/// round-to-nearest).
pub fn log10p1(x: f64) -> f64 {
    log10p1_with::<crate::Nearest>(x)
}

/// The correctly rounded log10(1+`x`) in the rounding mode `R`: the result of
/// CORE-MATH's `cr_log10p1` run under `fesetround` of that mode, bit for bit,
/// with the mode chosen by the type `R` ([`Nearest`](crate::Nearest),
/// [`Upward`](crate::Upward), [`Downward`](crate::Downward) or
/// [`TowardZero`](crate::TowardZero)) and never by the hardware.
///
/// The result is the double that mode rounds the exact log10(1+`x`) to.
/// `log10p1(+-0)` is `+-0`, `log10p1(-1)` is -inf, `log10p1(x)` for `x < -1`
/// (-inf included) is NaN, `log10p1(+inf)` is +inf, and the result is exact
/// (an integer) where 1+`x` is a power of two, in every mode.
#[inline]
pub fn log10p1_with<R: Rounding>(x: f64) -> f64 {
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

    // check x=10^n-1 for 1 <= n <= 15, where log10p1(x) is exact, and we
    // shouldn't raise the inexact flag: T[e] is zero if there is no value of
    // the form 10^n-1 in the range [2^e, 2^(e+1)), otherwise it is this
    // (unique) value, and U[e] is the integer n
    if (3..=49).contains(&e) && x == T[e as usize] {
        return U[e as usize] as f64;
    }

    // now x = m*2^e with 1 <= m < 2 (m = v.f) and -1074 <= e <= 1023
    let (h, l, err) = cr_log10p1_fast(x, e);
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
        None => cr_log10p1_accurate::<R>(x),
    }
}

#[cfg(test)]
mod tests {
    // Unit tests of `log10p1` that need no C: the tables against the mathematics
    // they stand for, the closed form of the tiny range against the C's own
    // arithmetic, the boundary of the tiny range against MPFR's answers, and the
    // reach of the accurate path.

    use super::exceptions::EXCEPTIONS;
    use super::exceptions_rnd::EXCEPTIONS_RND;
    use super::hard::HARD;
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

    /// The binary search of `cr_log10p1_accurate_small` needs the table sorted by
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
            let magnitude = case[0].abs();
            assert!((b(0x07b0000000000000)..b(0x3fa0000000000000)).contains(&magnitude));
            assert!((-1..=1).contains(&flag));
            // The rounded result is about x / log(10).
            assert!((case[1] / case[0] - std::f64::consts::LOG10_E).abs() < 0.05);
        }
    }

    /// The integer constant of the closed form is exactly `INVLOG10H + INVLOG10L`
    /// (the two doubles of the C), at the scale `2^-K`.
    #[test]
    fn the_tiny_constant_is_the_double_double_of_the_c() {
        let (h, eh) = significand(INVLOG10H);
        let (l, el) = significand(INVLOG10L);
        assert_eq!(K as i32, -el);
        assert_eq!(C_INT, (h << (eh - el)) + l);
    }

    /// `T[e]` is the argument `10^n - 1` in `[2^e, 2^(e+1))` (zero where there is none) and `U[e]`
    /// is its `n`: the table against the arithmetic, and the hard cases of the accurate path (the
    /// C's table repeats those arguments, and one more).
    #[test]
    fn the_tables_of_exact_arguments_are_ten_to_the_n_minus_one() {
        assert_eq!(T.len(), 50);
        assert_eq!(U.len(), 50);
        let mut found = 0;
        for n in 1..=15 {
            let x = 10u64.pow(n) - 1;
            let e = 63 - x.leading_zeros() as usize;
            assert_eq!(T[e], x as f64, "T[{e}]");
            assert_eq!(U[e], n as i32, "U[{e}]");
            found += 1;
        }
        assert_eq!(T.iter().filter(|&&x| x != 0.0).count(), found);
        assert_eq!(U.iter().filter(|&&n| n != 0).count(), found);
        // The hard cases: the exact arguments again (their sum is the integer), and
        // one more, 0x1.d01b2ef68a124p+763, whose result is a sum of two doubles.
        for case in HARD {
            if case[2] == 0.0 {
                let n = case[1] as u64;
                assert_eq!(case[0], (10u64.pow(n as u32) - 1) as f64);
            }
        }
        assert_eq!(HARD.iter().filter(|case| case[2] != 0.0).count(), 1);
    }

    /// `log10p1(10^n - 1) = n` for n from 1 to 15, in every mode.
    #[test]
    fn the_results_are_exact_where_one_plus_x_is_a_power_of_ten() {
        fn check<R: Rounding>() {
            for n in 1..=15 {
                let x = (10u64.pow(n) - 1) as f64;
                assert_eq!(log10p1_with::<R>(x), n as f64, "10^{n} - 1");
            }
        }
        check::<Nearest>();
        check::<Upward>();
        check::<Downward>();
        check::<TowardZero>();
    }

    /// The C's `cr_log10p1_accurate_tiny` as written, in round-to-nearest (every
    /// operation of it is one there), for a nonzero `x` whose result is in the closed form.
    fn tiny_as_the_c_writes_it(x: f64) -> f64 {
        let sx = x * b(0x4690000000000000);
        let (h, l) = s_mul(sx, INVLOG10H, INVLOG10L);
        let res = (h + l) * b(0x3950000000000000);
        let l = fma(-res, b(0x4690000000000000), h) + l;
        fma(l, b(0x3950000000000000), res)
    }

    /// For every argument tried (subnormals and the doubles up to 2^-1020), the closed form is
    /// the C's arithmetic in round-to-nearest: the least ones, the neighborhood of the largest,
    /// and a random sample.
    #[test]
    fn the_emulation_of_the_tiny_range_is_the_arithmetic_of_the_c_in_nearest() {
        let mut rng = Rng(0x6c6f_6732_7031_0001);
        let mut bits: Vec<u64> = (1..=300_000).collect();
        bits.extend((0..300_000).map(|n| 0x002f_ffff_ffff_ffff - n));
        bits.extend((0..600_000).map(|_| rng.next() & 0x002f_ffff_ffff_ffff));
        bits.extend((0..100_000).map(|n| 0x0022_6bb1_bbb5_5515 - 50_000 + n));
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

    const TINY_LIMIT: f64 = b(0x1c70000000000000); // 2^-900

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
            let field = 1 + rng.next() % (0x7b - 1);
            (field << 52) | (rng.next() & 0x000f_ffff_ffff_ffff)
        }));
        bits.extend((0..100_000).map(|n| 0x000b_1721_7f7d_1cf8 - 50_000 + n));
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

    /// The argument where the exact result is just below 2^-1022 (0.444 of the least subnormal
    /// below it) and the next one, where it is just above (0.425), with MPFR's results in each mode
    /// (tests/mpfr/logp1.c, nearest, upward, downward, toward zero).
    #[test]
    fn the_results_at_the_least_normal_are_mpfrs() {
        let below = b(0x00226bb1bbb55515);
        let above = b(0x00226bb1bbb55516);
        let results = |x: f64| {
            [
                log10p1_with::<Nearest>(x).to_bits(),
                log10p1_with::<Upward>(x).to_bits(),
                log10p1_with::<Downward>(x).to_bits(),
                log10p1_with::<TowardZero>(x).to_bits(),
            ]
        };
        assert_eq!(
            results(below),
            [
                0x0010_0000_0000_0000,
                0x0010_0000_0000_0000,
                0x000f_ffff_ffff_ffff,
                0x000f_ffff_ffff_ffff
            ]
        );
        assert_eq!(
            results(above),
            [
                0x0010_0000_0000_0000,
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
}
