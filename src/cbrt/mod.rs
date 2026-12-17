// Correctly-rounded cubic root of binary64 value.
//
// Copyright (c) 2021-2022 Alexei Sibidanov.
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
// ExNative translated this file into Rust from src/binary64/cbrt/cbrt.c of CORE-MATH at the pinned revision 2a0cf1c8ae22c36ac3e6877ecad88447d8b18b1d.
// Source map: `cbrt_with` is `cr_cbrt` (lines 136-255) with the mode of `get_rounding_mode` (lines 79-123) as the type `R`: `rm` is that function's result, and `set_flags` (lines 125-130) is dropped (the flags are `status.rs`'s). Rounding modes: the operations of the C that the mode decides are the two subtractions `y - dy` (the second approximation and the repeated one), which round in the mode (`round_sum`, or `round_sum_biased` where the conditions of its lemma hold); every other operation of the first iteration stays in round-to-nearest here, which CORE-MATH's error bound allows where the test that follows (the C's compares with 2^-75) declines to send the argument to the second iteration; where it sends it, the whole of the C's computation is redone with every operation rounded in the mode (`exact.rs`, the rest of the C from line 187 on), since the sign of a residual 2^-98 below the result is what the second iteration decides on. `hard_cases` is the body of the C's innermost test (lines 207-239). `cbrt` is `cbrt_with::<Nearest>`.

//! Correctly rounded cube root of a binary64 value, in each rounding mode.

mod exact;
mod status;

pub use status::cbrt_status;

use crate::b;
use crate::fma::fma;
use crate::nan::quieted;
use crate::rounding::{Rounding, RoundingMode, round_sum, round_sum_biased};
use exact::{Decoded, exact};

const U0: f64 = b(0x3fd5555555555555); // 0x1.5555555555555p-2
const U1: f64 = b(0x3fcc71c71c71c71c); // 0x1.c71c71c71c71cp-3

/// The correctly rounded cube root of `x` (`cr_cbrt` of CORE-MATH, in
/// round-to-nearest).
pub fn cbrt(x: f64) -> f64 {
    cbrt_with::<crate::Nearest>(x)
}

/// The C's decoding of `x` into what the rest of `cr_cbrt` works from (lines
/// 143-186 of the C and its tables), for the C's rounding mode `rm`; `None` for
/// 0, an infinity and a NaN, which the C returns as `x + x`.
#[inline(always)]
fn decode(x: f64, rm: usize) -> Option<Decoded<'static>> {
    // 2^(1/3) and 2^(2/3), which scale the root of a number in [2, 8).
    // BEGIN GENERATED ESCALE from cbrt/cbrt.c escale (tools/tables)
    const ESCALE: [f64; 3] = [
        b(0x3ff0000000000000),
        b(0x3ff428a2f98d728b),
        b(0x3ff965fea53d6e3d), // 2^(2/3)
    ];
    // END GENERATED ESCALE
    // The polynomial c0+c1*x+c2*x^2+c3*x^3 approximates x^(1/3) on [1,2]
    // with maximal error < 9.2e-5 (attained at x=2).
    // BEGIN GENERATED C from cbrt/cbrt.c c (tools/tables)
    const C: [f64; 4] = [
        b(0x3fe1b0babccfef9c),
        b(0x3fe2c9a3e94d1da5),
        b(0xbfc4dc30b1a1ddba),
        b(0x3f97a8d3e4ec9b07),
    ];
    // END GENERATED C
    // BEGIN GENERATED RSC from cbrt/cbrt.c rsc (tools/tables)
    const RSC: [f64; 6] = [
        b(0x3ff0000000000000),
        b(0xbff0000000000000),
        b(0x3fe0000000000000),
        b(0xbfe0000000000000),
        b(0x3fd0000000000000),
        b(0xbfd0000000000000),
    ];
    // END GENERATED RSC
    // BEGIN GENERATED OFF from cbrt/cbrt.c off (tools/tables)
    const OFF: [f64; 4] = [
        b(0x3ca0000000000000),
        b(0x0000000000000000),
        b(0x0000000000000000),
        b(0x0000000000000000),
    ];
    // END GENERATED OFF
    let hx = x.to_bits();
    let mut mant = hx & (!0u64 >> 12);
    let sign = hx >> 63;
    let mut e = ((hx >> 52) & 0x7ff) as u32;
    if (e.wrapping_add(1) & 0x7ff) < 2 {
        let ix = hx & (!0u64 >> 1);
        if e == 0x7ff || ix == 0 {
            // 0, inf, nan: the caller returns the C's x + x.
            return None;
        }
        let nz = ix.leading_zeros() - 11; // subnormal
        mant <<= nz;
        mant &= !0u64 >> 12;
        e = e.wrapping_sub(nz - 1);
    }
    e = e.wrapping_add(3072);
    let cvt1 = mant | (0x3ffu64 << 52);
    let et = e / 3;
    let it = (e % 3) as usize;
    // 2^(3k+it) <= x < 2^(3k+it+1), with 0 <= it <= 3
    let zz = b((cvt1 + ((it as u64) << 52)) | (sign << 63));
    // cbrt(x) = cbrt(zz)*2^(et-1365) where 1 <= |zz| < 8
    let isc = ESCALE[it].to_bits() | (sign << 63);
    let cvt2 = b(isc);
    let z = b(cvt1);
    // cbrt(zz) = cbrt(z)*isc, where isc encodes 1, 2^(1/3) or 2^(2/3),
    // and 1 <= z < 2
    Some(Decoded {
        z,
        zz,
        scale: cvt2,
        rsc: RSC[it << 1 | sign as usize],
        c: &C,
        off: OFF[rm],
        rm,
        sign,
        et,
    })
}

