//! The four IEEE 754 rounding modes as types, and the exact helpers that make
//! the operations whose result the C leaves to the hardware's rounding mode.
//!
//! CORE-MATH's C follows the mode the caller sets with `fesetround`. Rust
//! cannot: LLVM compiles floating-point operations for round-to-nearest, so
//! running them under another hardware mode is undefined behavior, and
//! WebAssembly has no such mode. Here the mode is a type parameter chosen by
//! the caller. A function's fast path stays in round-to-nearest (CORE-MATH's
//! error bounds hold in every mode, so they hold there), with each operation
//! whose result depends on the mode (its rounding test, overflow, underflow,
//! tiny arguments) one of the helpers below. An accurate path does not get
//! that latitude: exp's, computed to nearest, mis-rounded a few hard cases
//! in the directed modes, so it emulates the C's directed arithmetic
//! operation by operation with these helpers. Each is built from
//! round-to-nearest arithmetic and is exact.
//!
//! With the mode a type, `R::MODE` is a constant, so every helper called with
//! [`Nearest`] is the plain operation (`round_sum::<Nearest>(a, b)` is
//! `a + b`) and the code of a round-to-nearest function does not change.

mod a_mul;
mod biased;
mod biased_sum;
pub(crate) mod dd;
pub(crate) mod dd_pair;
mod decide;
mod divide;
mod exact_fma;
#[cfg(feature = "f16")]
mod half;
pub(crate) mod ops;
pub(crate) mod record;
mod scale;
pub(crate) mod scaled;
pub(crate) mod scaled_fast;
mod single;
mod step;
pub(crate) use a_mul::a_mul_in;
pub(crate) use biased::{c_test, round_pair};
pub(crate) use biased_sum::{below_half_gap, round_sum_biased};
pub(crate) use decide::decide;
#[cfg(test)]
pub(crate) use decide::decide_exact;
pub(crate) use divide::round_div;
#[cfg(feature = "f16")]
#[allow(unused_imports)]
pub(crate) use half::to_f16;
#[cfg(test)]
pub(crate) use scale::round_scaled;
pub(crate) use scale::{int_to_f64, scale_pow2, sqrt, square};
pub(crate) use scaled::round_pair_scaled;
pub(crate) use scaled_fast::round_pair_scaled_fast;
pub(crate) use single::{add32, fma32, mul32, to_f32};
pub(crate) use step::{step, step32};

use crate::fma::fma;
use exact_fma::exact_fma;

/// A rounding mode of IEEE 754 binary arithmetic.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RoundingMode {
    /// Round to nearest, ties to even (the default mode).
    Nearest,
    /// Round toward positive infinity.
    Upward,
    /// Round toward negative infinity.
    Downward,
    /// Round toward zero (truncate).
    TowardZero,
}

mod sealed {
    pub trait Sealed {}
}

/// A rounding mode as a type, for the functions that take the mode as a type
/// parameter (such as [`exp_with`](crate::exp_with)). It is implemented by
/// [`Nearest`], [`Upward`], [`Downward`] and [`TowardZero`] only.
pub trait Rounding: sealed::Sealed {
    /// The mode this type stands for.
    const MODE: RoundingMode;
}

