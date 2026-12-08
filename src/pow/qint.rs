// Correctly-rounded power function for two binary64 values.
//
// Copyright (c) 2022, 2023 CERN and Inria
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
// ExNative translated this file into Rust from src/binary64/pow/qint.h of CORE-MATH at the pinned revision 4531625f19bbc37c122cb3a6d3084c00db98a70a.
// Source map: `Qint` is `qint64_t` (lines 115-151); `addu128` and `subu128` are lines 100-113; `cmp_qint` and `cmp_qint_22` are lines 207-221; `add_qint` is lines 223-360; `add_qint_22` is lines 362-460; `mul_qint` is lines 462-535 (its last lines, shared by every `mul_qint*`, are `mul_tail`); `mul_qint_33` is lines 537-595; `mul_qint_41` is lines 597-646; `mul_qint_31` is lines 648-691; `mul_qint_22` is lines 693-736; `mul_qint_21` is lines 738-768; `mul_qint_11` is lines 770-783 and `mul_qint_2` is lines 785-852. `cp_qint` is a copy of the value; `ONE_Q`, which `cr_pow` does not use, is left out. The constants and tables are in qint_tables.rs and the files of the tables.

//! The `qint64_t` arithmetic of `cr_pow`: a 256-bit significand, an exponent
//! and a sign.

use super::qint_tables::ZERO_Q;

/// `qint64_t`: the number `(-1)^sgn * (hh + hl/2^64 + lh/2^128 + ll/2^192) * 2^(ex-63)`;
/// `rh` is `hh:hl` and `rl` is `lh:ll`.
#[derive(Clone, Copy)]
pub(super) struct Qint {
    pub(super) rh: u128,
    pub(super) rl: u128,
    pub(super) ex: i64,
    pub(super) sgn: u64,
}

/// A `qint64_t` from the fields of the C's initializers (`.hh`, `.hl`, `.lh`, `.ll`, `.ex`, `.sgn`).
pub(super) const fn q(hh: u64, hl: u64, lh: u64, ll: u64, ex: i64, sgn: u64) -> Qint {
    Qint {
        rh: ((hh as u128) << 64) | hl as u128,
        rl: ((lh as u128) << 64) | ll as u128,
        ex,
        sgn,
    }
}

impl Qint {
    /// The upper high part.
    #[inline(always)]
    pub(super) fn hh(&self) -> u64 {
        (self.rh >> 64) as u64
    }

    /// The lower high part.
    #[inline(always)]
    pub(super) fn hl(&self) -> u64 {
        self.rh as u64
    }

    /// The upper low part.
    #[inline(always)]
    pub(super) fn lh(&self) -> u64 {
        (self.rl >> 64) as u64
    }

    /// The lower low part.
    #[inline(always)]
    pub(super) fn ll(&self) -> u64 {
        self.rl as u64
    }
}

/// `addu128` of CORE-MATH: the sum of two 128-bit integers and the carry.
#[inline(always)]
fn addu128(a: u128, b: u128) -> (u128, u128) {
    let r = a.wrapping_add(b);
    (r, u128::from(r < a))
}

/// `subu128` of CORE-MATH: the difference of two 128-bit integers and the borrow.
#[inline(always)]
fn subu128(a: u128, b: u128) -> (u128, bool) {
    let r = a.wrapping_sub(b);
    (r, r > a)
}

#[inline(always)]
fn cmp(a: i64, b: i64) -> i32 {
    i32::from(a > b) - i32::from(a < b)
}

#[inline(always)]
fn cmpu128(a: u128, b: u128) -> i32 {
    i32::from(a > b) - i32::from(a < b)
}

/// `cmp_qint` of CORE-MATH: compares the absolute values of `a` and `b`.
#[inline(always)]
fn cmp_qint(a: &Qint, b: &Qint) -> i32 {
    if cmp(a.ex, b.ex) != 0 {
        cmp(a.ex, b.ex)
    } else if cmpu128(a.rh, b.rh) != 0 {
        cmpu128(a.rh, b.rh)
    } else {
        cmpu128(a.rl, b.rl)
    }
}

/// `cmp_qint_22` of CORE-MATH: like `cmp_qint`, comparing only the upper 2 limbs.
#[inline(always)]
fn cmp_qint_22(a: &Qint, b: &Qint) -> i32 {
    if cmp(a.ex, b.ex) != 0 {
        cmp(a.ex, b.ex)
    } else {
        cmpu128(a.rh, b.rh)
    }
}

