// Correctly-rounded reciprocal square root of binary64 value.
//
// Copyright (c) 2022-2026 Alexei Sibidanov <sibid@uvic.ca>.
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
// ExNative translated this file into Rust from src/binary64/rsqrt/rsqrt.c of CORE-MATH at the pinned revision 2a0cf1c8ae22c36ac3e6877ecad88447d8b18b1d.
// Source map: `as_rsqrt_refine` is lines 122-169. The mode of `get_rounding_mode` (line 133) is the type `R`: it decides only the last step (lines 160-166).

//! The refinement of `rsqrt`: the reciprocal square root of a double from
//! integer arithmetic, for the arguments the fast path cannot round.

use crate::rounding::{Rounding, RoundingMode};

/// `as_rsqrt_refine`: given `rf`, a double within a few units of the last
/// place of 1/sqrt(`a`), the result of the mode `R` for the positive `a`.
#[inline(never)]
pub(super) fn as_rsqrt_refine<R: Rounding>(rf: f64, a: f64) -> f64 {
    let mut ir = rf.to_bits();
    let mut ia = a.to_bits();
    if ia < 1u64 << 52 {
        // a positive subnormal: normalize the significand, and give the
        // exponent field the parity of the exponent
        let nz = ia.leading_zeros() as i64;
        ia <<= nz - 11;
        ia &= !0u64 >> 12;
        let e = nz - 12;
        ia |= (e as u64) << 52;
    }
    if ia << 11 == 1u64 << 63 {
        // a power of 4: 1/sqrt(a) is exact, and rf is it
        return rf;
    }
    let e = (ia >> 52) & 1;
    let mut rm = (ir << 11 | 1u64 << 63) >> 11;
    let am = ((ia & (!0u64 >> 12)) | 1u64 << 52) << (5 - e);
    let mut rt = u128::from(rm) * u128::from(am);
    let rth = (rt >> 64) as u64;
    let rtl = rt as u64;
    let mut rrt = u128::from(rtl) * u128::from(rm);
    let t0 = rrt as u64;
    let t1 = ((rrt >> 64) as u64).wrapping_add(rth.wrapping_mul(rm));
    rrt = u128::from(t1) << 64 | u128::from(t0);
    let s = (rrt >> 127) as i64;
    let dd = 1 - 2 * s;
    let rts = ((rt << 1) ^ (-s) as u128).wrapping_add(s as u128);
    let am2 = am << 1;
    let mut am20 = am.wrapping_neg();
    let mut prrt;
    loop {
        ir = ir.wrapping_sub(dd as u64);
        prrt = rrt;
        am20 = am20.wrapping_add(am2);
        let tt = rts.wrapping_sub(u128::from(am20));
        rrt = rrt.wrapping_sub(tt);
        if (prrt ^ rrt) >> 127 != 0 {
            break;
        }
    }
    ir = ir.wrapping_add(if rrt >> 127 != 0 { 0 } else { dd as u64 });
    rrt = if rrt >> 127 != 0 { rrt } else { prrt };
    if R::MODE == RoundingMode::Nearest {
        rm = (ir << 11 | 1u64 << 63) >> 11;
        rt = u128::from(rm) * u128::from(am);
        rrt = rrt.wrapping_add(u128::from(am >> 2));
        rrt = rrt.wrapping_add(rt);
        let inc = (rrt >> 127) as u64;
        ir = ir.wrapping_add(inc);
    } else {
        ir = ir.wrapping_add(u64::from(R::MODE == RoundingMode::Upward));
    }
    f64::from_bits(ir)
}
