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
// Source map: `as_asin_refine` is asin.c lines 250-345 and `as_asin_database` lines 347-end.

//! The accurate path of `cr_asin`.

use super::refine_tables::{DB, S};
use super::{fastsum, fasttwosum, muldd, polydd};
use crate::b;
use crate::fma::fma;

/// `as_asin_refine` of CORE-MATH; `phi` is the fast path's approximation.
pub(super) fn as_asin_refine(x: f64, phi: f64) -> f64 {
    // Consider x as sin(phi) then cos(phi) is ch + cl = sqrt(1-x^2)
    // Using angle rotation formula bring the argument close to zero
    // where the asin Taylor expansion works well.
    let s2 = x * x;
    let dx2 = fma(x, x, -s2);
    // s2+dx2 = x^2
    let (c2h, mut c2l) = fasttwosum(1.0, -s2);
    c2l -= dx2;
    let (c2h, c2l) = fasttwosum(c2h, c2l);
    // c2h+c2l approximates 1-x^2

    let ch = c2h.sqrt();
    // let eps = ch^2-c2h, then c2h + c2l = ch^2 + c2l - eps,
    // thus sqrt(c2h + c2l) = sqrt(ch^2*(1+(c2l-eps)/ch^2))
    // ~ ch*(1 + (c2l-eps)/ch^2/2) = ch + (c2l-eps)/ch/2
    let cl = (c2l - fma(ch, ch, -c2h)) * (0.5 / ch);
    // now ch+cl approximates sqrt(1-x^2)

    // jf = round(|phi|*64/pi); 0 <= j <= 32. Not on the hot path (this is the
    // accurate path), so the saturating cast does no harm.
    let jf = crate::round_ties_even(phi.abs() * b(0x40345f306dc9c883));
    let j = jf as i64;
    let ch_ = S[(32 - j) as usize][1];
    let cl_ = S[(32 - j) as usize][0];
    let sh = S[j as usize][1];
    let sl = S[j as usize][0];

    let ax = x.abs();
    let dsh = ax - sh;
    let dsl = -sl;
    let dch = ch - ch_;
    let dcl = cl - cl_;

    const MAGIC: f64 = b(0x3fb8000000000000);
    let sc = fma(sh, dch, MAGIC) - MAGIC;
    let dsc = fma(sh, dch, -sc);

    let cs = fma(ch_, dsh, MAGIC) - MAGIC;
    let dcs = fma(ch_, dsh, -cs);

    let v = cs - sc;
    let dv = (ch_ * dsl + cl_ * dsh) - (sh * dcl + sl * dch) - (dsc - dcs);
    let (mut v, mut dv) = fasttwosum(v, dv);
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
    let (v2, dv2) = muldd(v, dv, v, dv);
    v *= sgn;
    dv *= sgn;
    let fl = v2 * (CT[0] + v2 * (CT[1] + v2 * CT[2]));
    let (fh, fl) = polydd(v2, dv2, &C, fl);
    let (fh, fl) = muldd(v, dv, fh, fl);

    const PIH: f64 = b(0x3fa921fb54442d00);
    const PIL: f64 = b(0x3ca8469898cc5180);
    const PIS: f64 = -b(0x399fc8f8cbb5bf6c);
    // pih+pil+pis approximates pi/2^6
    let mut ph = jt * PIH;
    let mut pl = jt * PIL;
    let mut ps = jt * PIS;
    // for every integer jt, the initial ph and pl products are exact

    (pl, ps) = fastsum(fh, fl, pl, ps);
    (ph, pl) = fasttwosum(ph, pl);
    (pl, ps) = fasttwosum(pl, ps);
    (ph, pl) = fasttwosum(ph, pl);
    // (the C's last `ps` is not read again)
    pl = fasttwosum(pl, ps).0;

    let th = ph.to_bits();
    let mut tl = pl.to_bits();
    let tn = (th & (0x7ffu64 << 52)).wrapping_sub(53u64 << 52);
    tl &= !0u64 >> 1;
    let gap = tn.wrapping_sub(tl);
    // dn=-2 for x=0x1.c373ff4aad79bp-14 (rndn)
    // de=48 for x=0x1.da4e0e6c717a5p-2 (rndz)
    let hard = (gap <= 2) || ((gap >> 52) > 47);
    let mut res = ph + pl;
    if hard {
        res = as_asin_database(x, res);
    }
    res
}

/// `as_asin_database` of CORE-MATH.
fn as_asin_database(x: f64, f: f64) -> f64 {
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
            DB[lo][1] + DB[lo][2]
        } else {
            -DB[lo][1] - DB[lo][2]
        }
    } else {
        f
    }
}
