// Correctly rounded exp2 function for binary64 values.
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
// ExNative translated this file into Rust from src/binary64/exp2/exp2.c of CORE-MATH at the pinned revision 4531625f19bbc37c122cb3a6d3084c00db98a70a.
// Source map: `mulddd` and `polydd` are lines 121-125 and 127-138; `as_exp2_database` is lines 182-218; `as_exp2_accurate` is lines 289-338, with its double-double (up to the branch on the range of `x`) in `double_double`, the normal branch's combination of it with `th + tl` in `combine`, and the rest in `emulated_in`.

//! The accurate path of `cr_exp2` (`as_exp2_accurate` of CORE-MATH).

use super::tables::{T0, T1};
use crate::b;
use crate::exp_family::{as_ldexp, as_todenormal, fastsum, fasttwosum, muldd};
use crate::fma::fma;
use crate::rounding::{
    Nearest, Rounding, RoundingMode, round_fma, round_product, round_sum, round_tail,
};

/// `mulddd` of CORE-MATH: the product of a double-double and a double.
#[inline(always)]
fn mulddd<R: Rounding>(xh: f64, ch: f64, cl: f64) -> (f64, f64) {
    let ahhh = round_product::<R>(ch, xh);
    (
        ahhh,
        round_sum::<R>(round_product::<R>(cl, xh), fma(ch, xh, -ahhh)),
    )
}

/// `polydd` of CORE-MATH: a double-double polynomial in a double.
#[inline(always)]
fn polydd<R: Rounding>(xh: f64, c: &[[f64; 2]]) -> (f64, f64) {
    let mut i = c.len() - 1;
    let mut ch = c[i][0];
    let mut cl = c[i][1];
    while i > 0 {
        i -= 1;
        (ch, cl) = mulddd::<R>(xh, ch, cl);
        let th = round_sum::<R>(ch, c[i][0]);
        let tl = round_sum::<R>(round_sum::<R>(c[i][0], -th), ch);
        ch = th;
        cl = round_sum::<R>(cl, round_sum::<R>(tl, c[i][1]));
    }
    (ch, cl)
}

/// The arguments whose result the double-double does not round correctly, by their bits.
// BEGIN GENERATED DB from exp2/exp2.c db (tools/tables)
pub(super) const DB: [u64; 43] = [
    0x3f5e4596526bf94d,
    0x3f5e76049073067f,
    0x3f6755aa6fa428cd,
    0x3f679015ce2843d7,
    0x3f7f99afefa30d65,
    0x3f98d040898b73f5,
    0x3fb673a7779d5293,
    0x3fb8859f5e252908,
    0x3fbfa18dfad6e466,
    0x3fc6c4175ea0c6e1,
    0x3fc926961243baba,
    0x3fe3e34fa6ab969e,
    0x3feb32a6c92d1185,
    0x3ff9f1a7d355cb4f,
    0xbf243c1cea9bd4d9,
    0xbf277970470a37ed,
    0xbf27d44c7c8229a6,
    0xbf395a914543eab7,
    0xbf399be01d01064a,
    0xbf413f898b1e4f28,
    0xbf468e7a49000b1c,
    0xbf486d2a6e5e8368,
    0xbf5120d3bdfb6ed8,
    0xbf53ec814d260d02,
    0xbf647b667916c4b2,
    0xbf6899e0474ba2d5,
    0xbf6ba84c6ebfb038,
    0xbf7111bc29ccdbb1,
    0xbf71fb57e1996e26,
    0xbf772e40977492c3,
    0xbf7ebf8cf367fcb8,
    0xbf807f812303f10a,
    0xbf9234ada2403885,
    0xbf935dd739305031,
    0xbfa526ce079b05a5,
    0xbfb3ea95a5c16e4a,
    0xbfc33564db4bb9ec,
    0xbfcd4854d9f87fca,
    0xbfcfe89353e31cbf,
    0xbfd83960b2a8d2c4,
    0xbfde242801b45d0d,
    0xbfecef4c143b5adf,
    0xbff60e582caa34b1,
];
// END GENERATED DB

/// Two bits for each entry of `DB`: the last bits of the corrected result.
// BEGIN GENERATED S2 from exp2/exp2.c s2 (tools/tables)
pub(super) const S2: [u64; 2] = [0x3b216fbd5fd7665f, 0x000000000034c797];
// END GENERATED S2

