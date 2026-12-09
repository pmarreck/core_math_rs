// Correctly-rounded power function for two binary64 values.
//
// Copyright (c) 2022-2025 CERN and Inria
// Authors: Tom Hubrecht and Paul Zimmermann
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
// ExNative translated this file into Rust from src/binary64/pow/pow.c of CORE-MATH at the pinned revision 4531625f19bbc37c122cb3a6d3084c00db98a70a.
// Source map: `q_1` is pow.c lines 111-135, `p_1` is lines 311-336, `log_1` is lines 570-648 and `exp_1` is lines 940-1057 (without the `errno` and the exception flags).

//! The fast path of `cr_pow` (phase 1): `log_1` and `exp_1` in double-double arithmetic.

use super::log_tables::LOG_INV;
use super::pow_h::{a_mul, d_mul, fast_sum, fast_two_sum};
use super::tables::{INVERSE, P_1, Q_1, T1, T2};
use crate::b;
use crate::fma::fma;
use crate::nearest_i64;
use crate::rounding::{Nearest, Rounding, round_fma, round_product, round_sum};

/// `q_1` of CORE-MATH: for |z| < 2^-12.905, `qh + ql` approximates exp(z) with
/// relative error < 2^-64.902632 and |ql| <= 2^-51.999.
#[inline(always)]
fn q_1<M: Rounding>(z: f64) -> (f64, f64) {
    let mut q = round_fma::<M>(Q_1[4], z, Q_1[3]);

    q = round_fma::<M>(q, z, Q_1[2]);

    let h0 = round_fma::<M>(q, z, Q_1[1]);

    let (h1, l1) = a_mul::<M>(z, h0);

    fast_sum::<M>(Q_1[0], h1, l1)
}

/// `p_1` of CORE-MATH: for |z| <= 33*2^-13 an integer multiple of 2^-61,
/// `ph + pl` approximates log(1+z)-z with absolute error < 2^-75.492.
#[inline(always)]
fn p_1<M: Rounding>(z: f64) -> (f64, f64) {
    let (wh, wl) = a_mul::<M>(z, z);
    let t = round_fma::<M>(P_1[5], z, P_1[4]);
    let mut u = round_fma::<M>(P_1[3], z, P_1[2]);
    let mut v = round_fma::<M>(P_1[1], z, P_1[0]);
    u = round_fma::<M>(t, wh, u);
    v = round_fma::<M>(u, wh, v);
    u = round_product::<M>(v, wh);
    let ph = round_product::<M>(b(0xbfe0000000000000), wh); // -0.5 * wh
    let pl = round_fma::<M>(u, z, round_product::<M>(b(0xbfe0000000000000), wl));
    (ph, pl)
}

pub(super) const LOG2_H: f64 = b(0x3fe62e42fefa3800); // 0x1.62e42fefa38p-1
pub(super) const LOG2_L: f64 = b(0x3d2ef35793c76730); // 0x1.ef35793c7673p-45

