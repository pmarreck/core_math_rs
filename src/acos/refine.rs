// Correctly-rounded arc cosine of binary64 value.
//
// Copyright (c) 2024-2025 Alexei Sibidanov.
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
// ExNative translated this file into Rust from src/binary64/acos/acos.c of CORE-MATH at the pinned revision 4531625f19bbc37c122cb3a6d3084c00db98a70a.
// Source map: `as_acos_refine` is acos.c lines 292-431 (its tables are in tables.rs). Rounding modes: every operation of it is rounded in the mode `R` (see `rounding/dd.rs`), as the C's under `fesetround`, and the sums of its exceptions (lines 418-422) are `round_sum`.

//! The accurate path of `cr_acos` (`as_acos_refine` of CORE-MATH).

use super::tables::S;
use crate::b;
use crate::rounding::dd::{add, fasttwosum, mul, muldd, polydd, sub, sum};
use crate::rounding::{Rounding, round_div, round_fma, round_sum, sqrt};

/// `phi` is the fast path approximation of acos(x).
pub(super) fn as_acos_refine<R: Rounding>(x: f64, phi: f64) -> f64 {
    // Consider x as cos(phi) then sin(phi) is ch + cl = sqrt(1-x^2)
    // Using angle rotation formula bring the argument close to zero
    // where the asin Taylor expansion works well:
    // acos(x) = asin(sqrt(1-x^2)) for x > 0
    // acos(x) = pi+asin(-sqrt(1-x^2)) for x < 0
    let s2 = mul::<R>(x, x);
    let dx2 = round_fma::<R>(x, x, -s2);
    // s2+dx2 = x^2
    let (c2h, mut c2l) = fasttwosum::<R>(1.0, -s2);
    c2l = sub::<R>(c2l, dx2);
    let (c2h, c2l) = fasttwosum::<R>(c2h, c2l);
    // c2h+c2l approximates 1-x^2

    let ch = sqrt::<R>(c2h).0;
    // let eps = ch^2-c2h, then c2h + c2l = ch^2 + c2l - eps,
    // thus sqrt(c2h + c2l) = sqrt(ch^2*(1+(c2l-eps)/ch^2))
    // ~ ch*(1 + (c2l-eps)/ch^2/2) = ch + (c2l-eps)/ch/2
    let cl = mul::<R>(
        sub::<R>(c2l, round_fma::<R>(ch, ch, -c2h)),
        round_div::<R>(0.5, ch),
    );
    // now ch+cl approximates sqrt(1-x^2)

    // jf = round(|phi-pi/2|*64/pi)
    let jf = crate::round_ties_even(mul::<R>(
        sub::<R>(phi, b(0x3ff921fb54442d18)).abs(),
        b(0x40345f306dc9c883),
    )) as i64;

    // 0 <= jf <= 32
    let ch_ = S[(32 - jf) as usize][1];
    let cl_ = S[(32 - jf) as usize][0];
    let sh = S[jf as usize][1];
    let sl = S[jf as usize][0];
    // Ch+Cl approximates cos(jf*pi/64), Sh+Sl approximates sin(jf*pi/64)
    // thus sin(delta) = (Ch+Cl)*x -/+ (Sh+Sl)*sqrt(1-x^2)
    //                 ~ sgn(x) * [ (Ch+Cl)*|x| - (Sh+Sl)*(ch+cl)]

    let ax = x.abs();
    let dsh = sub::<R>(ax, sh);
    let dsl = -sl;
    let dch = sub::<R>(ch, ch_);
    let dcl = sub::<R>(cl, cl_);
    // now |x| = Sh+Sl + dsh+dsl, ch+cl = Ch+Cl + dch+dcl
    // |dsh|, |dch| < pi/128 < 0.0246

    const MAGIC: f64 = b(0x3fb8000000000000);
    let sc = sub::<R>(round_fma::<R>(sh, dch, MAGIC), MAGIC);
    let dsc = round_fma::<R>(sh, dch, -sc);
    // Sc + dSc approximates Sh*dch, with Sc multiple of 2^-56 and |Sc| < 2^-5

    let cs = sub::<R>(round_fma::<R>(ch_, dsh, MAGIC), MAGIC);
    let dcs = round_fma::<R>(ch_, dsh, -cs);
    // Cs+dCs approximates Ch*dsh, with Cs multiple of 2^-56 and |Cs| < 2^-5

    // exact since |Cs - Sc| multiple of 2^-56 and < 2^-4
    let v = sub::<R>(cs, sc);
    // v approximates Ch*dsh - Sh*dch
    let ch_part = add::<R>(mul::<R>(ch_, dsl), mul::<R>(cl_, dsh));
    let sh_part = add::<R>(mul::<R>(sh, dcl), mul::<R>(sl, dch));
    let dv = sub::<R>(sub::<R>(ch_part, sh_part), sub::<R>(dsc, dcs));
    // v+dv approximates (Ch+Cl)*(dsh+dsl) - (Sh+Sl)*(dch+dcl)
    // thus approximates by sgn(x) * sin(delta)
    let (mut v, mut dv) = fasttwosum::<R>(v, dv);
    let sgn = 1.0f64.copysign(x);
    let jt = 32.0 - (jf as f64) * sgn;
    // pi/2 -/+ jf*pi/64 = jt*pi/64 thus y = jt*pi/64 - delta
    // with 0 <= jt <= 64
    // BEGIN GENERATED C from acos/acos.c c (tools/tables)
    const C: [[f64; 2]; 5] = [
        [b(0x3ff0000000000000), b(0xb93fc2c76456515b)],
        [b(0x3fc5555555555555), b(0x3c65555555623513)],
        [b(0x3fb3333333333333), b(0x3c49997e3427441b)],
        [b(0x3fa6db6db6db6db7), b(0xbc1cb95ff08658e6)],
        [b(0x3f9f1c71c71c6d5b), b(0x3c3b125bccdcc89e)],
    ];
    // END GENERATED C
    // BEGIN GENERATED CT from acos/acos.c ct (tools/tables)
    const CT: [f64; 3] = [
        b(0x3f96e8ba2ec8cb69),
        b(0x3f91c4ea7a15c997),
        b(0x3f8ca8355d39bb67),
    ];
    // END GENERATED CT
    // c[0]*x+c[1]*x^3+...+c[4]*x^9+ct[0]*x^11+...+ct[2]*x^15 is a
    // polynomial approximation of asin(x) at x=0
    let (v2, dv2) = muldd::<R>(v, dv, v, dv);
    v *= -sgn;
    dv *= -sgn;
    let inner = add::<R>(CT[1], mul::<R>(v2, CT[2]));
    let fl = mul::<R>(v2, add::<R>(CT[0], mul::<R>(v2, inner)));
    let (fh, fl) = polydd::<R>(v2, dv2, &C, fl);
    let (fh, fl) = muldd::<R>(v, dv, fh, fl);
    // now fh+fl approximates -delta

    // h+l+s with h=0x1.921fb54442dp-5, l=0x1.8469898cc518p-53,
    // s=-0x1.fc8f8cbb5bf6cp-102 approximates pi/64 with error bounded
    // by 2^-155, thus ph+pl+ps approximates jt*pi/64 with error bounded
    // by 2^-149
    let mut ph = jt * b(0x3fa921fb54442d00);
    let mut pl = b(0x3ca8469898cc5180) * jt;
    let mut ps = mul::<R>(-b(0x399fc8f8cbb5bf6c), jt);
    // since 0 <= jt <= 64, ph and pl are exact
    (pl, ps) = sum::<R>(fh, fl, pl, ps);
    (ph, pl) = fasttwosum::<R>(ph, pl);
    (pl, ps) = fasttwosum::<R>(pl, ps);
    (ph, pl) = fasttwosum::<R>(ph, pl);
    (pl, ps) = fasttwosum::<R>(pl, ps);
    let mut t = pl.to_bits();
    let mut e = ((t >> 52) & 0x7ff) as i64 - 1023;
    e = 52 - (107 + e);
    e = e.max(0);
    e = e.min(52);
    let m = (1u64 << 52) - (1u64 << e);
    if e == 0 {
        e = 64;
    }
    if (t.wrapping_add(1u64 << (e - 1)) & m) == 0 {
        if x == b(0x3feffffffffffdc0) {
            return round_sum::<R>(b(0x3e98000000000024), b(0x3b30000000000000));
        }
        if x == b(0x3fb53ea6c7255e88) {
            return round_sum::<R>(b(0x3ff7cdacb6bbe707), b(0x3c90000000000000));
        }
        if x == b(0x3f4fd737be914578) {
            return round_sum::<R>(b(0x3ff91e006d41d8d8), b(0x3ca8000000000000));
        }
        if x == b(0x3fefffffffffff70) {
            return round_sum::<R>(b(0x3e88000000000009), b(0x3b20000000000000));
        }
        if x == b(0x3fa390e6939cd1a6) {
            return round_sum::<R>(b(0x3ff8856a5d3296a4), -b(0x3920000000000000));
        }
        let w = ps.to_bits();
        if (w ^ t) >> 63 != 0 {
            t = t.wrapping_sub(1);
        } else {
            t = t.wrapping_add(1);
        }
        pl = f64::from_bits(t);
    }
    round_sum::<R>(ph, pl)
}
