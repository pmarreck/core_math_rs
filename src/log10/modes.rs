//  Correctly rounded base-10 logarithm of binary64 values.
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
// ExNative translated this file into Rust from src/binary64/log10/log10.c of CORE-MATH at the pinned revision 4531625f19bbc37c122cb3a6d3084c00db98a70a.
// Source map: `log10_in` is `cr_log10` (lines 689-749) with the mode of `fesetround` as the type `R`; its fast path `cr_log10_fast` (lines 533-668) and its exact case (the table `pow10`) are called as in `mod.rs`. Rounding modes: the operations of those functions whose result depends on the hardware mode are the rounding test of the fast path (the sums of `h`, `l` and the error bound) and the final sum of `dint_tod`, in `accurate.rs`; everything else the C computes stays in round-to-nearest here.

//! `log10` in the directed rounding modes (and the generic body for any
//! mode): the fast path in round-to-nearest, with its rounding test in the
//! mode.

use super::accurate::cr_log10_accurate_with;
use super::{ERR, exact_power_of_ten, fast_approximate};
use crate::b;
use crate::nan::{DEFAULT_NAN, quieted};
use crate::rounding::{Rounding, round_pair_scaled, round_sum};

/// The cases of `cr_log10` that are not a positive normal argument: a NaN or
/// an infinity, a negative argument, a zero. `None` for a positive subnormal.
/// The same in every mode (exact results, or no result).
#[inline(always)]
fn special(x: f64, e: i32) -> Option<f64> {
    const MINF: u64 = 0xfffu64 << 52;
    if e == 0x400 || (e == 0xc00 && x != b(MINF)) {
        // +Inf or NaN
        return Some(quieted(x));
    }
    if x <= 0.0 {
        // f(x<0) is NaN, f(+/-0) is -Inf and raises DivByZero
        if x < 0.0 {
            return Some(DEFAULT_NAN); // x < 0
        }
        return Some(f64::NEG_INFINITY);
    }
    None
}

/// The body of `cr_log10` in the mode `R`, with the mode folded away.
///
/// The fast path computes `h + l` in round-to-nearest, as in the plain
/// function: CORE-MATH's error bound for it holds in every mode, so it holds
/// there. The C's rounding test, which rounds `h + (l - err)` and `h + (l +
/// err)` in the mode and returns the result when they agree, is
/// `round_pair_scaled`, and where that cannot tell, the C's own test with the
/// mode's sums. 10^n for 0 <= n <= 22 is the C's exact case, an integer in
/// every mode. The accurate path is exact integer arithmetic but for its
/// last sum (`cr_log10_accurate_with`).
#[inline(always)]
pub(super) fn log10_in<R: Rounding>(x: f64) -> f64 {
    let mut v = x.to_bits();
    // The C's `int e = (v.u >> 52) - 0x3ff`: the 64-bit difference truncated to int.
    let mut e = (v >> 52).wrapping_sub(0x3ff) as i32;
    if e >= 0x400 || e == -0x3ff {
        // x <= 0 or NaN/Inf or subnormal
        if let Some(result) = special(x, e) {
            return result;
        }
        // e is always -0x3ff here (subnormal case)
        v = (x * b(0x4330000000000000)).to_bits(); // 0x1p52
        e = (v >> 52).wrapping_sub(0x3ff).wrapping_sub(52) as i32;
    }
    // log10(1) = +0 is the first of the exact cases, in every mode.
    if let Some(n) = exact_power_of_ten(e, v) {
        return n;
    }
    let (h, l) = fast_approximate(e, v);
    if let Some(result) = round_pair_scaled::<R>(h, l, ERR) {
        return result;
    }
    c_test::<R>(x, h, l)
}

/// The C's own test of the fast path in the mode, and the accurate path: what
/// `round_pair_scaled` could not settle (about 1 call in 1000). Out of line,
/// so that the code of the common case stays small.
#[inline(never)]
#[cold]
fn c_test<R: Rounding>(x: f64, h: f64, l: f64) -> f64 {
    let left = round_sum::<R>(h, round_sum::<R>(l, -ERR));
    let right = round_sum::<R>(h, round_sum::<R>(l, ERR));
    if left == right {
        return left;
    }
    cr_log10_accurate_with::<R>(x)
}