/// `log_1` of CORE-MATH: `(h, l, cancel)` with `h + l` approximating log(x),
/// and `cancel` whether x is close to 1 (the error bound is larger).
#[inline(always)]
pub(super) fn log_1<M: Rounding>(x: f64) -> (f64, f64, usize) {
    let xb = x.to_bits();
    let mut m = xb & (!0u64 >> 12);
    let mut e = ((xb >> 52) & 0x7ff) as i64;

    let t_bits;
    if e != 0 {
        t_bits = m | (0x3ffu64 << 52);
        m += 1u64 << 52;
        e -= 0x3ff;
    } else {
        // Subnormal: normalize.
        let k = m.leading_zeros() - 11;
        e = -0x3fe - i64::from(k);
        m <<= k;
        t_bits = m | (0x3ffu64 << 52);
    }

    // Now 1 <= t < 2, and x = 2^e * t.
    let mut t = f64::from_bits(t_bits);

    // Use sqrt(2) as the pivot: t is brought to [1/sqrt(2), sqrt(2)).
    // BEGIN GENERATED CY from pow/pow.c cy (tools/tables)
    const CY: [f64; 2] = [b(0x3ff0000000000000), b(0x3fe0000000000000)];
    // END GENERATED CY
    // BEGIN GENERATED CM from pow/pow.c cm (tools/tables)
    const CM: [u32; 2] = [44, 45];
    // END GENERATED CM
    let c = usize::from(m >= 0x16a09e667f3bcd);

    e += c as i64;
    let big_e = e as f64;
    let i = m >> CM[c];
    t *= CY[c];

    // Now 181 <= i <= 362.
    let r = INVERSE[(i - 181) as usize];
    let l1 = LOG_INV[(i - 181) as usize][0];
    let l2 = LOG_INV[(i - 181) as usize][1];

    let z = fma(r, t, -1.0); // exact

    let th = round_fma::<M>(big_e, LOG2_H, l1);
    let tl = round_fma::<M>(big_e, LOG2_L, l2);

    let (h, l) = fast_sum::<M>(th, z, tl);
    let (ph, pl) = p_1::<M>(z);
    let (h, l) = fast_sum::<M>(h, ph, round_sum::<M>(l, pl));

    if e == 0 && l.abs() > h.abs() * b(0x3e70000000000000) {
        // 0x1p-24: cancellation, x is close to 1.
        let (h, l) = fast_two_sum::<M>(h, l);
        return (h, l, 1);
    }

    (h, l, 0)
}

// The limits of `exp_1` (RHO1 is increased to avoid a spurious underflow in
// the value of el).
const RHO0: f64 = b(0xc0874910ee4e8a27); // -0x1.74910ee4e8a27p+9
const RHO1: f64 = b(0xc08483b8cca421af); // -0x1.483b8cca421afp+9
const RHO2: f64 = b(0x40862e42e709a95b); // 0x1.62e42e709a95bp+9
const RHO3: f64 = b(0x40862e4316ea5df9); // 0x1.62e4316ea5df9p+9

/// What `exp_1` does with `rh`, before any arithmetic: the cases it settles
/// itself (an overflow or an underflow for sure) and those it leaves to the
/// second phase (NaN as a result).
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Range {
    /// RHO1 <= rh <= RHO2: the result is approximated.
    Normal,
    /// RHO3 < rh: overflow for sure.
    Overflow,
    /// rh < RHO0: underflow for sure.
    Underflow,
    /// A NaN, RHO2 < rh <= RHO3 or RHO0 <= rh < RHO1: the second phase decides.
    Deferred,
}

/// The `Range` of `rh`.
#[inline(always)]
pub(super) fn range(rh: f64) -> Range {
    if rh.is_nan() || rh > RHO2 {
        if !rh.is_nan() && rh > RHO3 {
            return Range::Overflow;
        }
        return Range::Deferred;
    }
    if rh < RHO1 {
        if rh < RHO0 {
            return Range::Underflow;
        }
        return Range::Deferred;
    }
    Range::Normal
}

