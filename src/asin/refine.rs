// Correctly-rounded binary64 arcsine function.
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
// ExNative translated this file into Rust from src/binary64/asin/asin.c of CORE-MATH at the pinned revision 4531625f19bbc37c122cb3a6d3084c00db98a70a.
// Source map: `as_asin_refine` is asin.c lines 250-345 and `as_asin_database` lines 347-end. Rounding modes: the mode `R` decides only the last sum (line 342) and the sums of the table of exceptions (line 392, `round_sum`); everything else stays in round-to-nearest.

//! The accurate path of `cr_asin`.

use super::refine_tables::{DB, S};
use crate::b;
use crate::rounding::dd::{add, fastsum, fasttwosum, mul, muldd, polydd, sub};
use crate::rounding::{Rounding, round_div, round_fma, round_sum, sqrt};

/// `as_asin_refine` of CORE-MATH; `phi` is the fast path's approximation.
pub(super) fn as_asin_refine<R: Rounding>(x: f64, phi: f64) -> f64 {
    // Consider x as sin(phi) then cos(phi) is ch + cl = sqrt(1-x^2)
    // Using angle rotation formula bring the argument close to zero
    // where the asin Taylor expansion works well.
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

    // jf = round(|phi|*64/pi); 0 <= j <= 32. Not on the hot path (this is the
    // accurate path), so the saturating cast does no harm.
    let jf = crate::round_ties_even(mul::<R>(phi.abs(), b(0x40345f306dc9c883)));
    let j = jf as i64;
    let ch_ = S[(32 - j) as usize][1];
    let cl_ = S[(32 - j) as usize][0];
    let sh = S[j as usize][1];
    let sl = S[j as usize][0];

    let ax = x.abs();
    let dsh = sub::<R>(ax, sh);
    let dsl = -sl;
    let dch = sub::<R>(ch, ch_);
    let dcl = sub::<R>(cl, cl_);

    const MAGIC: f64 = b(0x3fb8000000000000);
    let sc = sub::<R>(round_fma::<R>(sh, dch, MAGIC), MAGIC);
    let dsc = round_fma::<R>(sh, dch, -sc);

    let cs = sub::<R>(round_fma::<R>(ch_, dsh, MAGIC), MAGIC);
    let dcs = round_fma::<R>(ch_, dsh, -cs);

    let v = sub::<R>(cs, sc);
    let ch_part = add::<R>(mul::<R>(ch_, dsl), mul::<R>(cl_, dsh));
    let sh_part = add::<R>(mul::<R>(sh, dcl), mul::<R>(sl, dch));
    let dv = sub::<R>(sub::<R>(ch_part, sh_part), sub::<R>(dsc, dcs));
    let (mut v, mut dv) = fasttwosum::<R>(v, dv);
    let sgn = 1.0f64.copysign(x);
    let jt = jf * sgn;
    // jt is the signed table index: -32 <= jt <= 32
    // same table as in acos.c
    // BEGIN GENERATED C from asin/asin.c c (tools/tables)
    const C: [[f64; 2]; 5] = [
        // same table as in acos.c
        [b(0x3ff0000000000000), b(0xb93fc2c76456515b)],
        [b(0x3fc5555555555555), b(0x3c65555555623513)],
        [b(0x3fb3333333333333), b(0x3c49997e3427441b)],
        [b(0x3fa6db6db6db6db7), b(0xbc1cb95ff08658e6)],
        [b(0x3f9f1c71c71c6d5b), b(0x3c3b125bccdcc89e)],
    ];
    // END GENERATED C
    // BEGIN GENERATED CT from asin/asin.c ct (tools/tables)
    const CT: [f64; 3] = [
        b(0x3f96e8ba2ec8cb69),
        b(0x3f91c4ea7a15c997),
        b(0x3f8ca8355d39bb67),
    ];
    // END GENERATED CT
    let (v2, dv2) = muldd::<R>(v, dv, v, dv);
    v *= sgn;
    dv *= sgn;
    let inner = add::<R>(CT[1], mul::<R>(v2, CT[2]));
    let fl = mul::<R>(v2, add::<R>(CT[0], mul::<R>(v2, inner)));
    let (fh, fl) = polydd::<R>(v2, dv2, &C, fl);
    let (fh, fl) = muldd::<R>(v, dv, fh, fl);

    const PIH: f64 = b(0x3fa921fb54442d00);
    const PIL: f64 = b(0x3ca8469898cc5180);
    const PIS: f64 = -b(0x399fc8f8cbb5bf6c);
    // pih+pil+pis approximates pi/2^6
    let mut ph = jt * PIH;
    let mut pl = jt * PIL;
    let mut ps = mul::<R>(jt, PIS);
    // for every integer jt, the initial ph and pl products are exact

    (pl, ps) = fastsum::<R>(fh, fl, pl, ps);
    (ph, pl) = fasttwosum::<R>(ph, pl);
    (pl, ps) = fasttwosum::<R>(pl, ps);
    (ph, pl) = fasttwosum::<R>(ph, pl);
    // (the C's last `ps` is not read again)
    pl = fasttwosum::<R>(pl, ps).0;

    let th = ph.to_bits();
    let mut tl = pl.to_bits();
    let tn = (th & (0x7ffu64 << 52)).wrapping_sub(53u64 << 52);
    tl &= !0u64 >> 1;
    let gap = tn.wrapping_sub(tl);
    // dn=-2 for x=0x1.c373ff4aad79bp-14 (rndn)
    // de=48 for x=0x1.da4e0e6c717a5p-2 (rndz)
    let hard = (gap <= 2) || ((gap >> 52) > 47);
    let mut res = round_sum::<R>(ph, pl);
    if hard {
        res = as_asin_database::<R>(x, res);
    }
    res
}

/// `as_asin_database` of CORE-MATH.
fn as_asin_database<R: Rounding>(x: f64, f: f64) -> f64 {
    let ax = x.abs();
    let mut lo = 0;
    let mut hi = DB.len();
    // binary search with invariant db[a][0] <= x < db[b][0]
    while lo + 1 < hi {
        let m = (lo + hi) / 2;
        if DB[m][0] <= ax {
            lo = m;
        } else {
            hi = m;
        }
    }
    if DB[lo][0] == ax {
        if x > 0.0 {
            round_sum::<R>(DB[lo][1], DB[lo][2])
        } else {
            round_sum::<R>(-DB[lo][1], -DB[lo][2])
        }
    } else {
        f
    }
}
