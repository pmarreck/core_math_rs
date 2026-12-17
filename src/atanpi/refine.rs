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
// Source map: `as_atan_refine2` is lines 238-370 (`refine_pair` is its body up to the last sum), `atanpi_asympt` is lines 161-186 and `atanpi_tiny` lines 188-236. The tables `exceptions`, `ch` and `cl` are in exceptions.rs and here. The modes: the pair `(h, l)` of each is formed with the arithmetic of the mode (plain operations in round-to-nearest) and summed by `round_sum`.

//! The accurate path of `atanpi`.

use super::exceptions::{EXCEPTIONS, TINY_EXCEPTIONS};
use super::tables::A;
use super::{ONE_OVER_3PI, ONE_OVER_PIH, ONE_OVER_PIL};
use crate::b;
use crate::rounding::{Rounding, round_div, round_sum};
use crate::sinpi::{add, adddd, fasttwosum, fm, mul, muldd_acc, polydd, sub};

/// `atanpi_asympt` of CORE-MATH, for |x| > 0x1.bep20: the pair `(h, m)` with
/// `h + m` approximating atanpi(x) = +-1/2 - 1/(pi x) + 1/(3 pi x^3) + ...
#[inline(always)]
fn atanpi_asympt<R: Rounding>(x: f64) -> (f64, f64) {
    let h = 0.5f64.copysign(x);
    // approximate 1/x as yh + yl
    let yh = round_div::<R>(1.0, x);
    // Newton's iteration for the inverse is y = y + y*(1-x*y)
    let yl = mul::<R>(yh, fm::<R>(yh, -x, 1.0));
    let (m, l) = muldd_acc::<R>(yh, yl, ONE_OVER_PIH, ONE_OVER_PIL);
    // m + l ~ 1/pi * 1/x
    let m = -m;
    let l = fm::<R>(mul::<R>(ONE_OVER_3PI, yh), mul::<R>(yh, yh), -l);
    // m + l ~ - 1/pi * 1/x + 1/(3pi) * 1/x^3
    let (h, m) = fasttwosum::<R>(h, m);
    let (mut m, l) = fasttwosum::<R>(m, l);
    if m.abs() == b(0x3c80000000000000) {
        // this is 1/2 ulp(atan(x))
        m = if m * l > 0.0 {
            b(0x3c80000000000001).copysign(m)
        } else {
            b(0x3c7fffffffffffff).copysign(m)
        };
    }
    (h, m)
}

/// `atanpi_tiny` of CORE-MATH, for |x| < 0x1.c7p-27: the pair `(h, l)`
/// (`atanpi(x) = x/pi - 1/(3pi) x^3 + O(x^5)`).
#[inline(always)]
fn atanpi_tiny<R: Rounding>(x: f64) -> (f64, f64) {
    let h = mul::<R>(x, ONE_OVER_PIH);
    let l = fm::<R>(x, ONE_OVER_PIH, -h);
    let l = fm::<R>(x, ONE_OVER_PIL, l);
    let l = fm::<R>(mul::<R>(-ONE_OVER_3PI, x), mul::<R>(x, x), l);
    for entry in &TINY_EXCEPTIONS {
        if x.abs() == entry[0] {
            let sign = 1.0f64.copysign(x);
            return (entry[1] * sign, entry[2] * sign);
        }
    }
    (h, l)
}

