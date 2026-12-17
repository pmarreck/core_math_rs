// Correctly-rounded binary64 asinpi function.
//
// Copyright (c) 2022-2025 Alexei Sibidanov and Paul Zimmermann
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
// ExNative translated this file into Rust from src/binary64/asinpi/asinpi.c of CORE-MATH at the revision pinned in flake.nix.
// Source map: `asinpi_tiny` is lines 329-401 and `asinpi_small` is lines 403-448. The table `exceptions` is below. The modes: the exceptional results of `asinpi_tiny` are what the C's fused multiply-adds of a tail of 2^-1200 round to in the mode (`magnitude_tail`), its generic case is `pi_scaled` of atanpi (`fma(l, 2^-106, h)` in the mode), and `asinpi_small` forms its pair in the arithmetic of the mode only where round-to-nearest does not settle the result.

//! The ranges |x| < 2^-26 of `asinpi`: `asinpi(x) = x/pi + x^3/(6 pi) + ...`.

use crate::atanpi::{pi_scaled, tail_fma};
use crate::b;
use crate::rounding::{Rounding, RoundingMode, round_fma, round_sum};
use crate::sinpi::{fm, mul};

/// `v` with the sign of the argument (`negative`).
#[inline(always)]
fn signed(v: f64, negative: bool) -> f64 {
    if negative { -v } else { v }
}

/// The exact value `(m + 1/2 - 2^-54) 2^q` rounded in the mode `R` once, for a
/// 53-bit integer `m`, where the C rounds twice (the exponent fields 1 and 2 of the
/// generic exceptional case: `h * t` is rounded to the subnormal grid before the
/// addition, see docs/plan_context/asinpi-upstream-report.md), as a magnitude with the sign `negative` (the C's
/// `fma(l, s, h * s)` with `h = m 2^-108` and `l = 0x1.fffffffffffffp-110`, `s`
/// a power of two): in units of the last place of the result, which is
/// 2^max(q, -1074), the floor and the remainder of `(2^55 m + 2^54 - 2) 2^(q - u)`
/// decide, by exact integer arithmetic.
#[inline(always)]
fn generic_exception<R: Rounding>(m: u64, q: i64, negative: bool) -> f64 {
    // The unit of the result is 2^unit; the value in that unit is
    // numerator / 2^shift, with numerator = 2^55 m + 2^54 - 2 and shift = 55 + unit - q.
    let unit = q.max(-1074);
    let shift = (55 + unit - q) as u32;
    let numerator = (u128::from(m) << 55) + (1u128 << 54) - 2;
    let floor = numerator >> shift;
    let remainder = numerator & ((1u128 << shift) - 1);
    let half = 1u128 << (shift - 1);
    let up = match R::MODE {
        RoundingMode::Nearest => remainder > half || (remainder == half && floor & 1 == 1),
        RoundingMode::Upward => remainder != 0 && !negative,
        RoundingMode::Downward => remainder != 0 && negative,
        RoundingMode::TowardZero => false,
    };
    let n = (floor + u128::from(up)) as u64;
    // 2^unit as a double, subnormal for unit < -1022.
    let g = if unit >= -1022 {
        f64::from_bits(((unit + 1023) as u64) << 52)
    } else {
        f64::from_bits(1u64 << (unit + 1074))
    };
    let magnitude = n as f64 * g;
    if negative { -magnitude } else { magnitude }
}

/// The C's generic exceptional case of `asinpi_tiny` for the exponent field
/// `e` of 3 or more (`fma(l, t, h * t)`, `t` = +-2^(e - 0x3c9)): `h * t` is
/// exact there (the result is normal), so the C's one rounding is that of the
/// fused multiply-add, in the mode.
#[inline(always)]
fn generic_case<R: Rounding>(e: i64, negative: bool) -> f64 {
    let h = b(0x3c7b824198b94a89); // 0x1.b824198b94a89p-56
    let l = b(0x391fffffffffffff); // 0x1.fffffffffffffp-110
    let t = f64::from_bits(((e + 0x36) as u64) << 52);
    let t = if negative { -t } else { t };
    round_fma::<R>(l, t, h * t)
}

