// Correctly rounded base-2 logarithm of binary64 values.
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
// ExNative translated this file into Rust from src/binary64/log2/log2.c of CORE-MATH at the pinned revision 4531625f19bbc37c122cb3a6d3084c00db98a70a.
// Source map: `log2_in` is `cr_log2` with the mode of `fesetround` as the type `R`; its special cases and the fast path are `normalize` and `approximate` of `mod.rs`, its exact case is `as_log2_exact`, its rounding test is the C's `lb`/`ub` and its accurate path is `as_log2_refine` (`refine.rs`). Rounding modes: the operations of those functions whose result depends on the hardware mode are the rounding test (the sums of `lh`, `ll` and the error bound), the argument `ub` the C passes to the accurate path and its index computation, and the accurate path's final sum; everything else the C computes stays in round-to-nearest here.

//! `log2` in the directed rounding modes (and the generic body for any mode):
//! the fast path in round-to-nearest, with its rounding test in the mode.

use super::refine::as_log2_refine;
use super::{EPS, approximate, normalize};
use crate::rounding::{Rounding, round_pair_scaled, round_sum};

/// The body of `cr_log2` in the mode `R`, with the mode folded away.
///
/// The fast path computes `lh + ll` in round-to-nearest, as in the plain
/// function: CORE-MATH's error bound `EPS` for it holds in every mode, so it
/// holds there. The C's rounding test, which rounds `lh + (ll - eps)` and `lh
/// + (ll + eps)` in the mode and returns the result when they agree, is
/// `round_pair_scaled`, and where that cannot tell, the C's own test with the
/// mode's sums. A power of two is the C's exact case, an integer in every
/// mode. The accurate path runs in round-to-nearest but for the index it
/// takes from `ub` and its last sum (`as_log2_refine`).
#[inline(always)]
pub(super) fn log2_in<R: Rounding>(x: f64) -> f64 {
    let (t, e) = match normalize(x) {
        Ok(parts) => parts,
        Err(result) => return result,
    };
    if t == 0 {
        // as_log2_exact: exact in every mode, +0 for x = 1.
        return e as f64;
    }
    let (lh, ll) = approximate(t, e);
    if let Some(result) = round_pair_scaled::<R>(lh, ll, EPS) {
        return result;
    }
    c_test::<R>(x, lh, ll)
}

/// The C's own test of the fast path in the mode, and the accurate path: what
/// `round_pair_scaled` could not settle. Out of line, so that the code of the
/// common case stays small.
#[inline(never)]
#[cold]
fn c_test<R: Rounding>(x: f64, lh: f64, ll: f64) -> f64 {
    let lb = round_sum::<R>(lh, round_sum::<R>(ll, -EPS));
    let ub = round_sum::<R>(lh, round_sum::<R>(ll, EPS));
    if lb == ub {
        return lb;
    }
    as_log2_refine::<R>(x, ub)
}

#[cfg(test)]
mod tests {
    //! `log2_with` in the directed modes against references that do not share
    //! its decision: the exact results, the four results of one argument (the
    //! two doubles around log2(x)), and the accurate path run on its own.

    use super::*;
    use crate::log2::{approximate, log2_with, normalize};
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

    /// The positive power of two 2^k, for -1074 <= k <= 1023.
    fn power_of_two(k: i32) -> f64 {
        if k >= -1022 {
            f64::from_bits(((k + 1023) as u64) << 52)
        } else {
            f64::from_bits(1 << (k + 1074))
        }
    }

    /// Arguments for the comparisons: any positive finite double (subnormals
    /// included), and the doubles within a few places of a power of two or of
    /// one, where the logarithm is near an integer.
    fn arguments(count: usize) -> Vec<f64> {
        let mut rng = Rng(11);
        let mut xs = Vec::new();
        for _ in 0..count {
            let bits = rng.next() & (!0u64 >> 1);
            if bits < 0x7ff0_0000_0000_0000 && bits != 0 {
                xs.push(f64::from_bits(bits));
            }
            let k = (rng.next() % 2098) as i32 - 1074;
            let p = power_of_two(k).to_bits();
            let delta = (rng.next() % 9) as i64 - 4;
            let near = p.wrapping_add(delta as u64);
            if near != 0 && near < 0x7ff0_0000_0000_0000 {
                xs.push(f64::from_bits(near));
            }
        }
        xs
    }

    #[test]
    fn a_power_of_two_gives_its_exponent_in_every_mode() {
        for k in -1074..=1023 {
            let x = power_of_two(k);
            let expected = f64::from(k);
            assert_eq!(
                log2_with::<Nearest>(x).to_bits(),
                expected.to_bits(),
                "2^{k}"
            );
            assert_eq!(
                log2_with::<Upward>(x).to_bits(),
                expected.to_bits(),
                "2^{k}"
            );
            assert_eq!(
                log2_with::<Downward>(x).to_bits(),
                expected.to_bits(),
                "2^{k}"
            );
            assert_eq!(
                log2_with::<TowardZero>(x).to_bits(),
                expected.to_bits(),
                "2^{k}"
            );
        }
    }