/// `add_qint` of CORE-MATH: the sum of two `qint64_t` values, with error
/// bounded by 2 ulps (ulp_256); exact if Sterbenz's theorem applies.
pub(super) fn add_qint(a: &Qint, b: &Qint) -> Qint {
    if a.rh == 0 && a.rl == 0 {
        return *b; // exact
    }
    if b.rh == 0 && b.rl == 0 {
        return *a; // exact
    }

    // Compare the absolute values of a and b.
    match cmp_qint(a, b) {
        0 => {
            // |a| = |b|
            if (a.sgn ^ b.sgn) != 0 {
                return ZERO_Q; // exact
            }
            let mut r = *a;
            r.ex += 1; // exact
            return r;
        }
        -1 => return add_qint(b, a), // |a| < |b|
        _ => {}
    }

    // From now on, |A| > |B|.
    let mut ah = a.rh;
    let mut al = a.rl;
    let mut bh = b.rh;
    let mut bl = b.rl;

    let m_ex = a.ex;
    let k = a.ex - b.ex;

    if k > 0 {
        if k >= 128 {
            bl = if k < 256 { bh >> (k - 128) } else { 0 };
            bh = 0;
        } else {
            // 1 <= k <= 127
            bl = (bl >> k) | (bh << (128 - k));
            bh >>= k;
        }
    }

    // Now add (ah, al) + (bh, bl), with error <= 1 ulp corresponding to the
    // ignored part of (bh, bl).
    let sgn = a.sgn;
    let mut r_ex = m_ex;
    let mut ch;
    let mut cl;

    if (a.sgn ^ b.sgn) != 0 {
        // Subtraction case: a and b have different signs, C = A + (-B).
        ch = ah.wrapping_sub(bh);
        let (c, borrow) = subu128(al, bl);
        cl = c;
        if borrow {
            ch = ch.wrapping_sub(1);
        }
        // We cannot have C=0 since |A| > |B|.
        let lead = |ch: u128, cl: u128| -> u64 {
            let chh = (ch >> 64) as u64;
            let clh = (cl >> 64) as u64;
            if chh != 0 {
                chh.leading_zeros()
            } else if ch != 0 {
                64 + (ch as u64).leading_zeros()
            } else if clh != 0 {
                128 + clh.leading_zeros()
            } else {
                192 + (cl as u64).leading_zeros()
            }
            .into()
        };
        let mut ex = lead(ch, cl);
        // ex < 256 since |A| > |B|. If ex = 0 or ex = 1, the rounding error is
        // bounded by 2 ulps.
        if ex > 0 {
            // Shift A by ex bits to the left, and B by ex-k bits to the left.
            if ex >= 128 {
                ah = al << (ex - 128);
                al = 0;
            } else {
                ah = (ah << ex) | (al >> (128 - ex));
                al <<= ex;
            }
            let sh = ex as i64 - k;
            bh = b.rh;
            bl = b.rl;
            if sh >= 0 {
                if sh >= 128 {
                    bh = bl << (sh - 128);
                    bl = 0;
                } else if sh > 0 {
                    // 1 <= sh < 128
                    bh = (bh << sh) | (bl >> (128 - sh));
                    bl <<= sh;
                }
            } else {
                // sh < 0: shift b by -sh bits to the right.
                let j = -sh;
                if j >= 128 {
                    bl = bh >> (j - 128);
                    bh = 0;
                } else {
                    // 0 < j < 128 (j cannot be 0 since sh < 0)
                    bl = (bh << (128 - j)) | (bl >> j);
                    bh >>= j;
                }
            }
            r_ex -= ex as i64;
            ch = ah.wrapping_sub(bh);
            let (c, borrow) = subu128(al, bl);
            cl = c;
            if borrow {
                ch = ch.wrapping_sub(1);
            }
            // We cannot have C=0 since |A| > |B|.
            ex = lead(ch, cl);
        }
        if ex != 0 {
            ch = (ch << ex) | (cl >> (128 - ex));
            cl <<= ex;
        }
        r_ex -= ex as i64;
        // If ex=0 the error is bounded by 1 ulp (ignored part of B), if ex=1
        // by 2 ulps, and in the case ex>1 by 1 ulp (truncated part of B),
        // which might be multiplied by 2 if the final value of ex is 1.
    } else {
        // Addition case.
        let (c, cy0) = addu128(ah, bh);
        ch = c;
        let mut cy = cy0;
        let (c, cy1) = addu128(al, bl);
        cl = c;
        if cy1 != 0 {
            ch = ch.wrapping_add(1);
            cy += u128::from(ch == 0);
        }
        // 0 <= cy <= 1
        if cy != 0 {
            // Carry in the 256-bit addition.
            cl = (ch << 127) | (cl >> 1);
            ch = (1u128 << 127) | (ch >> 1);
            r_ex += 1;
        }
        // In the addition case, the rounding error is bounded by 1 ulp.
    }

    Qint {
        rh: ch,
        rl: cl,
        ex: r_ex,
        sgn,
    }
}

