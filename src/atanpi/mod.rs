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
// Source map: `atanpi_in` is `cr_atanpi` (lines 442-478, without `errno`) with the rounding test of the mode; `atanpi_small` is `atanpi_small` (lines 392-440), in refine.rs `atanpi_asympt` (lines 161-186), `atanpi_tiny` (lines 188-236) and `as_atan_refine2` (lines 238-370); the helpers `fasttwosum`, `adddd`, `muldd_acc` and `polydd` (lines 58-90) are the generic ones of src/sinpi (the same code). The tables are in tables.rs, exceptions.rs and here and refine.rs. The modes: `decide_pi` is the rounding test of the mode (the C's own in round-to-nearest) and each last sum is `round_sum`.

//! Correctly rounded atan(x)/pi of a binary64 value.

mod exceptions;
mod refine;
mod small;
pub(crate) mod status;
mod tables;

use crate::b;
use crate::fma::fma;
use crate::nan::quieted;
use crate::rounding::{
    Downward, Nearest, Rounding, RoundingMode, TowardZero, Upward, decide, round_sum,
};
use crate::sinpi::{fasttwosum, muldd_acc};
use refine::as_atan_refine2;
use small::atanpi_small;
pub(crate) use small::{pi_scaled, tail_fma};
pub use status::atanpi_status;
use tables::{A, C};

/// `ONE_OVER_PIH` and `ONE_OVER_PIL`: 1/pi as a double-double.
pub(crate) const ONE_OVER_PIH: f64 = b(0x3fd45f306dc9c883);
pub(crate) const ONE_OVER_PIL: f64 = b(0xbc76b01ec5417056);
/// `ONE_OVER_3PI` approximates 1/(3 pi).
pub(crate) const ONE_OVER_3PI: f64 = b(0x3fbb2995e7b7b604);

/// `C` rotated into 64 rows: row `(i + 2030) & 63` holds `C[i]`, so that
/// `C64[(at >> 51) & 63]` is the C's `c[(at >> 51) - 2030]` for
/// 1 <= i <= 30. The mask proves the index in bounds, where `C[i]` would be
/// checked on every call; the C indexes without a check.
const C64: [[u16; 3]; 64] = {
    let mut rotated = [[0u16; 3]; 64];
    let mut i = 0;
    while i < C.len() {
        rotated[(i + 2030) & 63] = C[i];
        i += 1;
    }
    rotated
};

/// `atanpi(x)` in the rounding mode `R`.
#[inline(always)]
pub(crate) fn atanpi_in<R: Rounding>(x: f64) -> f64 {
    let t = x.to_bits();
    let at = t & (!0u64 >> 1);
    if at < 0x3f7b21c475e6362a {
        // |x| < 0.006624
        if at < 0x3c90000000000000 {
            // |x| < 2^-54
            return atanpi_small::<R>(x);
        }
        let x2 = x * x;
        let x3 = x * x2;
        let x4 = x2 * x2;
        let f = x3 * ((CH2[0] + x2 * CH2[1]) + x4 * (CH2[2] + x2 * CH2[3]));
        // Here x + f approximates atan(x) (the error is bounded in atan.c);
        // multiply by 1/pi.
        let (h, l) = muldd_acc::<Nearest>(x, f, ONE_OVER_PIH, ONE_OVER_PIL);
        if R::MODE == RoundingMode::Nearest {
            let ub = h + fma(b(0x3bb8d00000000000), x, l);
            let lb = h + fma(-b(0x3bb8d00000000000), x, l);
            if ub == lb {
                return ub;
            }
        } else if let Some(r) = decide::<R>(h, l, x.abs() * b(0x3bb8d00000000000)) {
            return r;
        }
        let ub = (f + f * b(0x3cb2400000000000)) + x;
        return as_atan_refine2::<R>(x, ub);
    }
    // now |x| >= 0x1.b21c475e6362ap-8
    let h;
    let ah;
    let mut al;
    if at > 0x4062ded8e34a9035 {
        // |x| > 0x1.2ded8e34a9035p+7, atanpi|x| > 0.49789
        if at >= 0x43445f306dc9c883 {
            // |x| >= 0x1.45f306dc9c883p+53, atanpi|x| > 0.5 - 0x1p-55
            if at >= (0x7ffu64 << 52) {
                // Inf or NaN
                if at == (0x7ffu64 << 52) {
                    return 0.5f64.copysign(x);
                }
                return quieted(x);
            }
            return round_sum::<R>(0.5f64.copysign(x), -b(0x3c70000000000000).copysign(x));
        }
        h = -1.0 / x;
        ah = b(0x3ff921fb54442d18).copysign(x);
        al = b(0x3c91a62633145c07).copysign(x);
    } else {
        // 0x1.b21c475e6362ap-8 <= |x| <= 0x1.2ded8e34a9035p+7
        // |x| = 1 is dealt with separately: h = 0 below, and the error is
        // measured in multiples of h.
        if at == 0x3ff0000000000000 {
            return b(0x3fd0000000000000).copysign(x);
        }
        let u = t & (!0u64 >> 13);
        let ut = u >> (51 - 16);
        let ut2 = (ut * ut) >> 16;
        let row = &C64[((at >> 51) & 63) as usize];
        let i = ((((row[0] as u64) << 16) + ut * (row[1] as u64) - ut2 * (row[2] as u64))
            >> (16 + 9)) as usize;
        let sign = 1.0f64.copysign(x);
        let ta = sign * A[i][0];
        let id = sign * (i as f64);
        al = sign * A[i][1] + b(0x3c88469898cc5170) * id;
        h = (x - ta) / (1.0 + x * ta);
        ah = b(0x3f8921fb54442d00) * id;
    }
    let h2 = h * h;
    let h4 = h2 * h2;
    let f = (CH_FAST[0] + h2 * CH_FAST[1]) + h4 * (CH_FAST[2] + h2 * CH_FAST[3]);
    al = fma(h, f, al);
    // Now ah + al approximates atan(x) with error bounded by 0x3.fp-52*h
    // (see atan.c), thus by 0x1.41p-52*h after multiplication by 1/pi.
    let e0 = h * b(0x3ccf800000000000);
    let ub0 = (al + e0) + ah;
    let (ah, al) = fasttwosum::<Nearest>(ah, al);
    let (ah, al) = muldd_acc::<Nearest>(ah, al, ONE_OVER_PIH, ONE_OVER_PIL);
    let e = h * b(0x3cb4100000000000);
    if R::MODE == RoundingMode::Nearest {
        let ub = (al + e) + ah;
        let lb = (al - e) + ah;
        if ub == lb {
            return ub;
        }
    } else if let Some(r) = decide::<R>(ah, al, e.abs()) {
        return r;
    }
    as_atan_refine2::<R>(x, ub0)
}