/// `as_exp2_database` of CORE-MATH: the arguments whose result the
/// double-double of the accurate path does not round correctly, by the bits
/// of the argument, with the correction to the last bits of `f`.
fn as_exp2_database<R: Rounding>(x: f64, f: f64) -> f64 {
    let ix = x.to_bits();
    let (mut a, mut hi) = (0i32, DB.len() as i32 - 1);
    let mut m = (a + hi) / 2;
    while a <= hi {
        let t = DB[m as usize];
        if t < ix {
            a = m + 1;
        } else if t == ix {
            const K: i64 = 8677191773140;
            let p = (S2[(m >> 5) as usize] >> ((m * 2) & 63)) & 3;
            let jf = f.to_bits();
            let dy = f64::from_bits((0x3c90 | (((K >> m) & 1) as u64) << 15) << 48);
            for i in -1i64..=1 {
                let y = jf.wrapping_add_signed(i);
                if y & 3 == p {
                    return round_sum::<R>(f64::from_bits(y), dy);
                }
            }
            // The C loops forever here; the table has a candidate for each entry.
            return f;
        } else {
            hi = m - 1;
        }
        m = (a + hi) / 2;
    }
    f
}

/// The accurate path in round-to-nearest.
pub(super) fn as_exp2_accurate(x: f64) -> f64 {
    accurate_in::<Nearest>(x)
}

/// `as_exp2_accurate` for the other rounding modes: a function of its own, so
/// that the round-to-nearest one stays as it was.
#[inline(never)]
pub(super) fn as_exp2_accurate_with<R: Rounding>(x: f64) -> f64 {
    accurate_in::<R>(x)
}

/// The bits of -1022, the least `x` for which 2^x is a normal double (the
/// C's `ix.u <= 0xc08ff00000000000`).
const NORMAL: u64 = 0xc08ff00000000000;

/// The bits of a double without its sign and exponent.
const MANTISSA: u64 = !0u64 >> 12;

/// The body of both, with the rounding mode `R`.
///
/// In a directed mode the double-double of the C's accurate path is first
/// computed in round-to-nearest arithmetic, and rounded in the mode when its
/// tail is far enough from zero for the sign (which side of the double the
/// exact value is on) to be certain: [`staged`], as `exp`'s. The rest takes
/// the emulation.
#[inline(always)]
fn accurate_in<R: Rounding>(x: f64) -> f64 {
    if R::MODE != RoundingMode::Nearest
        && x.to_bits() <= NORMAL
        && !is_tiny(x)
        && let Some(r) = staged::<R>(x)
    {
        return r;
    }
    emulated_in::<R>(x)
}

/// -0x1.71547652b82fep-54 <= x <= 0x1.71547652b82fdp-53, where the C returns
/// `fma(x, 0.5, 1.0)`.
#[inline(always)]
fn is_tiny(x: f64) -> bool {
    b(0xbc971547652b82fe) <= x && x <= b(0x3ca71547652b82fd)
}

/// The bound under which the tail of the accurate double-double, in
/// round-to-nearest arithmetic, does not tell the side of a double that
/// 2^x is on: 2^-84 (see `exp`).
const TAIL: f64 = b(0x3ab0000000000000);

/// The accurate path of the C in round-to-nearest arithmetic, rounded in the
/// mode `R` by the sign of the tail (the exact error of `fh + fl`), or `None`
/// where the tail is within [`TAIL`] of zero. For a result that is a normal
/// double (`x` from -1022 and not tiny).
#[inline(always)]
fn staged<R: Rounding>(x: f64) -> Option<f64> {
    let (th, tl, fh, fl, k) = double_double::<Nearest>(x);
    let (fh, fl) = combine::<Nearest>(th, tl, fh, fl, k);
    let (s, e) = fasttwosum::<Nearest>(fh, fl);
    round_tail::<R>(s, e, TAIL).map(|r| as_ldexp(r, k >> 12))
}