/// `add_qint_22` of CORE-MATH: like `add_qint`, but only considers the upper 2
/// limbs of `a` and `b`, with rounding error < 2 ulps(128).
pub(super) fn add_qint_22(a: &Qint, b: &Qint) -> Qint {
    if a.rh == 0 {
        return *b; // exact
    }
    if b.rh == 0 {
        return *a; // exact
    }

    // Compare the absolute values of a and b.
    match cmp_qint_22(a, b) {
        0 => {
            // |a| = |b|
            if (a.sgn ^ b.sgn) != 0 {
                return ZERO_Q; // exact
            }
            let mut r = *a;
            r.ex += 1; // exact
            return r;
        }
        -1 => return add_qint_22(b, a), // |a| < |b|
        _ => {}
    }

    // From now on, |A| > |B|.
    let mut ah = a.rh;
    let mut bh = b.rh;

    let m_ex = a.ex;
    let k = a.ex.wrapping_sub(b.ex) as u64;

    if k > 0 {
        bh = if k >= 128 { 0 } else { bh >> k };
    }

    // Now add ah + bh, with error <= 1 ulp corresponding to the ignored part of bh.
    let sgn = a.sgn;
    let mut r_ex = m_ex;
    let mut ch;

    if (a.sgn ^ b.sgn) != 0 {
        // Subtraction case: a and b have different signs, C = A + (-B).
        ch = ah.wrapping_sub(bh);
        // We cannot have ch=0 since |A| > |B|.
        let lead = |ch: u128| -> u64 {
            let chh = (ch >> 64) as u64;
            if chh != 0 {
                u64::from(chh.leading_zeros())
            } else {
                64 + u64::from((ch as u64).leading_zeros())
            }
        };
        let mut ex = lead(ch); // ex < 128 since |A| > |B|
        if ex > 0 {
            // Shift A and B by ex bits to the left; for B, by k bits to the
            // right and ex to the left.
            ah <<= ex;
            if ex >= k {
                bh = b.rh << (ex - k); // since ex < 128, the shift is well defined
            } else {
                bh = b.rh >> (k - ex); // k < 128 here, so this shift is well defined too
            }
            r_ex -= ex as i64;
            ch = ah.wrapping_sub(bh);
            ex = lead(ch);
            // The rounding error is bounded by 1 ulp(128).
        }
        ch <<= ex;
        // If ex=1, the rounding error is multiplied by 2, thus < 2 ulp(128).
        r_ex -= ex as i64;
    } else {
        // Addition case.
        let (c, cy) = addu128(ah, bh);
        ch = c;
        if cy != 0 {
            // Carry in the 128-bit addition.
            ch = (1u128 << 127) | (ch >> 1);
            r_ex += 1;
        }
        // In the addition case, the rounding error is bounded by 1 ulp(128).
    }

    Qint {
        rh: ch,
        rl: 0,
        ex: r_ex,
        sgn,
    }
}

/// The last lines of every `mul_qint*` of CORE-MATH: the significand
/// `t6:t5(high 64 bits):t4(low 64 bits)` normalized, with the exponent and sign
/// of the product of `a` and `b`.
#[inline(always)]
fn mul_tail(t6: u128, t5: u128, t4: u128, a: &Qint, b: &Qint) -> Qint {
    let ex = u64::from((t6 >> 127) == 0);
    let t5 = (t5 << 64) | (t4 & 0xffffffffffffffff);
    let (rh, rl) = if ex != 0 {
        // The previous rounding error is multiplied by 2.
        ((t6 << 1) | (t5 >> 127), t5 << 1)
    } else {
        (t6, t5)
    };
    Qint {
        rh,
        rl,
        ex: a.ex + b.ex + 1 - ex as i64,
        sgn: a.sgn ^ b.sgn,
    }
}

