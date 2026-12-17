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

//! The accurate path of `cr_log2` (`as_log2_refine` of CORE-MATH): double-double
//! arithmetic in round-to-nearest and the quadripartite tables, with the index
//! computation and the last sum in the rounding mode.

use super::refine_tables::{CL, CY, LL, T1, T2, T3, T4};
use crate::b;
use crate::rounding::dd::{add, fasttwosum, mul, sub};
use crate::rounding::{Rounding, round_fma, round_sum};

/// `adddd` of CORE-MATH: the sum of two double-doubles, every operation in the mode.
#[inline(always)]
fn adddd<R: Rounding>(xh: f64, xl: f64, ch: f64, cl: f64) -> (f64, f64) {
    let s = add::<R>(xh, ch);
    let d = sub::<R>(s, xh);
    let t = add::<R>(sub::<R>(ch, d), add::<R>(xh, sub::<R>(d, s)));
    (s, add::<R>(t, add::<R>(xl, cl)))
}

/// `muldd_acc` of CORE-MATH: the product of two double-doubles, every
/// operation in the mode.
#[inline(always)]
fn muldd_acc<R: Rounding>(xh: f64, xl: f64, ch: f64, cl: f64) -> (f64, f64) {
    let ahlh = mul::<R>(ch, xl);
    let alhh = mul::<R>(cl, xh);
    let ahhh = mul::<R>(ch, xh);
    let ahhl = round_fma::<R>(ch, xh, -ahhh);
    let ahhl = add::<R>(ahhl, add::<R>(alhh, ahlh));
    fasttwosum::<R>(ahhh, ahhl)
}

