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
// ExNative translated this file into Rust from src/binary64/pow/pow.h of CORE-MATH at the pinned revision 4531625f19bbc37c122cb3a6d3084c00db98a70a.
// Source map: `dint_tod_subnormal` is pow.h lines 223-305, `dint_tod` is lines 307-373, `subnormalize_qint` is lines 401-434 and `qint_tod` is lines 436-523 (without `errno`). Rounding modes: each `switch (fegetround())` is a `match` on the mode `R`, and each floating-point operation of these functions that depends on the hardware mode (`r.f += rd`, the final products, the sums of the constants) is a helper of src/rounding.rs. The exception flags the C raises (`feraiseexcept (FE_UNDERFLOW)` and the hardware flags of the operations) are recorded by the `Flags` argument.

//! The conversions of `cr_pow`'s `dint64_t` and `qint64_t` values to doubles,
//! in the rounding mode `R`, recording the exception flags the C raises.

use super::dint::Dint;
use super::qint::Qint;
use super::status::Flags;
use crate::b;
use crate::rounding::{Rounding, RoundingMode, overflow, round_sum, underflow};
use crate::status::Status;

/// The result of the final product `rf * 2^ex` of `dint_tod` and `qint_tod`
/// for a normal result `ex` (at least -1022): exact, except where the result
/// is beyond the largest double, which is the overflow of the mode (and
/// raises overflow and inexact).
#[inline(always)]
fn scale_normal<R: Rounding, F: Flags>(rf: f64, ex: i64, flags: &mut F) -> f64 {
    let negative = rf.is_sign_negative();
    // The C's cases: 2^1024 <= |a| (the product of the significand and 2^1023
    // doubled, or the two largest doubles) and a significand that rounded up
    // to 2 at the largest exponent.
    if ex > 1023 || (ex == 1023 && rf.abs() == 2.0) {
        if F::ON {
            flags.raise(Status::OVERFLOW | Status::INEXACT);
        }
        return overflow::<R>(negative);
    }
    rf * f64::from_bits((((ex + 1023) & 0x7ff) as u64) << 52)
}

/// The result `r + rd` of `dint_tod` and `qint_tod`: the significand `r`
/// (in [1, 2), with the sign) and the rounding term, summed in the mode.
#[inline(always)]
fn round_significand<R: Rounding, F: Flags>(
    r: u64,
    round_bit: bool,
    sticky: bool,
    negative: bool,
    flags: &mut F,
) -> f64 {
    let mut rd = 0.0f64;
    if round_bit {
        rd += b(0x3ca0000000000000); // 0x1p-53
    }
    if sticky {
        rd += b(0x3c90000000000000); // 0x1p-54
    }
    if negative {
        rd = -rd;
    }
    let _ = &flags;
    round_sum::<R>(f64::from_bits(r | u64::from(negative) << 63), rd)
}

/// `dint_tod_subnormal` of CORE-MATH: rounds `a` to a double in the mode,
/// assuming it is in the subnormal range. `exact` is whether x^y is exact.
fn dint_tod_subnormal<R: Rounding, F: Flags>(a: &Dint, exact: bool, flags: &mut F) -> f64 {
    let ex = (-(1011 + a.ex)) as u64; // ex >= 12
    let negative = a.sgn != 0;
    let mut underflow = true;

    // Shift hi, lo right by ex bits so that the least significant bit of hi
    // corresponds to 2^-1074.
    let ret = if ex >= 64 {
        // All bits disappear: |a| < 2^-1074.
        let least = b(0x0000000000000001); // 0x1p-1074
        match R::MODE {
            RoundingMode::Nearest => {
                let rb = a.hi >> 63; // only used when ex = 64
                let sb = (a.hi << 1) | a.lo; // idem
                let ret = if ex > 64 || rb == 0 || sb == 0 {
                    0.0
                } else {
                    least
                };
                if negative { -ret } else { ret }
            }
            RoundingMode::Downward => {
                if negative {
                    -least
                } else {
                    0.0
                }
            }
            RoundingMode::Upward => {
                if negative {
                    -0.0
                } else {
                    least
                }
            }
            RoundingMode::TowardZero => {
                if negative {
                    -0.0
                } else {
                    0.0
                }
            }
        }
    } else {
        // Now ex < 64.
        let mut hi = a.hi >> ex;
        let rb = (a.hi >> (ex - 1)) & 0x1; // round bit
        let sb = u64::from((a.hi << (65 - ex)) != 0 || a.lo != 0); // sticky bit
        match R::MODE {
            RoundingMode::Nearest => {
                // If ex = 12 there is no underflow when hi rounds to 2^52 and
                // rb = 1 and the next bit is 1 too.
                hi += if sb != 0 { rb } else { hi & rb };
                if ex == 12 && (hi >> 52) != 0 && rb != 0 {
                    let rbb = (a.hi >> (ex - 2)) & 0x1; // next bit after the round bit
                    if rbb != 0 {
                        underflow = false;
                    }
                }
            }
            RoundingMode::Downward => {
                hi += a.sgn & (sb | rb);
                if ex == 12 && (hi >> 52) != 0 && rb != 0 {
                    underflow = false;
                }
            }
            RoundingMode::Upward => {
                hi += u64::from(!negative) & (sb | rb);
                if ex == 12 && (hi >> 52) != 0 && rb != 0 {
                    underflow = false;
                }
            }
            // For rounding towards zero, don't do anything.
            RoundingMode::TowardZero => {}
        }
        // Now hi <= 2^52 stores the low bits of the result (up to sign); if hi
        // has overflowed into 2^52 this is exactly what we want.
        f64::from_bits(hi | (a.sgn << 63))
    };
    // The value is inexact (`dint_tod` is called for values that are not
    // exact powers) and tiny after rounding: underflow, with inexact, as
    // IEEE 754 requires. The C raises underflow only when `exact` is false,
    // and the inexact flag only through the first phase's arithmetic, so
    // that it misses both for a result that `is_exact` takes for exact (the
    // flags are restored) and that is not.
    let _ = exact;
    if F::ON && underflow {
        flags.raise(Status::UNDERFLOW | Status::INEXACT);
    }
    ret
}