/// `mul_qint` of CORE-MATH: the product of two `qint64_t` numbers, with error < 14 ulps.
pub(super) fn mul_qint(a: &Qint, b: &Qint) -> Qint {
    let r33 = u128::from(a.hh()) * u128::from(b.hh());

    let r32 = u128::from(a.hh()) * u128::from(b.hl());
    let r23 = u128::from(a.hl()) * u128::from(b.hh());

    let r31 = u128::from(a.hh()) * u128::from(b.lh());
    let r13 = u128::from(a.lh()) * u128::from(b.hh());
    let r22 = u128::from(a.hl()) * u128::from(b.hl());

    let r30 = u128::from(a.hh()) * u128::from(b.ll());
    let r03 = u128::from(a.ll()) * u128::from(b.hh());
    let r21 = u128::from(a.hl()) * u128::from(b.lh());
    let r12 = u128::from(a.lh()) * u128::from(b.hl());

    // t3 is the sum of the terms of "degree" 3 divided by 2^64; no overflow
    // since each term is < 2^64.
    let t3 = (r12 >> 64) + (r21 >> 64) + (r03 >> 64) + (r30 >> 64);

    // (c4:1, t4:128) is the sum of the terms of "degree" 3 and 4.
    let (t4, mut c4) = addu128(r22, t3);
    let (t4, c) = addu128(r13, t4);
    c4 += c;
    let (t4, c) = addu128(r31, t4);
    c4 += c;

    // (c5:1, t5:128, low(t4):64) is the sum of the terms of "degree" 3 to 5.
    let (t5, mut c5) = addu128(r23, t4 >> 64);
    let (t5, c) = addu128(r32, t5);
    c5 += c;

    // (t6:128, low(t5):64, low(t4):64) is the sum of the terms of "degree"
    // 3-6; no carry can happen since the full product of the significands is
    // bounded by 2^512.
    let t6 = r33.wrapping_add((c5 << 64) | (t5 >> 64)).wrapping_add(c4);
    mul_tail(t6, t5, t4, a, b)
}

/// `mul_qint_33` of CORE-MATH: like `mul_qint`, but considering only the upper
/// 3 limbs from `a` and `b`, with error < 6 ulps.
pub(super) fn mul_qint_33(a: &Qint, b: &Qint) -> Qint {
    let r33 = u128::from(a.hh()) * u128::from(b.hh());

    let r32 = u128::from(a.hh()) * u128::from(b.hl());
    let r23 = u128::from(a.hl()) * u128::from(b.hh());

    let r31 = u128::from(a.hh()) * u128::from(b.lh());
    let r13 = u128::from(a.lh()) * u128::from(b.hh());
    let r22 = u128::from(a.hl()) * u128::from(b.hl());

    let r21 = u128::from(a.hl()) * u128::from(b.lh());
    let r12 = u128::from(a.lh()) * u128::from(b.hl());

    // t3 is the sum of the terms of "degree" 3 divided by 2^64; no overflow
    // since each term is < 2^64.
    let t3 = (r12 >> 64) + (r21 >> 64);

    let (t4, mut c4) = addu128(r22, t3);
    let (t4, c) = addu128(r13, t4);
    c4 += c;
    let (t4, c) = addu128(r31, t4);
    c4 += c;

    let (t5, mut c5) = addu128(r23, t4 >> 64);
    let (t5, c) = addu128(r32, t5);
    c5 += c;

    let t6 = r33.wrapping_add((c5 << 64) | (t5 >> 64)).wrapping_add(c4);
    mul_tail(t6, t5, t4, a, b)
}

/// `mul_qint_41` of CORE-MATH: like `mul_qint`, but considering only the upper
/// limb from `b`, with error < 2 ulps.
pub(super) fn mul_qint_41(a: &Qint, b: &Qint) -> Qint {
    let r33 = u128::from(a.hh()) * u128::from(b.hh());
    let r23 = u128::from(a.hl()) * u128::from(b.hh());
    let r13 = u128::from(a.lh()) * u128::from(b.hh());
    let r03 = u128::from(a.ll()) * u128::from(b.hh());

    // t3 is the term of "degree" 3 divided by 2^64.
    let t3 = r03 >> 64;

    let (t4, c4) = addu128(r13, t3);
    let (t5, c5) = addu128(r23, t4 >> 64);

    let t6 = r33.wrapping_add((c5 << 64) | (t5 >> 64)).wrapping_add(c4);
    mul_tail(t6, t5, t4, a, b)
}

/// `mul_qint_31` of CORE-MATH: like `mul_qint`, but considering only the 3
/// upper limbs from `a` and the upper limb from `b`, with no error (exact
/// product).
pub(super) fn mul_qint_31(a: &Qint, b: &Qint) -> Qint {
    let r33 = u128::from(a.hh()) * u128::from(b.hh());
    let r23 = u128::from(a.hl()) * u128::from(b.hh());
    let r13 = u128::from(a.lh()) * u128::from(b.hh());

    // t4 is the only term of "degree" 4.
    let t4 = r13;
    let (t5, c5) = addu128(r23, t4 >> 64);

    let t6 = r33.wrapping_add((c5 << 64) | (t5 >> 64));
    mul_tail(t6, t5, t4, a, b)
}