/// The pair `(v0, v1)` of `as_atan_refine2` before its last sum, in the mode
/// `R`: `x` is the argument, `a` the approximation of atan(x) of the fast
/// path (only its magnitude chooses the row of the table).
#[inline(always)]
fn refine_pair<R: Rounding>(x: f64, a: f64) -> (f64, f64) {
    if x.abs() > b(0x413be00000000000) {
        // 0x1.bep20
        return atanpi_asympt::<R>(x);
    }
    if x.abs() < b(0x3e4c700000000000) {
        // 0x1.c7p-27
        return atanpi_tiny::<R>(x);
    }
    for entry in &EXCEPTIONS {
        if x.abs() == entry[0] {
            let sign = 1.0f64.copysign(x);
            return (entry[1] * sign, entry[2] * sign);
        }
    }
    let phi = add::<R>(mul::<R>(a.abs(), b(0x40545f306dc9c883)), 256.5).to_bits();
    // 256.5 < phi < 384.5; 0 <= i <= 128
    let i = ((phi >> (52 - 8)) & 0xff) as usize;
    let (h, hl) = if i == 128 {
        let h = round_div::<R>(-1.0, x);
        (h, mul::<R>(fm::<R>(h, x, 1.0), h))
    } else {
        let ta = A[i][0].copysign(x);
        let zta = mul::<R>(x, ta);
        let ztal = fm::<R>(x, ta, -zta);
        let zmta = sub::<R>(x, ta);
        let v = add::<R>(1.0, zta);
        let d = sub::<R>(1.0, v);
        let ev = add::<R>(
            sub::<R>(add::<R>(d, zta), sub::<R>(add::<R>(d, v), 1.0)),
            ztal,
        );
        let r = round_div::<R>(1.0, v);
        let rl = mul::<R>(sub::<R>(fm::<R>(r, -v, 1.0), mul::<R>(ev, r)), r);
        let h = mul::<R>(r, zmta);
        (h, add::<R>(fm::<R>(r, zmta, -h), mul::<R>(rl, zmta)))
    };
    let (h2, h2l) = muldd_acc::<R>(h, hl, h, hl);
    let h4 = mul::<R>(h2, h2);
    let (h3, h3l) = muldd_acc::<R>(h, hl, h2, h2l);
    let fl = mul::<R>(
        h2,
        add::<R>(
            add::<R>(CL[0], mul::<R>(h2, CL[1])),
            mul::<R>(h4, add::<R>(CL[2], mul::<R>(h2, CL[3]))),
        ),
    );
    let (f, fl) = polydd::<R>(h2, h2l, &CH, fl);
    let (f, fl) = muldd_acc::<R>(h3, h3l, f, fl);
    let (ah, mut al, mut at);
    if i == 0 {
        ah = h;
        al = f;
        at = fl;
    } else {
        let mut df = 0.0;
        if i < 128 {
            df = 1.0f64.copysign(x) * A[i][1];
        }
        let id = (i as f64).copysign(x);
        // 0x1.921fb54442dp-7 * id is exact (45 bits and 7), the other two products are not.
        ah = b(0x3f8921fb54442d00) * id;
        al = mul::<R>(b(0x3c88469898cc5180), id);
        at = mul::<R>(b(0xb97fc8f8cbb5bf80), id);
        (al, at) = adddd::<R>(al, at, df, 0.0);
        (al, at) = adddd::<R>(al, at, h, hl);
        (al, at) = adddd::<R>(al, at, f, fl);
    }
    let (v0, v2) = fasttwosum::<R>(ah, al);
    let (v1, _) = fasttwosum::<R>(v2, at);
    // now v0 + v1 approximates atan(x)
    muldd_acc::<R>(v0, v1, ONE_OVER_PIH, ONE_OVER_PIL)
}

/// `as_atan_refine2` of CORE-MATH in the mode `R`: the accurate path for
/// 2^-54 <= |x| (`a` is the approximation of atan(x) of the fast path, which
/// only chooses the row of the table). Every floating-point operation is the
/// C's, rounded in the mode, and the last sum is `round_sum`.
#[inline(never)]
pub(super) fn as_atan_refine2<R: Rounding>(x: f64, a: f64) -> f64 {
    let (h, l) = refine_pair::<R>(x, a);
    round_sum::<R>(h, l)
}

/// The table `ch` of atanpi/atanpi.c.
// BEGIN GENERATED CH from atanpi/atanpi.c ch (tools/tables)
const CH: [[f64; 2]; 3] = [
    [b(0xbfd5555555555555), b(0xbc75555555555555)],
    [b(0x3fc999999999999a), b(0xbc6999999999bcb8)],
    [b(0xbfc2492492492492), b(0xbc6249242093c016)],
];
// END GENERATED CH

/// The table `cl` of atanpi/atanpi.c.
// BEGIN GENERATED CL from atanpi/atanpi.c cl (tools/tables)
const CL: [f64; 4] = [
    b(0x3fbc71c71c71c71c),
    b(0xbfb745d1745d1265),
    b(0x3fb3b13b115bcbc4),
    b(0xbfb1107c41ad3253),
];
// END GENERATED CL