/// `dint_tod` of CORE-MATH: converts a `dint64_t` value to a double in the
/// mode `R`. `exact` is whether x^y is exact.
pub(super) fn dint_tod<R: Rounding, F: Flags>(a: &Dint, exact: bool, flags: &mut F) -> f64 {
    // The value converted is never exactly a double (those are exact cases).
    if F::ON {
        flags.raise(Status::INEXACT); // dint_tod
    }
    if a.ex < -1022 {
        return dint_tod_subnormal::<R, F>(a, exact, flags);
    }
    // r is the significand in [1,2), rounded.
    let rf = round_significand::<R, F>(
        (a.hi >> 11) | (0x3ffu64 << 52),
        (a.hi >> 10) & 0x1 != 0,
        (a.hi & 0x3ff) != 0 || a.lo != 0,
        a.sgn != 0,
        flags,
    );
    // The result is a normal double (or beyond the largest).
    scale_normal::<R, F>(rf, a.ex, flags)
}

/// `subnormalize_qint` of CORE-MATH, in the mode `R`, assuming `a.ex > -1075`.
fn subnormalize_qint<R: Rounding>(a: &Qint) -> Qint {
    if a.ex > -1023 {
        return *a;
    }
    let ex = (-(1011 + a.ex)) as u64; // 12 <= ex < 64
    let mut hi = a.hh() >> ex;
    let md = (a.hh() >> (ex - 1)) & 0x1;
    let lo = u64::from((a.hh() & (!0u64 >> ex)) != 0 || a.hl() != 0 || a.lh() != 0 || a.ll() != 0);
    match R::MODE {
        RoundingMode::Nearest => hi += if lo != 0 { md } else { hi & md },
        RoundingMode::Downward => hi += a.sgn & (md | lo),
        RoundingMode::Upward => hi += u64::from(a.sgn == 0) & (md | lo),
        RoundingMode::TowardZero => {}
    }
    let hh = hi << ex;
    let mut r = Qint {
        rh: u128::from(hh) << 64,
        rl: 0,
        ex: a.ex,
        sgn: a.sgn,
    };
    if hh == 0 {
        r.ex += 1;
        r.rh = u128::from(1u64 << 63) << 64;
    }
    r
}

/// `qint_tod` of CORE-MATH: converts a `qint64_t` value to a double in the
/// mode `R`.
pub(super) fn qint_tod<R: Rounding, F: Flags>(a: &Qint, flags: &mut F) -> f64 {
    let negative = a.sgn != 0;
    // The value converted is never exactly a double.
    if F::ON {
        flags.raise(Status::INEXACT); // qint_tod
    }
    // First check the case a.ex == -1075 (adapted from dint_tod_subnormal()).
    if a.ex == -1075 {
        let ex = (-(1011 + a.ex)) as u64;
        // In all cases there is underflow, and the value is inexact.
        if F::ON {
            flags.raise(Status::UNDERFLOW | Status::INEXACT);
        }
        let least = b(0x0000000000000001); // 0x1p-1074
        return match R::MODE {
            RoundingMode::Nearest => {
                let rb = a.hh() >> 63; // only used when ex = 64
                let sb = (a.hh() << 1) != 0 || a.hl() != 0 || a.lh() != 0 || a.ll() != 0;
                let ret = if ex > 64 || rb == 0 || !sb {
                    0.0
                } else {
                    least
                };
                if negative { -ret } else { ret }
            }
            RoundingMode::Downward => {
                if negative {
                    -least
                } else {
                    0.0
                }
            }
            RoundingMode::Upward => {
                if negative {
                    -0.0
                } else {
                    least
                }
            }
            RoundingMode::TowardZero => {
                if negative {
                    -0.0
                } else {
                    0.0
                }
            }
        };
    }

    // Now a.ex > -1075.
    let a = subnormalize_qint::<R>(a);

    let rf = round_significand::<R, F>(
        (a.hh() >> 11) | (0x3ffu64 << 52),
        (a.hh() & 0x400) != 0,
        (a.hh() & 0x3ff) != 0 || a.hl() != 0 || a.lh() != 0 || a.ll() != 0,
        negative,
        flags,
    );

    if a.ex > -1023 {
        // The result is a normal double (or beyond the largest).
        return scale_normal::<R, F>(rf, a.ex, flags);
    }
    // The subnormal case.
    if F::ON {
        flags.raise(Status::UNDERFLOW);
    }
    if a.ex < -1074 {
        // The C computes the product of the two least doubles, which
        // underflows with the sign lost (a negative result would be +0 or
        // +0x1p-1074); the result has its own sign here.
        return underflow::<R>(negative);
    }
    // The significand has no bit below 2^-1074 once scaled: exact.
    rf * f64::from_bits(1u64 << (a.ex + 1074))
}