/// The correctly rounded cube root of `x` in the rounding mode `R`: the
/// result of CORE-MATH's `cr_cbrt` run under `fesetround` of that mode, bit
/// for bit, with the mode chosen by the type `R` ([`Nearest`](crate::Nearest),
/// [`Upward`](crate::Upward), [`Downward`](crate::Downward) or
/// [`TowardZero`](crate::TowardZero)) and never by the hardware.
///
/// The cube root is odd and increasing: the result is the double that mode
/// rounds the exact cube root to (for [`Downward`](crate::Downward) the
/// greatest double not above it, whatever the sign of `x`), so a perfect
/// cube has the same exact result in every mode, and the cube roots of a
/// number and of its negation are negations of each other only in the modes
/// that are symmetric (nearest and toward zero). The cube root of `+-0` and
/// `+-inf` is the argument itself, and of a NaN a NaN, in every mode.
#[inline]
pub fn cbrt_with<R: Rounding>(x: f64) -> f64 {
    // The C's `rm`: 0 for round-to-nearest, 1 downward, 2 upward, 3 toward zero.
    let rm: usize = match R::MODE {
        RoundingMode::Nearest => 0,
        RoundingMode::Downward => 1,
        RoundingMode::Upward => 2,
        RoundingMode::TowardZero => 3,
    };
    let Some(decoded) = decode(x, rm) else {
        // 0, inf, nan: the C's x + x (a signaling NaN is invalid, a flag
        // cbrt_status computes), with the NaN's bits fixed.
        return quieted(x);
    };
    let Decoded {
        z,
        zz,
        scale: cvt2,
        rsc,
        c,
        off,
        sign,
        et,
        ..
    } = decoded;
    let r = 1.0 / z;
    let rr = r * rsc;
    let z2 = z * z;
    let c0 = c[0] + z * c[1];
    let c2 = c[2] + z * c[3];
    let mut y = c0 + z2 * c2;
    let mut y2 = y * y;
    // y is an approximation of z^(1/3)
    let mut h = y2 * (y * r) - 1.0;
    // h determines the error between y and z^(1/3)
    y -= (h * y) * (U0 - U1 * h);
    // The correction corresponds to a cubic variant of Newton's method, with
    // the function f(y) = 1-z/y^3.
    y *= cvt2;
    // Now y is an approximation of zz^(1/3), and rr an approximation of
    // 1/zz. We now perform another iteration of Newton-Raphson, this time
    // with a linear approximation only.
    y2 = y * y;
    let mut y2l = fma(y, y, -y2);
    // y2 + y2l = y^2 exactly
    let mut y3 = y2 * y;
    let mut y3l = fma(y, y2, -y3) + y * y2l;
    // y3 + y3l approximates y^3 with about 106 bits of accuracy
    h = ((y3 - zz) + y3l) * rr;
    let mut dy = h * (y * U0);
    // the approximation of zz^(1/3) is y - dy
    // In a directed mode the sum is `fast_sum`'s where its conditions hold
    // and the C's test does not send the argument to the second iteration,
    // and the mode's sum otherwise (the sum and the test redone exactly), so
    // every argument takes the C's path with the mode's sum, as before.
    let fast = fast_sum::<R>(y, dy);
    let mut y1 = fast.unwrap_or_else(|| round_sum::<R>(y, -dy));
    let (mut residual, mut second) = first_test(y, y1, dy, off);
    if fast.is_some() && second {
        y1 = round_sum::<R>(y, -dy);
        (residual, second) = first_test(y, y1, dy, off);
    }
    // the approximation of zz^(1/3) is now y1 + dy, where |dy| < 1/2 ulp(y)
    // (for rounding to nearest)
    dy = residual;
    if second && R::MODE != RoundingMode::Nearest {
        // The C's second iteration starts from the approximation of its own
        // arithmetic, in the mode: all of the C's operations, in the mode.
        return exact::<R>(&decoded, false).2;
    }
    if second {
        // 0x1p-75
        y2 = y1 * y1;
        y2l = fma(y1, y1, -y2);
        y3 = y2 * y1;
        y3l = fma(y1, y2, -y3) + y1 * y2l;
        h = ((y3 - zz) + y3l) * rr;
        dy = h * (y1 * U0);
        y = round_sum::<R>(y1, -dy);
        dy = (y1 - y) - dy;
        y1 = y;
        let ady = dy.abs();
        let ady0 = (ady - off).abs();
        let ady1 = (ady - (b(0x3cb0000000000000) + off)).abs();
        if ady0 < b(0x39d0000000000000) || ady1 < b(0x39d0000000000000) {
            // 0x1p-98
            y1 = hard_cases(rm, sign, zz, y1);
        }
    }
    let mut cvt3 = y1
        .to_bits()
        .wrapping_add((et as u64).wrapping_sub(342 + 1023) << 52);
    let m0 = (cvt3 << 30) as i64;
    let m1 = m0 >> 63;
    if ((m0 ^ m1) as u64) <= (1u64 << 30) {
        let cvt4 = b(y1.to_bits().wrapping_add(1 << 15) & 0xffff_ffff_ffff_0000);
        if ((cvt4 - y1) - dy).abs() < b(0x3c30000000000000) || zz.abs() == 1.0 {
            // 0x1p-60: an exact result (a perfect cube), or y1 within an
            // ulp of one.
            cvt3 = cvt3.wrapping_add(1 << 15) & 0xffff_ffff_ffff_0000;
        }
    }
    b(cvt3)
}