/// `asinpi_tiny` of CORE-MATH, for |x| < 2^-53, in the mode `R`.
#[inline(always)]
pub(super) fn asinpi_tiny<R: Rounding>(x: f64) -> f64 {
    if x == 0.0 {
        return x;
    }
    let negative = x.is_sign_negative();
    let t = x.to_bits();
    let au = t & (!0u64 >> 1);
    // deal with generic exceptional case +/-0x1.59af9a1194efe*2^e:
    // (0x1.b824198b94a89p-56 + 0x1.fffffffffffffp-110) 2^(e - 0x3c9)
    //
    // The C applies this to a subnormal `x` too (exponent field 0: `x =
    // 0x0.59af9a1194efep-1022`), where the pattern has no leading one and the
    // value is another one: its result is then wrong (see
    // docs/plan_context/asinpi-upstream-report.md), and the port, as atanpi's C
    // does with its `(e & 0x7ff) > 2`, takes the generic path there.
    if au << 12 == 0x59af9a1194efe000 && au >> 52 != 0 {
        let e = ((t >> 52) & 0x7ff) as i64;
        if e <= 2 {
            return generic_exception::<R>(0x1b824198b94a89, e - 1077, negative);
        }
        return generic_case::<R>(e, negative);
    }
    // exceptional case +/-0x1.5cba89af1f855p-1020: 0x1.bc03df34e902cp-1022 minus 2^-1200
    if au == 0x0035cba89af1f855 {
        return tail_fma::<R>(signed(b(0x001bc03df34e902c), negative), !negative);
    }
    // exceptional case +/-0x1.5cba89af1f855p-1022: 0x1.bc03df34e902cp-1024 minus 2^-1200
    if au == 0x0015cba89af1f855 {
        return tail_fma::<R>(signed(b(0x0006f00f7cd3a40b), negative), !negative);
    }
    // exceptional case +/-0x1.68e6482549db1p-1022: 0x1.cb82f5da3a6b4p-1024 plus 2^-1200
    if au == 0x00168e6482549db1 {
        return tail_fma::<R>(signed(b(0x00072e0bd768e9ad), negative), negative);
    }
    // exceptional case 0x1.5cba89af1f855p-1021: 0x1.bc03df34e902cp-1023 minus 2^-1200
    if au == 0x0025cba89af1f855 {
        return tail_fma::<R>(signed(b(0x000de01ef9a74816), negative), !negative);
    }
    pi_scaled::<R>(x)
}

/// The pair `(hh, ll)` of `asinpi_small` in the arithmetic of the mode `R`.
#[inline(always)]
fn small_pair<R: Rounding>(x: f64) -> (f64, f64) {
    // We use the Sollya polynomial 0x1.45f306dc9c882a53f84eafa3ea4p-2 * x
    // + 0x1.b2995e7b7b606p-5 * x^3, with relative error bounded by 2^-106.965
    // on [2^-53, 2^-26].
    const C1H: f64 = b(0x3fd45f306dc9c883);
    const C1L: f64 = b(0xbc76b01ec5417057);
    const C3: f64 = b(0x3fab2995e7b7b606);
    let h = C1H;
    let l = fm::<R>(C3, mul::<R>(x, x), C1L);
    // multiply h+l by x
    let hh = mul::<R>(h, x);
    let ll = fm::<R>(h, x, -hh);
    // hh+ll = h*x
    let ll = fm::<R>(l, x, ll);
    (hh, ll)
}

/// `asinpi_small` of CORE-MATH, for 2^-53 <= |x| < 2^-26, in the mode `R`:
/// every operation is the C's, rounded in the mode.
#[inline(always)]
pub(super) fn asinpi_small<R: Rounding>(x: f64) -> f64 {
    for entry in &EXCEPTIONS {
        if x == entry[0] {
            return round_sum::<R>(entry[1], entry[2]);
        }
        if x == -entry[0] {
            return round_sum::<R>(-entry[1], -entry[2]);
        }
    }
    let (hh, ll) = small_pair::<R>(x);
    round_sum::<R>(hh, ll)
}