macro_rules! mode {
    ($(#[$doc:meta])* $name:ident) => {
        $(#[$doc])*
        #[derive(Clone, Copy, Debug)]
        pub struct $name;
        impl sealed::Sealed for $name {}
        impl Rounding for $name {
            const MODE: RoundingMode = RoundingMode::$name;
        }
    };
}

mode!(
    /// Round to nearest, ties to even: the mode of the plain functions.
    Nearest
);
mode!(
    /// Round toward positive infinity.
    Upward
);
mode!(
    /// Round toward negative infinity.
    Downward
);
mode!(
    /// Round toward zero.
    TowardZero
);

/// The least positive double, 2^-1074.
const LEAST_SUBNORMAL: f64 = f64::from_bits(1);

/// The double after `s` toward positive infinity, for a finite `s`.
///
/// Adding one to the bits of a positive double gives the next one up, across
/// every binade boundary (the largest finite double goes to infinity, as it
/// should). A negative double goes toward zero by subtracting one, and the
/// least negative subnormal goes to -0. Zero goes to the least subnormal.
#[inline(always)]
fn next_up(s: f64) -> f64 {
    if s == 0.0 {
        LEAST_SUBNORMAL
    } else if s > 0.0 {
        f64::from_bits(s.to_bits() + 1)
    } else {
        f64::from_bits(s.to_bits() - 1)
    }
}

/// The double after `s` toward negative infinity, for a finite `s`.
#[inline(always)]
fn next_down(s: f64) -> f64 {
    -next_up(-s)
}

/// The result of an operation that overflows: what the C gets from
/// `0x1p1023 * 0x1p1023` (negated for a negative result) in the mode.
///
/// To nearest it is an infinity. Directed toward the infinity of its sign it
/// is that infinity; directed the other way, or toward zero, it is the
/// largest finite double of its sign, since the exact result is beyond it and
/// the infinity is not between the result and zero.
#[inline(always)]
pub(crate) fn overflow<R: Rounding>(negative: bool) -> f64 {
    let infinity = match R::MODE {
        RoundingMode::Nearest => true,
        RoundingMode::Upward => !negative,
        RoundingMode::Downward => negative,
        RoundingMode::TowardZero => false,
    };
    let magnitude = if infinity { f64::INFINITY } else { f64::MAX };
    if negative { -magnitude } else { magnitude }
}

/// The result of an operation whose exact result is nonzero and smaller than
/// half the least subnormal: what the C gets from `0x1p-1022 * 0x1p-1022`
/// (negated for a negative result) in the mode.
///
/// Nearest and toward zero give a zero of the sign of the result; directed
/// away from zero gives the least subnormal of that sign, and directed toward
/// zero a zero of that sign.
#[inline(always)]
pub(crate) fn underflow<R: Rounding>(negative: bool) -> f64 {
    let away = match R::MODE {
        RoundingMode::Nearest | RoundingMode::TowardZero => false,
        RoundingMode::Upward => !negative,
        RoundingMode::Downward => negative,
    };
    let magnitude = if away { LEAST_SUBNORMAL } else { 0.0 };
    if negative { -magnitude } else { magnitude }
}

/// `s`, the round-to-nearest result of an operation on finite numbers, moved
/// to the result of the mode, given `e`, the exact result minus `s`.
///
/// `s` is the double nearest to the exact result `v`, so `v` lies between `s`
/// and a neighbor of `s` (at most half the gap to that neighbor away, on the
/// side of `e`'s sign), and no double lies between `v` and `s`. Rounding up
/// is then `s` when `e <= 0` and the next double up when `e > 0`; rounding
/// down is symmetric; rounding toward zero is rounding down for a positive
/// result and up for a negative one. This holds at a binade boundary (where
/// the gap below a power of two is half the gap above), at an exact tie (`v`
/// is half way and `e` has the sign of the side that round-to-nearest, ties
/// to even, did not choose) and when `s` is the largest finite double (the
/// next one up is infinity, correct for a `v` beyond it).
#[inline(always)]
pub(crate) fn directed<R: Rounding>(s: f64, e: f64) -> f64 {
    let up = match R::MODE {
        RoundingMode::Nearest | RoundingMode::Downward => false,
        RoundingMode::Upward => e > 0.0,
        RoundingMode::TowardZero => (s < 0.0) & (e > 0.0),
    };
    let down = match R::MODE {
        RoundingMode::Nearest | RoundingMode::Upward => false,
        RoundingMode::Downward => e < 0.0,
        RoundingMode::TowardZero => (s > 0.0) & (e < 0.0),
    };
    step(s, up, down)
}

/// `a + b` rounded in the mode, from round-to-nearest arithmetic: the C's
/// `a + b` under `fesetround`.
///
/// The sum `s = a + b` rounds to nearest, and Fast2Sum (Dekker) on the
/// operands ordered by magnitude gives its error `e = (a + b) - s` exactly:
/// `s - big` and `small - (s - big)` do not round. `s` moves to the result of
/// the mode by `directed`. (TwoSum, used before 2026-12-09, needs no ordering
/// but is not exact everywhere: with operands of opposite signs, one near the
/// largest double and the other large, its `s - a` overflows and its error is
/// not a number, which left the result one place off.) The lemmas
/// tests/proofs/round_sum_*.smt2 state this function for every pair of
/// doubles, in each directed mode. Beyond that:
///
/// - A sum that overflows to nearest (`s` infinite for finite operands) is
///   [`overflow`]; operands that are not finite give `s`, which is the
///   result in every mode (NaN, or the infinity).
/// - A sum that is exactly zero follows IEEE 754's rule for its sign: two
///   zeros of one sign keep it, and otherwise it is +0 in every mode but
///   [`Downward`], where it is -0. Round-to-nearest gives that already
///   except for [`Downward`], where `s` is the sign-blind +0 and the helper
///   returns -0 as soon as either operand has the sign bit set.
/// - A sum in the subnormal range is exact (`e = 0`), as is any sum of
///   doubles whose result is smaller than the operands' least bit.
#[inline(always)]
pub(crate) fn round_sum<R: Rounding>(a: f64, b: f64) -> f64 {
    let s = a + b;
    if R::MODE == RoundingMode::Nearest {
        return s;
    }
    if !s.is_finite() {
        return if a.is_finite() && b.is_finite() {
            overflow::<R>(s < 0.0)
        } else {
            s
        };
    }
    if s == 0.0 {
        return if R::MODE == RoundingMode::Downward
            && (a.is_sign_negative() || b.is_sign_negative())
        {
            -0.0
        } else {
            s
        };
    }
    let (big, small) = if a.abs() >= b.abs() { (a, b) } else { (b, a) };
    let e = small - (s - big);
    directed::<R>(s, e)
}

/// `a * b` rounded in the mode, from round-to-nearest arithmetic and one
/// fused multiply-add.
///
/// The product `s = a * b` rounds to nearest, and the mode needs only the sign
/// of its error `a * b - s`. One fused multiply-add gives it for every finite
/// product: `fma` rounds once, and a nonzero exact value that rounds to zero
/// keeps its sign (IEEE 754, 6.3), so the sign bit of `fma(-a, b, s)` (that is
/// `s - a * b` rounded) is set exactly when `a * b > s`, and that of
/// `fma(a, b, -s)` exactly when `a * b < s`; an exact product gives +0 in
/// both. This covers a product whose error is below the least subnormal, and
/// one that underflows to zero, where the error itself would round to zero.
/// Overflow is [`overflow`]. The lemmas tests/proofs/round_product_*.smt2
/// state this function for every pair of doubles, in each directed mode
/// (until 2026-12-09 it compared `fma(a, b, -s)` with zero, which is right
/// only for products of at least 2^-969, a condition its callers had to
/// meet).
#[inline(always)]
pub(crate) fn round_product<R: Rounding>(a: f64, b: f64) -> f64 {
    let s = a * b;
    if R::MODE == RoundingMode::Nearest {
        return s;
    }
    if !s.is_finite() {
        return if a.is_finite() && b.is_finite() {
            overflow::<R>(s < 0.0)
        } else {
            s
        };
    }
    // a * b > s, and a * b < s
    let above = || fma(-a, b, s).is_sign_negative();
    let below = || fma(a, b, -s).is_sign_negative();
    let (up, down) = match R::MODE {
        RoundingMode::Nearest => (false, false),
        RoundingMode::Upward => (above(), false),
        RoundingMode::Downward => (false, below()),
        RoundingMode::TowardZero => ((s < 0.0) & above(), (s > 0.0) & below()),
    };
    step(s, up, down)
}

/// `a + b` rounded to odd: the exact sum when it is a double, and otherwise
/// the one of the two doubles around it whose last bit is 1.
///
/// The sum `s` rounds to nearest and TwoSum gives its error `e`. The two
/// doubles around an inexact sum are `s` and its neighbor on the side of `e`,
/// and consecutive doubles have last bits of different parity, so if `s` is
/// even the neighbor is the odd one.
#[inline(always)]
fn sum_to_odd(a: f64, b: f64) -> f64 {
    let s = a + b;
    let z = s - a;
    let e = (a - (s - z)) + (b - z);
    if e == 0.0 || s.to_bits() & 1 == 1 {
        s
    } else if e > 0.0 {
        next_up(s)
    } else {
        next_down(s)
    }
}

/// `a * b + c` rounded in the mode with a single rounding, from
/// round-to-nearest arithmetic and one fused multiply-add: the C's
/// `__builtin_fma(a, b, c)` under `fesetround`.
///
/// This is the emulation of Boldo and Melquiond ("Emulation of FMA and
/// correctly rounded sums: proved algorithms using rounding to odd", IEEE
/// Transactions on Computers, 2008): the product is `uh + ul` exactly, `th +
/// tl` is the exact sum of `c` and `uh`, `v` is `tl + ul` rounded to odd, and
/// `th + v` rounded in the mode is the result. Rounding the inner sum to odd
/// keeps whether the exact value is above, below or on `th`'s side of every
/// boundary that the final rounding to 53 bits can ask about (a sticky bit
/// below the last place, which also covers the ties of round-to-nearest).
///
/// The emulation needs the error of the product to be a double (true for a
/// product of at least 2^-969 in magnitude: its last bit is then at least
/// the least subnormal) and no intermediate of TwoSum to overflow (true for
/// a product and an addend below 2^1021). The code checks both, with a
/// nonzero addend, and takes [`fma_edge`] otherwise. An exact cancellation
/// gives +0, or -0 downward.
///
/// Until 2026-12-10 those conditions were the callers' to meet, and nothing
/// checked them in the release builds the tests use. A nonzero product below
/// 2^-969 went through the emulation with an error that is not exact, and a
/// product that rounds to zero or overflows, or a zero or non-finite addend,
/// took `round_sum(round_product(a, b), c)`, two roundings. SMT queries found
/// inputs where each was wrong; `fused_multiply_adds_outside_the_former_contract`
/// holds six, with the C's `fma` under `fesetround` as the expected values.
#[inline(always)]
pub(crate) fn round_fma<R: Rounding>(a: f64, b: f64, c: f64) -> f64 {
    if R::MODE == RoundingMode::Nearest {
        return fma(a, b, c);
    }
    let uh = a * b;
    // A NaN fails every comparison, so it takes the edge path too.
    let (product, addend) = (uh.abs(), c.abs());
    if !((EXACT_PRODUCT..NO_OVERFLOW).contains(&product) && addend > 0.0 && addend < NO_OVERFLOW) {
        return fma_edge::<R>(a, b, c);
    }
    let ul = fma(a, b, -uh);
    let th = c + uh;
    let z = th - c;
    let tl = (c - (th - z)) + (uh - z);
    let v = sum_to_odd(tl, ul);
    let z = round_sum::<R>(th, v);
    // A zero here is an exact cancellation of the product and `c`, both
    // nonzero: +0, or -0 downward.
    if z == 0.0 && R::MODE == RoundingMode::Downward {
        -0.0
    } else {
        z
    }
}

/// 2^-969: a product at least this large in magnitude has an exact error.
const EXACT_PRODUCT: f64 = f64::from_bits(0x0360_0000_0000_0000);
/// 2^1021: a product and an addend below this in magnitude leave TwoSum no
/// intermediate that overflows.
const NO_OVERFLOW: f64 = f64::from_bits(0x7fc0_0000_0000_0000);

/// [`round_fma`] for the operands its emulation does not cover, each case
/// the IEEE 754 operation: an operand that is not finite gives a NaN or an
/// infinity, the same in every mode, which the fused multiply-add to nearest
/// gives; a zero factor makes the product an exact zero, so the result is
/// the sum of that zero and `c` ([`round_sum`]); a zero `c` with a nonzero
/// product leaves the product rounded once ([`round_product`]); the rest
/// (finite nonzero operands with a product below 2^-969 or near overflow, or
/// an addend near overflow) is computed exactly in integers
/// ([`exact_fma`](exact_fma::exact_fma)).
#[cold]
#[inline(never)]
fn fma_edge<R: Rounding>(a: f64, b: f64, c: f64) -> f64 {
    if !(a.is_finite() && b.is_finite() && c.is_finite()) {
        fma(a, b, c)
    } else if a == 0.0 || b == 0.0 {
        round_sum::<R>(a * b, c)
    } else if c == 0.0 {
        round_product::<R>(a, b)
    } else {
        exact_fma::<R>(a, b, c)
    }
}

#[cfg(test)]
pub(crate) mod tests;