#[cfg(test)]
mod tests {
    //! `log10_with` in the directed modes against references that do not
    //! share its decision: the exact results, the four results of one
    //! argument (the two doubles around log10(x)), and the accurate path run
    //! on its own.

    use super::*;
    use crate::log10::log10_with;
    use crate::nan::DEFAULT_NAN;
    use crate::rounding::{Downward, Nearest, TowardZero, Upward};

    /// A splitmix64 generator, for fixed pseudo-random inputs.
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

    /// 10^n for 0 <= n <= 22: each is exactly a double, and so is the product
    /// of each by 10 up to the last (not the port's table).
    fn powers() -> Vec<f64> {
        let mut power = 1.0;
        (0..=22)
            .map(|_| {
                let current = power;
                power *= 10.0;
                current
            })
            .collect()
    }

    /// Arguments for the comparisons: any positive finite double (subnormals
    /// included), and the doubles within a few places of a power of ten or of
    /// a power of two, where the logarithm is near an integer.
    fn arguments(count: usize) -> Vec<f64> {
        let mut rng = Rng(13);
        let mut xs = Vec::new();
        let powers = powers();
        for _ in 0..count {
            let bits = rng.next() & (!0u64 >> 1);
            if bits < 0x7ff0_0000_0000_0000 && bits != 0 {
                xs.push(f64::from_bits(bits));
            }
            let p = powers[(rng.next() % 23) as usize].to_bits();
            let delta = (rng.next() % 9) as i64 - 4;
            xs.push(f64::from_bits(p.wrapping_add(delta as u64)));
        }
        xs
    }

    #[test]
    fn a_power_of_ten_gives_its_exponent_in_every_mode() {
        for (n, x) in powers().into_iter().enumerate() {
            let expected = n as f64;
            assert_eq!(
                log10_with::<Nearest>(x).to_bits(),
                expected.to_bits(),
                "10^{n}"
            );
            assert_eq!(
                log10_with::<Upward>(x).to_bits(),
                expected.to_bits(),
                "10^{n}"
            );
            assert_eq!(
                log10_with::<Downward>(x).to_bits(),
                expected.to_bits(),
                "10^{n}"
            );
            assert_eq!(
                log10_with::<TowardZero>(x).to_bits(),
                expected.to_bits(),
                "10^{n}"
            );
        }
    }

    #[test]
    fn log10_of_one_is_positive_zero_in_every_mode() {
        for result in [
            log10_with::<Nearest>(1.0),
            log10_with::<Upward>(1.0),
            log10_with::<Downward>(1.0),
            log10_with::<TowardZero>(1.0),
        ] {
            assert_eq!(result.to_bits(), 0);
        }
    }

    #[test]
    fn the_four_modes_bracket_the_exact_logarithm() {
        let powers = powers();
        for x in arguments(150_000) {
            if powers.contains(&x) {
                continue;
            }
            let (up, down) = (log10_with::<Upward>(x), log10_with::<Downward>(x));
            let (nearest, zero) = (log10_with::<Nearest>(x), log10_with::<TowardZero>(x));
            // The result is not exact: the two doubles around it, adjacent.
            let adjacent = if down < 0.0 {
                down.to_bits() - 1 == up.to_bits()
            } else {
                down.to_bits() + 1 == up.to_bits()
            };
            assert!(down < up && adjacent, "log10({x:e}): {down:e} {up:e}");
            assert!(nearest == down || nearest == up, "log10({x:e})");
            // Toward zero is downward for a positive logarithm (x > 1).
            let toward = if x > 1.0 { down } else { up };
            assert_eq!(zero.to_bits(), toward.to_bits(), "log10({x:e})");
        }
    }

    /// The decision of the fast path against the accurate path run on its
    /// own (`cr_log10_accurate_with`, whose last sum is the mode's).
    fn fast_path_agrees_with_the_accurate_path<R: Rounding>() {
        let powers = powers();
        for x in arguments(150_000) {
            if powers.contains(&x) {
                continue;
            }
            assert_eq!(
                log10_in::<R>(x).to_bits(),
                cr_log10_accurate_with::<R>(x).to_bits(),
                "log10({x:e})"
            );
        }
    }