/// The C's accurate path with every operation rounded in the mode `R`, as the
/// C's are under `fesetround`.
#[inline(always)]
fn emulated_in<R: Rounding>(x: f64) -> f64 {
    let (th, tl, fh, fl, k) = double_double::<R>(x);
    let ie = k >> 12;
    if x.to_bits() <= NORMAL {
        // x >= -1022
        if is_tiny(x) {
            // for -0x1.71547652b82fep-54 <= x <= 0x1.71547652b82fdp-53,
            // 2^x rounds to x to nearest
            return round_fma::<R>(x, 0.5, 1.0);
        }
        let (fh, fl) = combine::<R>(th, tl, fh, fl, k);
        let (mut fh, fl) = fasttwosum::<R>(fh, fl);
        let d = fl.to_bits().wrapping_add(2) & MANTISSA;
        if d <= 2 {
            fh = as_exp2_database::<R>(x, fh);
        }
        as_ldexp(fh, ie)
    } else {
        let (fh, fl) = muldd::<R>(fh, fl, th, tl);
        let (fh, fl) = fastsum::<R>(th, tl, fh, fl);
        let (fh, e) = fasttwosum::<R>(f64::from_bits(((1 - ie) as u64) << 52), fh);
        let fl = round_sum::<R>(fl, e);
        as_todenormal(round_sum::<R>(fh, fl))
    }
}

/// The normal branch's combination of the double-double `fh + fl` (the
/// polynomial) with `th + tl` (2^(k/4096) from the tables).
///
/// When 4096 x is within 0.5 of a multiple of 4096 (`k & 0xfff == 0`) the
/// result is within 2^-13 of a power of two, `th` is 1, and the sum is made
/// with the two fast two-sums of the C, which also moves `fl` by one unit
/// when it is a power of two, so that it is not an exact half way of the
/// final rounding.
#[inline(always)]
fn combine<R: Rounding>(th: f64, tl: f64, fh: f64, fl: f64, k: i64) -> (f64, f64) {
    if k & 0xfff == 0 {
        let (fh, e) = fasttwosum::<R>(th, fh);
        let (fl, e) = fasttwosum::<R>(e, fl);
        let ix = fl.to_bits();
        if ix & MANTISSA == 0 {
            // fl is a power of 2: we assume fl is not zero here
            let d = (((ix ^ e.to_bits()) as i64) >> 63) * 2 + 1;
            return (fh, f64::from_bits(ix.wrapping_add_signed(d)));
        }
        (fh, fl)
    } else {
        let (fh, fl) = muldd::<R>(fh, fl, th, tl);
        fastsum::<R>(th, tl, fh, fl)
    }
}

/// The double-double of the C's accurate path before its last branch:
/// `th + tl` is 2^(k/4096) (a table product), `fh + fl` is
/// 2^(z/4096) - 1 times it, where 4096 x = `k` + `z`; `k` is returned for `ie`
/// and the branch.
#[inline(always)]
fn double_double<R: Rounding>(x: f64) -> (f64, f64, f64, f64, i64) {
    // BEGIN GENERATED CD from exp2/exp2.c cd (tools/tables)
    const CD: [[f64; 2]; 6] = [
        [b(0x3f262e42fefa39ef), b(0x3bbabc9e3b39873e)],
        [b(0x3e4ebfbdff82c58f), b(0xbae5e43a53e44950)],
        [b(0x3d6c6b08d704a0c0), b(0xba0d3a15710d3d83)],
        [b(0x3c83b2ab6fba4e77), b(0x3914dd5d2a5e025a)],
        [b(0x3b95d87fe7a66459), b(0xb83dc47e47beb9dd)],
        [b(0x3aa430912f9fb79d), b(0xb744fcd51fcb7640)],
    ];
    // END GENERATED CD
    let sx = 4096.0 * x;
    let fx = crate::round_ties_even(sx);
    let z = sx - fx;
    let k = fx as i64;
    let i1 = (k & 0x3f) as usize;
    let i0 = ((k >> 6) & 0x3f) as usize;
    let t0h = T0[i0][1];
    let t0l = T0[i0][0];
    let t1h = T1[i1][1];
    let t1l = T1[i1][0];
    let (th, tl) = muldd::<R>(t0h, t0l, t1h, t1l);
    let (fh, fl) = polydd::<R>(z, &CD);
    let (fh, fl) = mulddd::<R>(z, fh, fl);
    (th, tl, fh, fl, k)
}

#[cfg(test)]
mod tests;