/// The correctly rounded `atanpi(x)` = atan(x)/pi (`cr_atanpi` of CORE-MATH),
/// with round-to-nearest.
pub fn atanpi(x: f64) -> f64 {
    atanpi_in::<Nearest>(x)
}

/// The correctly rounded `atanpi(x)` in the rounding mode `R`: the result of
/// CORE-MATH's `cr_atanpi` run under `fesetround` of that mode, bit for bit,
/// with the mode chosen by the type `R` ([`Nearest`], [`Upward`], [`Downward`]
/// or [`TowardZero`]) and never by the hardware.
///
/// `atanpi(+-0)` is `+-0`, `atanpi(+-1)` is `+-1/4` and `atanpi(+-inf)` is
/// `+-1/2`, exact in every mode; a NaN gives a NaN.
pub fn atanpi_with<R: Rounding>(x: f64) -> f64 {
    // One function for each mode, each a copy of the body with the mode
    // folded in.
    match R::MODE {
        RoundingMode::Nearest => atanpi(x),
        RoundingMode::Upward => atanpi_upward(x),
        RoundingMode::Downward => atanpi_downward(x),
        RoundingMode::TowardZero => atanpi_toward_zero(x),
    }
}

#[inline(never)]
fn atanpi_upward(x: f64) -> f64 {
    atanpi_in::<Upward>(x)
}

#[inline(never)]
fn atanpi_downward(x: f64) -> f64 {
    atanpi_in::<Downward>(x)
}

#[inline(never)]
fn atanpi_toward_zero(x: f64) -> f64 {
    atanpi_in::<TowardZero>(x)
}

/// The table `ch` of atanpi/atanpi.c.
// BEGIN GENERATED CH_FAST from atanpi/atanpi.c ch (tools/tables)
const CH_FAST: [f64; 4] = [
    b(0x3ff0000000000000),
    b(0xbfd555555555552b),
    b(0x3fc9999999069c20),
    b(0xbfc248d2c8444ac6),
];
// END GENERATED CH_FAST

/// The table `ch2` of atanpi/atanpi.c.
// BEGIN GENERATED CH2 from atanpi/atanpi.c ch2 (tools/tables)
const CH2: [f64; 4] = [
    b(0xbfd5555555555555),
    b(0x3fc99999999998c1),
    b(0xbfc249249176aec0),
    b(0x3fbc711fd121ae80),
];
// END GENERATED CH2

#[cfg(test)]
mod tests {
    use super::*;

    /// The NaN rule (src/nan.rs): a NaN argument returns itself, quieted, in every mode, with
    /// its sign and payload.
    #[test]
    fn a_nan_argument_returns_it_quieted_in_every_mode() {
        for bits in [
            0x7ff0_0000_0000_0001u64,
            0xfff0_0000_0000_0001,
            0x7ff4_0000_0000_0000,
            0xfff7_ffff_ffff_ffff,
            0x7ff8_0000_0000_0000,
            0xfff8_0000_0000_1234,
            0x7fff_ffff_ffff_ffff,
        ] {
            let nan = f64::from_bits(bits);
            let want = bits | 1 << 51;
            assert_eq!(atanpi_with::<Nearest>(nan).to_bits(), want);
            assert_eq!(atanpi_with::<Upward>(nan).to_bits(), want);
            assert_eq!(atanpi_with::<Downward>(nan).to_bits(), want);
            assert_eq!(atanpi_with::<TowardZero>(nan).to_bits(), want);
        }
    }
}