    #[test]
    fn the_fast_path_agrees_with_the_accurate_path_upward() {
        fast_path_agrees_with_the_accurate_path::<Upward>();
    }

    #[test]
    fn the_fast_path_agrees_with_the_accurate_path_downward() {
        fast_path_agrees_with_the_accurate_path::<Downward>();
    }

    #[test]
    fn the_fast_path_agrees_with_the_accurate_path_toward_zero() {
        fast_path_agrees_with_the_accurate_path::<TowardZero>();
    }

    #[test]
    fn the_fast_path_agrees_with_the_accurate_path_nearest() {
        fast_path_agrees_with_the_accurate_path::<Nearest>();
    }

    #[test]
    fn the_cases_that_are_not_a_positive_number_are_the_same_in_every_mode() {
        fn check<R: Rounding>() {
            assert_eq!(log10_with::<R>(0.0), f64::NEG_INFINITY);
            assert_eq!(log10_with::<R>(-0.0), f64::NEG_INFINITY);
            assert_eq!(log10_with::<R>(f64::INFINITY), f64::INFINITY);
            for negative in [-1.0, -f64::from_bits(1), f64::NEG_INFINITY] {
                assert_eq!(log10_with::<R>(negative).to_bits(), DEFAULT_NAN.to_bits());
            }
            for bits in [
                0x7ff8_0000_0000_0001u64,
                0xfff4_0000_0000_0000,
                0x7ff0_0000_0000_0001,
            ] {
                let result = log10_with::<R>(f64::from_bits(bits));
                assert_eq!(result.to_bits(), bits | 1 << 51);
            }
        }
        check::<Nearest>();
        check::<Upward>();
        check::<Downward>();
        check::<TowardZero>();
    }
    /// The C's own test of the fast path (`c_test`) with the sums in the mode,
    /// where the plain sums would decide differently. With the nearest double
    /// `d` of the approximation as `h` and a tail `s` of a fraction of `ERR`,
    /// the interval `h + (l +- ERR)` contains `d`, a double: in a directed mode
    /// the C's sums round to either side of `d`, so the test fails and the accurate
    /// path decides; the plain sums both round to `d` and would return it.
    fn the_c_test_goes_to_the_accurate_path_when_the_interval_holds_a_double<R: Rounding>() {
        let mut checked = 0;
        let powers = powers();
        for x in arguments(20_000) {
            if powers.contains(&x) {
                continue;
            }
            let (e, v) = {
                let mut v = x.to_bits();
                let mut e = (v >> 52).wrapping_sub(0x3ff) as i32;
                if e == -0x3ff {
                    v = (x * b(0x4330000000000000)).to_bits();
                    e = (v >> 52).wrapping_sub(0x3ff).wrapping_sub(52) as i32;
                }
                (e, v)
            };
            let (h, l) = fast_approximate(e, v);
            let d = h + l;
            if d.abs() < 1.0 / 1024.0 {
                continue;
            }
            let expected = cr_log10_accurate_with::<R>(x);
            for s in [-0.5 * ERR, 0.0, 0.5 * ERR] {
                assert_eq!(
                    c_test::<R>(x, d, s).to_bits(),
                    expected.to_bits(),
                    "log10({x:e}), tail {s:e}"
                );
                checked += 1;
            }
        }
        assert!(checked > 10_000);
    }

    #[test]
    fn the_c_test_in_upward_mode_sends_an_interval_around_a_double_to_the_accurate_path() {
        the_c_test_goes_to_the_accurate_path_when_the_interval_holds_a_double::<Upward>();
    }

    #[test]
    fn the_c_test_in_downward_mode_sends_an_interval_around_a_double_to_the_accurate_path() {
        the_c_test_goes_to_the_accurate_path_when_the_interval_holds_a_double::<Downward>();
    }

    #[test]
    fn the_c_test_in_toward_zero_mode_sends_an_interval_around_a_double_to_the_accurate_path() {
        the_c_test_goes_to_the_accurate_path_when_the_interval_holds_a_double::<TowardZero>();
    }
}