/// `mul_qint_22` of CORE-MATH: like `mul_qint`, but considering only the 2
/// upper limbs from `a` and `b`, with no error (exact product).
pub(super) fn mul_qint_22(a: &Qint, b: &Qint) -> Qint {
    let r33 = u128::from(a.hh()) * u128::from(b.hh());

    let r32 = u128::from(a.hh()) * u128::from(b.hl());
    let r23 = u128::from(a.hl()) * u128::from(b.hh());

    let r22 = u128::from(a.hl()) * u128::from(b.hl());

    let t4 = r22;

    let (t5, mut c5) = addu128(r23, t4 >> 64);
    let (t5, c) = addu128(r32, t5);
    c5 += c;

    let t6 = r33.wrapping_add((c5 << 64) | (t5 >> 64));
    mul_tail(t6, t5, t4, a, b)
}

/// `mul_qint_21` of CORE-MATH: like `mul_qint`, but considering only the 2
/// upper limbs from `a` and the upper limb of `b`, with no error (exact
/// product).
pub(super) fn mul_qint_21(a: &Qint, b: &Qint) -> Qint {
    let r33 = u128::from(a.hh()) * u128::from(b.hh());
    let r23 = u128::from(a.hl()) * u128::from(b.hh());

    let t6 = r33.wrapping_add(r23 >> 64);

    // t5 is `r23 << 64` (the low limb of t4 is zero).
    mul_tail(t6, r23, 0, a, b)
}

/// `mul_qint_11` of CORE-MATH: like `mul_qint`, but considering only the upper
/// limb from `a` and `b`, with no error (exact product).
pub(super) fn mul_qint_11(a: &Qint, b: &Qint) -> Qint {
    let t6 = u128::from(a.hh()) * u128::from(b.hh());
    // ex can be 0 or 1.
    mul_tail(t6, 0, 0, a, b)
}

/// `mul_qint_2` of CORE-MATH: the product of an integer and a `qint64_t`
/// value, with error < 2 ulps.
pub(super) fn mul_qint_2(b: i64, a: &Qint) -> Qint {
    if b == 0 {
        return ZERO_Q; // exact
    }

    let mut c = b.unsigned_abs();
    if c == 1 {
        // exact
        let mut r = *a;
        r.sgn = u64::from(b < 0) ^ a.sgn;
        return r;
    }

    let sgn = u64::from(b < 0) ^ a.sgn;
    let mut r_ex = a.ex + 64;

    // Scale c so that 2^63 <= c < 2^64.
    let k = c.leading_zeros();
    c <<= k;
    r_ex -= i64::from(k);

    let mut t3 = u128::from(a.hh()) * u128::from(c);
    let mut t2 = u128::from(a.hl()) * u128::from(c);
    let mut t1 = u128::from(a.lh()) * u128::from(c);
    let t0 = u128::from(a.ll()) * u128::from(c);

    // t:64 is the term of degree 0 (divided by 2^64).
    let t = t0 >> 64;

    // (cy:1, t1:128) is the sum of the terms of degree 0 and 1.
    let (t1v, cy) = addu128(t, t1);
    t1 = t1v;

    // (cy:1, t2:128, low(t1):64) is the sum of the terms of degree 0 to 2.
    let t = (cy << 64) | (t1 >> 64);
    let (t2v, cy) = addu128(t, t2);
    t2 = t2v;

    // (t3, low(t2):64, low(t1):64) is the sum of the terms of degree 0 to 3.
    t3 = t3.wrapping_add((cy << 64) | (t2 >> 64));

    let ex = ((t3 >> 64) as u64).leading_zeros();

    t2 = (t2 << 64) | (t1 & 0xffffffffffffffff);

    // ex is 0 or 1 because a and c are normalized; only the low part of t0 is
    // ignored, which contributes less than 1 ulp.
    if ex != 0 {
        // The error is scaled by 2, thus less than 2 ulps.
        Qint {
            rh: (t3 << 1) | (t2 >> 127),
            rl: t2 << 1,
            ex: r_ex - 1,
            sgn,
        }
    } else {
        Qint {
            rh: t3,
            rl: t2,
            ex: r_ex,
            sgn,
        }
    }
}