/// `exp_1` of CORE-MATH: for RHO1 <= rh <= RHO2, |rl/rh| < 2^-23.8899 and
/// |rl| < 2^-14.4187, `(eh, el)` approximates exp(rh+rl) with relative error
/// < 2^-63.78597 and |el/eh| <= 2^-49.2999, multiplied by `s` (+1 or -1).
#[inline(always)]
pub(super) fn exp_1(rh: f64, rl: f64, s: f64) -> (f64, f64) {
    // The first test detects the NaNs.
    if rh.is_nan() || rh > RHO2 {
        if !rh.is_nan() && rh > RHO3 {
            // Overflow for sure: eh = el = +/-DBL_MAX.
            let m = b(0x7fefffffffffffff) * s; // 0x1.fffffffffffffp+1023
            return (m, m);
        }
        // RHO2 < rh <= RHO3 (or NaN): defer to the 2nd phase.
        return (f64::NAN, f64::NAN);
    }

    if rh < RHO1 {
        if rh < RHO0 {
            return (0.0 * s, b(0x0000000000000001) * (b(0x3fe0000000000000) * s)); // 0x1p-1074 * (0.5 * s)
        }
        // RHO0 <= rh < RHO1: defer to the 2nd phase.
        return (f64::NAN, f64::NAN);
    }

    const INVLOG2: f64 = b(0x40b71547652b82fe); // 0x1.71547652b82fep+12
    let k = crate::round_ties_even(rh * INVLOG2);

    const LOG2H: f64 = b(0x3f262e42fefa39ef); // 0x1.62e42fefa39efp-13
    const LOG2L: f64 = b(0x3bbabc9e3b39803f); // 0x1.abc9e3b39803fp-68

    let zh = fma(LOG2H, -k, rh);
    let zl = fma(LOG2L, -k, rl);

    // k is an integer with |k| < 2^22: this is `(int64_t) k` of the C.
    let big_k = nearest_i64(k);
    let m = (big_k >> 12) + 0x3ff;
    let i2 = ((big_k >> 6) & 0x3f) as usize;
    let i1 = (big_k & 0x3f) as usize;

    let (t1h, t1l, t2h, t2l) = (T1[i2][0], T1[i2][1], T2[i1][0], T2[i1][1]);
    let (eh, el) = d_mul::<Nearest>(t2h, t2l, t1h, t1l);

    let (qh, ql) = q_1::<Nearest>(zh + zl);

    let (eh, el) = d_mul::<Nearest>(eh, el, qh, ql);

    // 1 < M < 2047 here, since the possible underflow and overflow were
    // filtered out at the beginning.
    let d = f64::from_bits((m as u64) << 52) * s;
    (eh * d, el * d)
}

/// The approximation of `exp_1` for `Range::Normal`, before its scaling:
/// `(eh, el, d)` with `eh + el` approximating exp(rh+rl) / d, `d` a positive
/// power of two (so that `exp_1(rh, rl, s)` is `(eh * (d * s), el * (d * s))`).
/// The directed rounding modes use it to decide the rounding in the
/// binade of `eh`.
#[inline(always)]
pub(super) fn exp_1_unscaled<M: Rounding>(rh: f64, rl: f64) -> (f64, f64, f64) {
    const INVLOG2: f64 = b(0x40b71547652b82fe); // 0x1.71547652b82fep+12
    let k = crate::round_ties_even(round_product::<M>(rh, INVLOG2));

    const LOG2H: f64 = b(0x3f262e42fefa39ef); // 0x1.62e42fefa39efp-13
    const LOG2L: f64 = b(0x3bbabc9e3b39803f); // 0x1.abc9e3b39803fp-68

    let z_high = round_fma::<M>(LOG2H, -k, rh);
    let z_low = round_fma::<M>(LOG2L, -k, rl);

    let big_k = nearest_i64(k);
    let m = (big_k >> 12) + 0x3ff;
    let i2 = ((big_k >> 6) & 0x3f) as usize;
    let i1 = (big_k & 0x3f) as usize;

    let (t1h, t1l, t2h, t2l) = (T1[i2][0], T1[i2][1], T2[i1][0], T2[i1][1]);
    let (eh, el) = d_mul::<M>(t2h, t2l, t1h, t1l);
    let (q_high, q_low) = q_1::<M>(round_sum::<M>(z_high, z_low));
    let (eh, el) = d_mul::<M>(eh, el, q_high, q_low);
    (eh, el, f64::from_bits((m as u64) << 52))
}

#[cfg(test)]
mod tests {
    use super::{Range, exp_1, exp_1_unscaled, range};
    use crate::rounding::Nearest;

    /// `exp_1_unscaled` is `exp_1` before the scaling, for either sign.
    #[test]
    fn the_unscaled_approximation_is_exp_1_without_its_scaling() {
        let mut state = 0x1234_5678_9abc_def1u64;
        for _ in 0..20_000 {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let rh = (state >> 11) as f64 / (1u64 << 53) as f64 * 1300.0 - 650.0;
            let rl = rh * 1e-20;
            assert!(range(rh) == Range::Normal);
            let (eh, el, d) = exp_1_unscaled::<Nearest>(rh, rl);
            for s in [1.0, -1.0] {
                let (h, l) = exp_1(rh, rl, s);
                assert_eq!(h.to_bits(), (eh * (d * s)).to_bits());
                assert_eq!(l.to_bits(), (el * (d * s)).to_bits());
            }
        }
    }
}
