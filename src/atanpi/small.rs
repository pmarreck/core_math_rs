// Correctly-rounded atanpi of binary64 value.
//
// Copyright (c) 2023-2025 Alexei Sibidanov and Paul Zimmermann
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
// ExNative translated this file into Rust from src/binary64/atanpi/atanpi.c of CORE-MATH at the revision pinned in flake.nix.
// Source map: `atanpi_small` is `atanpi_small`, the case |x| < 2^-54 (lines 392-440); `tail_fma` is the C's `fma(+-0x1p-600, 0x1p-600, v)` and `pi_scaled` its generic case, each operation in the mode.

//! The tiny range of `atanpi`, |x| < 2^-54, and the results that the C
//! gets from a tail that is smaller than the least subnormal.

use super::{ONE_OVER_PIH, ONE_OVER_PIL};
use crate::b;
use crate::rounding::{Rounding, round_fma, round_product};

/// `fma(+-2^-600, 2^-600, v)` in the mode `R`, as the C's exceptional cases
/// of `atanpi_small` and `asinpi_tiny` compute it: `v` plus a tail of 2^-1200
/// (negative when `tail_negative`), a product below what the fused
/// multiply-add emulation of [`round_fma`] covers without the exact integer
/// path, which it takes by itself.
#[inline(always)]
pub(crate) fn tail_fma<R: Rounding>(v: f64, tail_negative: bool) -> f64 {
    let p = b(0x1a70000000000000); // 2^-600
    round_fma::<R>(if tail_negative { -p } else { p }, p, v)
}

/// `atanpi_small` of CORE-MATH, for |x| < 2^-54 (including 0), in the mode `R`.
#[inline(always)]
pub(super) fn atanpi_small<R: Rounding>(x: f64) -> f64 {
    if x == 0.0 {
        return x;
    }
    let negative = x.is_sign_negative();
    let bits = x.to_bits();
    if bits & (!0u64 >> 1) == 0x0015cba89af1f855 {
        // |x| = 0x1.5cba89af1f855p-1022: 0x1.bc03df34e902cp-1024 minus 2^-1200
        // in magnitude (the C: x > 0 ? fma(-2^-600, 2^-600, c) : fma(2^-600, 2^-600, -c)).
        let c = b(0x0006f00f7cd3a40b);
        return tail_fma::<R>(if negative { -c } else { c }, !negative);
    }
    // generic worst case
    if bits & 0xfffffffffffff == 0x59af9a1194efe {
        // +/-0x1.59af9a1194efe*2^e
        let e = bits >> 52;
        if e & 0x7ff > 2 {
            // 0x1.b824198b94a89 * 2^(e-2) plus 2^-1200 in magnitude
            let v = f64::from_bits(((e - 2) << 52) | 0xb824198b94a89);
            return tail_fma::<R>(v, negative);
        }
    }
    pi_scaled::<R>(x)
}

/// `x / pi` as the C forms it for a tiny `x` (below 2^-54; the generic case
/// of `atanpi_small` and of `asinpi_tiny`, the same code): `h = x ONE_OVER_PIH`
/// and the correction scaled by 2^106 to avoid an underflow, the result being
/// `fma(corr, 2^-106, h)`, each operation rounded in the mode (the scalings
/// by powers of two are exact).
#[inline(always)]
pub(crate) fn pi_scaled<R: Rounding>(x: f64) -> f64 {
    let h = round_product::<R>(x, ONE_OVER_PIH);
    // Assuming h = x*ONE_OVER_PIH - e, the correction term is
    // e + x * ONE_OVER_PIL, but we need to scale values to avoid underflow.
    let sx = x * b(0x4690000000000000); // 2^106
    let corr = round_fma::<R>(sx, ONE_OVER_PIH, -h * b(0x4690000000000000));
    let corr = round_fma::<R>(sx, ONE_OVER_PIL, corr);
    // now return h + corr * 2^-106
    round_fma::<R>(corr, b(0x3950000000000000), h)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rounding::{Downward, Nearest, TowardZero, Upward};

    fn step(v: f64, up: bool) -> f64 {
        // The neighbor of v in value, up or down (v is not zero here).
        let away = (v > 0.0) == up;
        f64::from_bits(if away {
            v.to_bits() + 1
        } else {
            v.to_bits() - 1
        })
    }

    /// `tail_fma` is the fused multiply-add of the C with a tail far below the gap: `v` to
    /// nearest, and in a directed mode `v` or its neighbor on the tail's side, as the mode asks,
    /// for either sign of `v` and of the tail, and for subnormal and normal `v`.
    #[test]
    fn tail_fma_moves_v_to_the_neighbor_the_mode_rounds_to() {
        for v in [
            1.0f64,
            -1.0,
            1.5,
            -3.0,
            b(0x0010000000000000),
            -b(0x0010000000000000),
            b(0x0006f00f7cd3a40b),
            -b(0x0006f00f7cd3a40b),
            f64::from_bits(5),
            -f64::from_bits(5),
        ] {
            for tail_negative in [false, true] {
                assert_eq!(tail_fma::<Nearest>(v, tail_negative), v);
                let (up, down) = (step(v, true), step(v, false));
                assert_eq!(
                    tail_fma::<Upward>(v, tail_negative),
                    if tail_negative { v } else { up }
                );
                assert_eq!(
                    tail_fma::<Downward>(v, tail_negative),
                    if tail_negative { down } else { v }
                );
                // Toward zero: the magnitude shrinks when the tail has the opposite sign.
                let shrinks = tail_negative == (v > 0.0);
                let toward_zero = if shrinks { step(v, v < 0.0) } else { v };
                assert_eq!(tail_fma::<TowardZero>(v, tail_negative), toward_zero);
            }
        }
    }

    /// `pi_scaled` brackets x/pi in the four modes as directed roundings do: downward and upward
    /// are equal or neighbors, nearest is one of them, and toward zero is the one nearer zero,
    /// over arguments of every binade below 2^-54 down to the least subnormal.
    #[test]
    fn pi_scaled_is_bracketed_by_the_directed_modes() {
        let mut state = 0x6174_616e_7069_0004_u64;
        let mut next = || {
            state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
            let mut z = state;
            z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
            z ^ (z >> 31)
        };
        let mut differing = 0u32;
        for n in 0..200_000u64 {
            // Exponent fields 0 (subnormal) to 0x3c8, and a nonzero mantissa.
            let field = if n % 5 == 0 {
                next() % 4
            } else {
                next() % 0x3c9
            };
            let x =
                f64::from_bits((next() & 1) << 63 | field << 52 | ((next() & ((1 << 52) - 1)) | 1));
            let (down, up) = (pi_scaled::<Downward>(x), pi_scaled::<Upward>(x));
            let (zero, near) = (pi_scaled::<TowardZero>(x), pi_scaled::<Nearest>(x));
            assert!(
                down <= up && (up == down || up == step(down, true)),
                "{x:e}"
            );
            assert!(near == down || near == up, "{x:e}");
            assert_eq!(zero, if x > 0.0 { down } else { up }, "{x:e}");
            differing += u32::from(down != up);
        }
        // The value is almost never a double, so the two directed results almost always differ.
        assert!(differing > 190_000, "{differing}");
    }
}