    #[test]
    fn log2_of_one_is_positive_zero_in_every_mode() {
        for result in [
            log2_with::<Nearest>(1.0),
            log2_with::<Upward>(1.0),
            log2_with::<Downward>(1.0),
            log2_with::<TowardZero>(1.0),
        ] {
            assert_eq!(result.to_bits(), 0);
        }
    }

    #[test]
    fn the_four_modes_bracket_the_exact_logarithm() {
        for x in arguments(150_000) {
            let (up, down) = (log2_with::<Upward>(x), log2_with::<Downward>(x));
            let (nearest, zero) = (log2_with::<Nearest>(x), log2_with::<TowardZero>(x));
            let exact = x.to_bits() << 12 == 0 && x.to_bits() >> 52 != 0
                || (x.to_bits() >> 52 == 0 && x.to_bits().is_power_of_two());
            if exact {
                assert_eq!(up.to_bits(), down.to_bits(), "log2({x:e})");
                continue;
            }
            // A result that is not exact has the two doubles around it, adjacent.
            let adjacent = if down < 0.0 {
                down.to_bits() - 1 == up.to_bits()
            } else {
                down.to_bits() + 1 == up.to_bits()
            };
            assert!(down < up && adjacent, "log2({x:e}): {down:e} {up:e}");
            assert!(nearest == down || nearest == up, "log2({x:e})");
            // Toward zero is downward for a positive logarithm (x > 1).
            let toward = if x > 1.0 { down } else { up };
            assert_eq!(zero.to_bits(), toward.to_bits(), "log2({x:e})");
        }
    }

    /// The rounding of the fast path against the accurate path run on its own
    /// (`as_log2_refine`, whose last sum is the mode's): the decision
    /// `round_pair_scaled` takes on the approximation must be the one the
    /// accurate result gives.
    fn fast_path_agrees_with_the_accurate_path<R: Rounding>() {
        for x in arguments(150_000) {
            let Ok((t, e)) = normalize(x) else { continue };
            if t.leading_zeros() == 64 {
                continue;
            }
            let (lh, ll) = approximate(t, e);
            assert_eq!(
                log2_in::<R>(x).to_bits(),
                as_log2_refine::<R>(x, lh + ll).to_bits(),
                "log2({x:e})"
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
            assert_eq!(log2_with::<R>(0.0), f64::NEG_INFINITY);
            assert_eq!(log2_with::<R>(-0.0), f64::NEG_INFINITY);
            assert_eq!(log2_with::<R>(f64::INFINITY), f64::INFINITY);
            for negative in [-1.0, -f64::from_bits(1), f64::NEG_INFINITY] {
                assert_eq!(log2_with::<R>(negative).to_bits(), DEFAULT_NAN.to_bits());
            }
            for bits in [
                0x7ff8_0000_0000_0001u64,
                0xfff4_0000_0000_0000,
                0x7ff0_0000_0000_0001,
            ] {
                let result = log2_with::<R>(f64::from_bits(bits));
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
    /// `d` of the approximation as `lh` and a tail `s` of a fraction of `EPS`,
    /// the interval `lh + (ll +- EPS)` contains `d`, a double: in a directed mode
    /// the C's sums round to either side of `d`, so the test fails and the accurate
    /// path decides; the plain sums both round to `d` and would return it.
    fn the_c_test_goes_to_the_accurate_path_when_the_interval_holds_a_double<R: Rounding>() {
        let mut checked = 0;
        for x in arguments(20_000) {
            let Ok((t, e)) = normalize(x) else { continue };
            if t.leading_zeros() == 64 {
                continue;
            }
            let (lh, ll) = approximate(t, e);
            let d = lh + ll;
            if d.abs() < 1.0 / 1024.0 {
                continue;
            }
            let expected = as_log2_refine::<R>(x, d);
            for s in [-0.5 * EPS, 0.0, 0.5 * EPS] {
                assert_eq!(
                    c_test::<R>(x, d, s).to_bits(),
                    expected.to_bits(),
                    "log2({x:e}), tail {s:e}"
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

    /// `log2` runs its own copy of the fast path (to stay the code it was before
    /// the modes), the directed modes run `approximate`: where the plain function's
    /// rounding test decides, the two must agree.
    #[test]
    fn the_fast_path_of_the_modes_is_the_plain_functions() {
        use crate::log2::log2;
        let mut decided = 0;
        for x in arguments(150_000) {
            let Ok((t, e)) = normalize(x) else { continue };
            if t.leading_zeros() == 64 {
                continue;
            }
            let (lh, ll) = approximate(t, e);
            let (lb, ub) = (lh + (ll - EPS), lh + (ll + EPS));
            if lb == ub {
                assert_eq!(log2(x).to_bits(), lb.to_bits(), "log2({x:e})");
                decided += 1;
            }
        }
        assert!(decided > 100_000);
    }
}