/// The table `exceptions` of asinpi/asinpi.c.
// BEGIN GENERATED EXCEPTIONS from asinpi/asinpi.c exceptions (tools/tables)
const EXCEPTIONS: [[f64; 3]; 18] = [
    [
        b(0x3d92d7f168888139),
        b(0x3d77fe08f5284726),
        b(0x36c77c696b55fc1d),
    ],
    [
        b(0x3db3b75472d45185),
        b(0x3d991a75c23a207f),
        b(0x36ee6032f672e328),
    ],
    [
        b(0x3ca56a4aa740a5a7),
        b(0x3c8b44453e2404e7),
        b(0x35e4e1f71472791a),
    ],
    [
        b(0x3cc6bf137c2d4708),
        b(0x3cacf62bb838ec59),
        b(0xb94fffffffffffff),
    ],
    [
        b(0x3d4d57c381f54243),
        b(0x3d32ae2325f45589),
        b(0x39dfffffffffffff),
    ],
    [
        b(0x3e1a9aee69418f0c),
        b(0x3e00eff9393e91df),
        b(0x3aafffffffffffff),
    ],
    [
        b(0x3e27718543a5606a),
        b(0x3e0dd95f913d2d23),
        b(0xbaafffffffffffff),
    ],
    [
        b(0x3d293ba773b31ea1),
        b(0x3d101057f17ceba6),
        b(0x3641558b472bae84),
    ],
    [
        b(0x3decc5dfa12664a3),
        b(0x3dd25142c0254b86),
        b(0x37147123997ff7e4),
    ],
    [
        b(0x3d4f067f55743ea4),
        b(0x3d33c059d39f1d61),
        b(0x3653b7145ed225e9),
    ],
    [
        b(0x3e3bb2e2254ec57b),
        b(0x3e21a232520b30b8),
        b(0xb758c0ab8fb3b592),
    ],
    [
        b(0x3df522191285fcf1),
        b(0x3ddae859c3537f4d),
        b(0x373647ba0b3d335f),
    ],
    [
        b(0x3d3ec65c2da06159),
        b(0x3d239785114bae2d),
        b(0x36761ba6bc511061),
    ],
    [
        b(0x3cc68e6482549db1),
        b(0x3cacb82f5da3a6b6),
        b(0x36062dd725314f5b),
    ],
    [
        b(0x3dfd75f3adfd53b6),
        b(0x3de2c15b0e2bece3),
        b(0x3721275b80c55392),
    ],
    [
        b(0x3ce8577cec54ab80),
        b(0x3ccefe2d4aa2d140),
        b(0x361dc301c4666ac8),
    ],
    [
        b(0x3dc9a5e5a46ae2b1),
        b(0x3db053fad95a3298),
        b(0x36f3cb00f4298933),
    ],
    [
        b(0x3e16d0b888ccfa4a),
        b(0x3dfd0ca30163b96f),
        b(0x375d42b0847637df),
    ],
];
// END GENERATED EXCEPTIONS

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rounding::{Downward, Nearest, TowardZero, Upward};

    /// Where the C's generic exceptional case rounds once (the exponent fields of 3 and more:
    /// `h * t` is exact), its fused multiply-add, in the mode, equals the exact rounding of
    /// `generic_exception`, in every mode and for both signs. That is what the exact integer
    /// rounding is checked against; it replaces the C's operation only for the fields 1 and 2,
    /// where the C rounds twice.
    #[test]
    fn the_exact_rounding_equals_the_c_s_fused_operation_where_it_rounds_once() {
        let m = 0x1b824198b94a89;
        for e in 3..0x3ca {
            for negative in [false, true] {
                macro_rules! agree {
                    ($mode:ty) => {
                        assert_eq!(
                            generic_exception::<$mode>(m, e - 1077, negative).to_bits(),
                            generic_case::<$mode>(e, negative).to_bits(),
                            "e {e} negative {negative}"
                        );
                    };
                }
                agree!(Nearest);
                agree!(Upward);
                agree!(Downward);
                agree!(TowardZero);
            }
        }
    }
}