/// `y - dy` in a directed mode by `round_sum_biased` (one addition after a
/// constant bias), where the lemmas of tests/proofs/cbrt_biased_*.smt2 prove
/// it equal to `y - dy` rounded in the mode for every pair of doubles with
/// 1 + 2^-20 < |y| < 2 - 2^-20 and |dy| < 2^-24 (checked here) on which
/// `first_test` of the result does not fire. `None` elsewhere, and always to
/// nearest.
#[inline(always)]
pub(crate) fn fast_sum<R: Rounding>(y: f64, dy: f64) -> Option<f64> {
    let ay = y.abs();
    let fast = R::MODE != RoundingMode::Nearest
        && ay > b(0x3ff0_0001_0000_0000) // 1 + 2^-20
        && ay < b(0x3fff_ffff_0000_0000) // 2 - 2^-20
        && dy.to_bits() & (!0u64 >> 1) < 0x3e70_0000_0000_0000; // |dy| < 2^-24
    if fast {
        // 2^-53 (1 - 2^-53), the double below half the gap of doubles in [1, 2)
        Some(round_sum_biased::<R>(y, -dy, b(0x3c9f_ffff_ffff_ffff)))
    } else {
        None
    }
}

/// The C's test after the first iteration (lines 199-209): the residual
/// `(y - y1) - dy` of the sum `y1`, and whether it is within 2^-75 of `off` or
/// of 2^-52 + `off` (`off` is off), which sends the argument to the second
/// iteration. For directed roundings ady0 is tiny when dy is tiny, or near
/// ulp(1); for rounding to nearest, when dy is near 1/2 ulp(1) or 3/2 ulp(1).
#[inline(always)]
pub(crate) fn first_test(y: f64, y1: f64, dy: f64, off: f64) -> (f64, bool) {
    let residual = (y - y1) - dy;
    let ady = residual.abs();
    let ady0 = (ady - off).abs();
    let ady1 = (ady - (b(0x3cb0000000000000) + off)).abs(); // 0x1p-52
    let second = ady0 < b(0x3b40000000000000) || ady1 < b(0x3b40000000000000); // 0x1p-75
    (residual, second)
}