/// `polydd` of CORE-MATH: a double-double polynomial in a double-double
/// argument, whose last coefficient is added to `l` (the C's `*l`), every
/// operation in the mode.
#[inline(always)]
fn polydd<R: Rounding>(xh: f64, xl: f64, c: &[[f64; 2]], l: f64) -> (f64, f64) {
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

/// The index into the four tables that the C takes from the approximation
/// `a` of log2(x) and the exponent `ed`: the 16 bits after the leading one of
/// `a - ed + 0x1.00008p+0`, whose two sums run in the mode.
#[inline(always)]
fn table_index<R: Rounding>(a: f64, ed: f64) -> u64 {
    let v = round_sum::<R>(round_sum::<R>(a, -ed), b(0x3ff0000800000000)).to_bits();
    v.wrapping_sub(0x3ffu64 << 52) >> (52 - 16)
}

/// The correctly rounded base-2 logarithm of the positive `x`, given `a`,
/// the fast path's approximation of it (the C's `ub`, in the mode).
///
/// The C runs it all under `fesetround`, and so does this: every floating-point
/// operation (the sums of the table index from `a`, the double-double
/// arithmetic, the last sum `v1 + v0`) is rounded in the mode, as the C's is,
/// with the helpers of `rounding::dd`, `round_product` and `round_fma`. The
/// sign of a tail far below the result decides a result that lies very close
/// to a double, and the arithmetic of the mode need not agree with
/// round-to-nearest's on it.
pub(super) fn as_log2_refine<R: Rounding>(x: f64, a: f64) -> f64 {
    let (v1, v0) = refine_pair::<R>(x, a);
    round_sum::<R>(v1, v0)
}

/// The two doubles `v1` and `v0` of the C, whose sum in the mode is the result.
#[inline(always)]
fn refine_pair<R: Rounding>(x: f64, a: f64) -> (f64, f64) {
    let mut t = x.to_bits();
    let ex = (t >> 52) as i32;
    let mut e = ex - 0x3ff;
    if ex == 0 {
        // 0 or subnormal
        let k = t.leading_zeros() as i32;
        e -= k - 12;
        t <<= k - 11;
    }
    t &= !0u64 >> 12;
    t |= 0x3ffu64 << 52;
    let ed = e as f64;
    let i = table_index::<R>(a, ed);
    let i1 = (i >> 12) as usize;
    let i2 = ((i >> 8) & 0xf) as usize;
    let i3 = ((i >> 4) & 0xf) as usize;
    let i4 = (i & 0xf) as usize;
    // The C's sums: `((a + b) + (c + d)) + ed` and `(a + b) + (c + d)`.
    let l0 = add::<R>(
        add::<R>(
            add::<R>(LL[0][i1][0], LL[1][i2][0]),
            add::<R>(LL[2][i3][0], LL[3][i4][0]),
        ),
        ed,
    );
    let l1 = add::<R>(
        add::<R>(LL[0][i1][1], LL[1][i2][1]),
        add::<R>(LL[2][i3][1], LL[3][i4][1]),
    );
    let l2 = add::<R>(
        add::<R>(LL[0][i1][2], LL[1][i2][2]),
        add::<R>(LL[2][i3][2], LL[3][i4][2]),
    );
    let t12 = mul::<R>(T1[i1], T2[i2]);
    let t34 = mul::<R>(T3[i3], T4[i4]);
    let th = mul::<R>(t12, t34);
    let tl = round_fma::<R>(t12, t34, -th);
    let tf = f64::from_bits(t);
    let dh = mul::<R>(th, tf);
    let dl = round_fma::<R>(th, tf, -dh);
    let sh = mul::<R>(tl, tf);
    let sl = round_fma::<R>(tl, tf, -sh);
    let (xh, xl) = fasttwosum::<R>(sub::<R>(dh, 1.0), dl);
    let (xh, xl) = adddd::<R>(xh, xl, sh, sl);
    let inner = add::<R>(CL[1], mul::<R>(xh, CL[2]));
    let sl = mul::<R>(xh, add::<R>(CL[0], mul::<R>(xh, inner)));
    let (sh, sl) = polydd::<R>(xh, xl, &CY, sl);
    let (sh, sl) = muldd_acc::<R>(xh, xl, sh, sl);
    let (sh, sl) = adddd::<R>(sh, sl, l1, l2);
    let (v0, v2) = fasttwosum::<R>(l0, sh);
    let (mut v1, v2) = fasttwosum::<R>(v2, sl);
    let mut tb = v1.to_bits();
    if tb & (!0u64 >> 12) == 0 {
        // even if t and v2 are always of the same sign here, leave it aligned with other functions
        let w = v2.to_bits();
        // d=1 if t and v2 are of the same sign, d=-1 otherwise
        let d = 2 * (((tb ^ w) as i64) >> 63) + 1;
        tb = tb.wrapping_add(d as u64);
        v1 = f64::from_bits(tb);
    }
    (v1, v0)
}

#[cfg(test)]
mod tests {
    //! The table index in each mode against integer arithmetic.

    use super::*;
    use crate::rounding::{Downward, Nearest, RoundingMode, TowardZero, Upward, round_product};

    /// The index for `a` in [-1/2, -1/4] and `ed = -1`, from integers: every
    /// value is a multiple of 2^-54, so the sums are on a grid of integers
    /// (units of 2^-54), and each rounds to the grid of its binade (2 units
    /// in [1/2, 1), 4 units in [1, 2)) in the mode.
    fn reference<R: Rounding>(a: f64) -> u64 {
        let units = (a * (1u64 << 54) as f64) as i64 as i128; // exact: |a| * 2^54 <= 2^53
        let round = |value: i128, grid: i128| -> i128 {
            let (down, rest) = (value.div_euclid(grid) * grid, value.rem_euclid(grid));
            let up = if rest == 0 { down } else { down + grid };
            match R::MODE {
                RoundingMode::Upward => up,
                // Both sums are positive here: toward zero is downward.
                RoundingMode::Downward | RoundingMode::TowardZero => down,
                RoundingMode::Nearest => {
                    if 2 * rest < grid {
                        down
                    } else if 2 * rest > grid || (down / grid) % 2 != 0 {
                        up
                    } else {
                        down
                    }
                }
            }
        };
        // a - ed = a + 1, then + (1 + 2^-17)
        let first = round(units + (1i128 << 54), 2);
        let second = round(first + (1i128 << 54) + (1i128 << 37), 4);
        // the 16 bits after the leading one: (second - 2^54) / 2^38
        ((second - (1i128 << 54)) >> 38) as u64
    }

    /// The arguments whose index the rounding of the sums decides: `a - ed +
    /// 0x1.00008p+0` within a few units of 2^-54 of a multiple of 2^-16 (the
    /// edge between two indices), for several indices.
    fn arguments() -> Vec<f64> {
        let mut values = Vec::new();
        for k in [
            32_769i128, 33_333, 36_000, 40_000, 40_001, 44_444, 45_000, 49_000,
        ] {
            for delta in -6i128..=6 {
                // first sum = k * 2^38 - 2^37 + delta (units of 2^-54): a is that minus 1.
                let units = k * (1i128 << 38) - (1i128 << 37) + delta - (1i128 << 54);
                let a = units as f64 / (1u64 << 54) as f64;
                if (-0.5..=-0.25).contains(&a) {
                    values.push(a);
                }
            }
        }
        values
    }

    fn the_index_is_the_one_of_the_rounded_sums<R: Rounding>() {
        let values = arguments();
        assert!(values.len() > 40);
        let mut differs_from_nearest = 0;
        for a in values {
            assert_eq!(table_index::<R>(a, -1.0), reference::<R>(a), "a = {a:e}");
            differs_from_nearest += (reference::<R>(a) != reference::<Nearest>(a)) as u32;
        }
        // For a directed mode some of them are on the other side of the edge
        // than in round-to-nearest, so a plain sum would fail.
        assert!(R::MODE == RoundingMode::Nearest || differs_from_nearest > 0);
    }

    #[test]
    fn the_index_in_round_to_nearest_is_the_one_of_the_sums() {
        the_index_is_the_one_of_the_rounded_sums::<Nearest>();
    }

    #[test]
    fn the_index_upward_is_the_one_of_the_rounded_sums() {
        the_index_is_the_one_of_the_rounded_sums::<Upward>();
    }

    #[test]
    fn the_index_downward_is_the_one_of_the_rounded_sums() {
        the_index_is_the_one_of_the_rounded_sums::<Downward>();
    }

    #[test]
    fn the_index_toward_zero_is_the_one_of_the_rounded_sums() {
        the_index_is_the_one_of_the_rounded_sums::<TowardZero>();
    }

    /// The C's double-double helpers written with the plain operators (what the
    /// port had before every operation of the accurate path was rounded in the mode).
    mod plain {
        use crate::fma::fma;

        pub fn fasttwosum(x: f64, y: f64) -> (f64, f64) {
            let s = x + y;
            let z = s - x;
            (s, y - z)
        }

        pub fn adddd(xh: f64, xl: f64, ch: f64, cl: f64) -> (f64, f64) {
            let s = xh + ch;
            let d = s - xh;
            (s, ((ch - d) + (xh + (d - s))) + (xl + cl))
        }

        pub fn muldd_acc(xh: f64, xl: f64, ch: f64, cl: f64) -> (f64, f64) {
            let ahlh = ch * xl;
            let alhh = cl * xh;
            let ahhh = ch * xh;
            let mut ahhl = fma(ch, xh, -ahhh);
            ahhl += alhh + ahlh;
            fasttwosum(ahhh, ahhl)
        }

        pub fn polydd(xh: f64, xl: f64, c: &[[f64; 2]], l: f64) -> (f64, f64) {
            let mut i = c.len() - 1;
            let mut ch = c[i][0] + l;
            let mut cl = ((c[i][0] - ch) + l) + c[i][1];
            while i > 0 {
                i -= 1;
                (ch, cl) = muldd_acc(xh, xl, ch, cl);
                let th = ch + c[i][0];
                let tl = (c[i][0] - th) + ch;
                ch = th;
                cl += tl + c[i][1];
            }
            (ch, cl)
        }
    }

    /// In round-to-nearest the helpers are the C's operations, in the C's order.
    #[test]
    fn the_double_double_helpers_in_nearest_are_the_plain_ones() {
        let mut state = 0x1234_5678_9abc_def0u64;
        let mut next = || {
            state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
            let mut z = state;
            z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
            z ^ (z >> 31)
        };
        // A double in [-2, 2] with a random significand, and a small tail.
        let mut value = |scale: u64| {
            let bits = (0x3fe + scale) << 52 | (next() & ((1 << 52) - 1)) | (next() & 1) << 63;
            f64::from_bits(bits)
        };
        for _ in 0..50_000 {
            let (xh, xl, ch, cl) = (value(0), value(0) * 1e-17, value(1), value(0) * 1e-17);
            assert_eq!(
                adddd::<Nearest>(xh, xl, ch, cl),
                plain::adddd(xh, xl, ch, cl)
            );
            assert_eq!(
                muldd_acc::<Nearest>(xh, xl, ch, cl),
                plain::muldd_acc(xh, xl, ch, cl)
            );
            let l = value(0) * 1e-10;
            assert_eq!(
                polydd::<Nearest>(xh, xl, &CY, l),
                plain::polydd(xh, xl, &CY, l)
            );
        }
    }

    /// `refine_pair` written once more, with every operation as the rounding
    /// helper of the mode directly and none of the port's double-double functions: the
    /// C's `as_log2_refine` up to its last sum.
    fn reference_pair<R: Rounding>(x: f64, a: f64) -> (f64, f64) {
        let sum = |p: f64, q: f64| round_sum::<R>(p, q);
        let product = |p: f64, q: f64| round_product::<R>(p, q);
        let fused = |p: f64, q: f64, r: f64| round_fma::<R>(p, q, r);
        let fast2 = |p: f64, q: f64| {
            let s = sum(p, q);
            (s, sum(q, -sum(s, -p)))
        };
        let add2 = |xh: f64, xl: f64, ch: f64, cl: f64| {
            let s = sum(xh, ch);
            let d = sum(s, -xh);
            (s, sum(sum(sum(ch, -d), sum(xh, sum(d, -s))), sum(xl, cl)))
        };
        let mul2 = |xh: f64, xl: f64, ch: f64, cl: f64| {
            let (ahlh, alhh, ahhh) = (product(ch, xl), product(cl, xh), product(ch, xh));
            let ahhl = sum(fused(ch, xh, -ahhh), sum(alhh, ahlh));
            fast2(ahhh, ahhl)
        };
        let mut t = x.to_bits();
        let ex = (t >> 52) as i32;
        let mut e = ex - 0x3ff;
        if ex == 0 {
            let k = t.leading_zeros() as i32;
            e -= k - 12;
            t <<= k - 11;
        }
        let tf = f64::from_bits((t & (!0u64 >> 12)) | (0x3ffu64 << 52));
        let ed = e as f64;
        let i = table_index::<R>(a, ed);
        let (i1, i2, i3, i4) = (
            (i >> 12) as usize,
            ((i >> 8) & 0xf) as usize,
            ((i >> 4) & 0xf) as usize,
            (i & 0xf) as usize,
        );
        let quad = |k: usize| {
            sum(
                sum(LL[0][i1][k], LL[1][i2][k]),
                sum(LL[2][i3][k], LL[3][i4][k]),
            )
        };
        let (l0, l1, l2) = (sum(quad(0), ed), quad(1), quad(2));
        let (t12, t34) = (product(T1[i1], T2[i2]), product(T3[i3], T4[i4]));
        let th = product(t12, t34);
        let tl = fused(t12, t34, -th);
        let dh = product(th, tf);
        let dl = fused(th, tf, -dh);
        let sh = product(tl, tf);
        let sl = fused(tl, tf, -sh);
        let (xh, xl) = fast2(sum(dh, -1.0), dl);
        let (xh, xl) = add2(xh, xl, sh, sl);
        let sl = product(xh, sum(CL[0], product(xh, sum(CL[1], product(xh, CL[2])))));
        // polydd
        let n = CY.len();
        let mut ch = sum(CY[n - 1][0], sl);
        let mut cl = sum(sum(sum(CY[n - 1][0], -ch), sl), CY[n - 1][1]);
        for k in (0..n - 1).rev() {
            (ch, cl) = mul2(xh, xl, ch, cl);
            let th = sum(ch, CY[k][0]);
            let tl = sum(sum(CY[k][0], -th), ch);
            ch = th;
            cl = sum(cl, sum(tl, CY[k][1]));
        }
        let (sh, sl) = mul2(xh, xl, ch, cl);
        let (sh, sl) = add2(sh, sl, l1, l2);
        let (v0, v2) = fast2(l0, sh);
        let (mut v1, v2) = fast2(v2, sl);
        let tb = v1.to_bits();
        if tb & (!0u64 >> 12) == 0 {
            let d = 2 * (((tb ^ v2.to_bits()) as i64) >> 63) + 1;
            v1 = f64::from_bits(tb.wrapping_add(d as u64));
        }
        (v1, v0)
    }

    /// Every operation of the accurate path is rounded in the mode: its two
    /// results `v1` and `v0` (before the last sum) equal those of a second
    /// transcription that uses the mode's rounding helpers directly. A plain
    /// operation anywhere in the path changes them for some arguments (a low
    /// bit of `v1` or `v0`), though the final result almost never moves.
    fn the_accurate_path_rounds_every_operation_in_the_mode<R: Rounding>() {
        let mut state = 0x0fed_cba9_8765_4321u64;
        let mut next = || {
            state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
            let mut z = state;
            z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
            z ^ (z >> 31)
        };
        let mut differs_from_nearest = 0;
        for _ in 0..20_000 {
            // A positive normal or subnormal argument, any exponent.
            let x = f64::from_bits((next() & (!0u64 >> 1)) % 0x7ff0_0000_0000_0000);
            if x == 0.0 || x.to_bits() << 12 == 0 {
                continue;
            }
            let approx = x.log2();
            let pair = refine_pair::<R>(x, approx);
            assert_eq!(pair, reference_pair::<R>(x, approx), "x = {x:e}");
            differs_from_nearest += (pair != refine_pair::<Nearest>(x, approx)) as u32;
        }
        assert!(R::MODE == RoundingMode::Nearest || differs_from_nearest > 1000);
    }

    #[test]
    fn the_accurate_path_rounds_every_operation_upward() {
        the_accurate_path_rounds_every_operation_in_the_mode::<Upward>();
    }

    #[test]
    fn the_accurate_path_rounds_every_operation_downward() {
        the_accurate_path_rounds_every_operation_in_the_mode::<Downward>();
    }

    #[test]
    fn the_accurate_path_rounds_every_operation_toward_zero() {
        the_accurate_path_rounds_every_operation_in_the_mode::<TowardZero>();
    }

    /// `log2` runs the accurate path as it was before the modes (`plain.rs`); the
    /// generic one in round-to-nearest is the same function.
    #[test]
    fn the_accurate_path_in_nearest_is_the_plain_one() {
        let mut state = 0x1357_9bdf_0246_8aceu64;
        for _ in 0..100_000 {
            state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
            let mut z = state;
            z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
            z ^= z >> 31;
            let x = f64::from_bits(z % 0x7ff0_0000_0000_0000);
            if x == 0.0 || x.to_bits() << 12 == 0 {
                continue;
            }
            let approx = x.log2();
            assert_eq!(
                as_log2_refine::<Nearest>(x, approx).to_bits(),
                crate::log2::plain::as_log2_refine(x, approx).to_bits(),
                "x = {x:e}"
            );
        }
    }

    /// The three double-double helpers in a directed mode against a transcription
    /// with the rounding helpers directly, on operands whose tails are not tiny
    /// (so that every operation of each helper rounds, and a plain operation
    /// gives another result for some operands).
    fn the_helpers_round_every_operation_in_the_mode<R: Rounding>() {
        let sum = |p: f64, q: f64| round_sum::<R>(p, q);
        let product = |p: f64, q: f64| round_product::<R>(p, q);
        let fast2 = |p: f64, q: f64| {
            let s = sum(p, q);
            (s, sum(q, -sum(s, -p)))
        };
        let mut state = 0x2468_ace0_1357_9bdfu64;
        let mut next = || {
            state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
            let mut z = state;
            z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
            z ^ (z >> 31)
        };
        // A double with exponent 2^-k (k in 0..4) and a random significand and sign.
        let mut value = |k: u64| {
            f64::from_bits((0x3ff - k) << 52 | (next() & ((1 << 52) - 1)) | (next() & 1) << 63)
        };
        for _ in 0..30_000 {
            let (xh, xl, ch, cl) = (value(0), value(2), value(1), value(3));
            // adddd
            let s = sum(xh, ch);
            let d = sum(s, -xh);
            let t = sum(sum(ch, -d), sum(xh, sum(d, -s)));
            assert_eq!(adddd::<R>(xh, xl, ch, cl), (s, sum(t, sum(xl, cl))));
            // muldd_acc
            let (ahlh, alhh, ahhh) = (product(ch, xl), product(cl, xh), product(ch, xh));
            let ahhl = sum(round_fma::<R>(ch, xh, -ahhh), sum(alhh, ahlh));
            assert_eq!(muldd_acc::<R>(xh, xl, ch, cl), fast2(ahhh, ahhl));
            // polydd
            let l = value(5);
            let n = CY.len();
            let mut qh = sum(CY[n - 1][0], l);
            let mut ql = sum(sum(sum(CY[n - 1][0], -qh), l), CY[n - 1][1]);
            for k in (0..n - 1).rev() {
                (qh, ql) = muldd_acc::<R>(xh, xl, qh, ql);
                let th = sum(qh, CY[k][0]);
                let tl = sum(sum(CY[k][0], -th), qh);
                qh = th;
                ql = sum(ql, sum(tl, CY[k][1]));
            }
            assert_eq!(polydd::<R>(xh, xl, &CY, l), (qh, ql));
        }
    }

    #[test]
    fn the_helpers_round_every_operation_upward() {
        the_helpers_round_every_operation_in_the_mode::<Upward>();
    }

    #[test]
    fn the_helpers_round_every_operation_downward() {
        the_helpers_round_every_operation_in_the_mode::<Downward>();
    }

    #[test]
    fn the_helpers_round_every_operation_toward_zero() {
        the_helpers_round_every_operation_in_the_mode::<TowardZero>();
    }
}