/// The arguments the approximation cannot decide: the C's two exceptional
/// values of round-to-nearest and its list for the directed modes, each with
/// the double that is the correctly rounded cube root of the argument.
#[inline(never)]
#[cold]
fn hard_cases(rm: usize, sign: u64, zz: f64, y1: f64) -> f64 {
    // BEGIN GENERATED WLIST from cbrt/cbrt.c wlist (tools/tables)
    const WLIST: [[f64; 2]; 7] = [
        [b(0x3ff3a9ccd7f022db), b(0x3ff1236160ba9b93)], // ~ 0x1.1236160ba9b930000000000001e7e8fap+0
        [b(0x3ff7845d2faac6fe), b(0x3ff23115e657e49c)], // ~ 0x1.23115e657e49c0000000000001d7a799p+0
        [b(0x3ffd1ef81cbbbe71), b(0x3ff388fb44cdcf5a)], // ~ 0x1.388fb44cdcf5a0000000000002202c55p+0
        [b(0x4000a2014f62987c), b(0x3ff46bcbf47dc1e8)], // ~ 0x1.46bcbf47dc1e8000000000000303aa2dp+0
        [b(0x400fe18a044a5501), b(0x3ff95decfec9c904)], // ~ 0x1.95decfec9c9040000000000000159e8ep+0
        [b(0x401a6bb8c803147b), b(0x3ffe05335a6401de)], // ~ 0x1.e05335a6401de00000000000027ca017p+0
        [b(0x401ac8538a031cbd), b(0x3ffe281d87098de8)], // ~ 0x1.e281d87098de80000000000000ee9314p+0
    ];
    // END GENERATED WLIST
    let mut y1 = y1;
    let azz = zz.abs();
    if azz == b(0x4009b78223aa307c) {
        // 0x1.9b78223aa307cp+1 ~ 0x1.79d15d0e8d59b80000000000000ffc3dp+0
        y1 = b(0x3ff79d15d0e8d59c).copysign(zz); // 0x1.79d15d0e8d59cp+0
    }
    if azz == b(0x401a202bfc89ddff) {
        // 0x1.a202bfc89ddffp+2 ~ 0x1.de87aa837820e80000000000001c0f08p+0
        y1 = b(0x3ffde87aa837820f).copysign(zz); // 0x1.de87aa837820fp+0
    }
    if rm > 0 {
        for entry in WLIST {
            if azz == entry[0] {
                let up = if rm as u64 + sign == 2 {
                    b(0x3cb0000000000000)
                } else {
                    0.0
                }; // 0x1p-52
                y1 = (entry[1] + up).copysign(zz);
            }
        }
    }
    y1
}
