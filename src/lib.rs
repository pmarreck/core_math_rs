//! Correctly rounded binary64 functions, translated from CORE-MATH
//! (<https://core-math.gitlabpages.inria.fr/>) so that a program computes the
//! same bits on every platform.
//!
//! Each function lives in a module of its own that follows the C operation
//! for operation, tables and helpers included. The one fused multiply-add is
//! in `fma`.

#![forbid(unsafe_code)]

mod acos;
mod acosh;
mod asin;
mod asinh;
mod atan;
mod atan2;
mod atanh;
mod cos;
mod cosh;
mod erf;
mod erfc;
mod exp;
mod fma;
mod log;
mod log10;
mod log2;
mod pow;
mod sin;
mod sinh;
mod tan;
mod tanh;

pub use acos::acos;
pub use acosh::acosh;
pub use asin::asin;
pub use asinh::asinh;
pub use atan::atan;
pub use atan2::{atan2, try_atan2};
pub use atanh::atanh;
pub use cos::cos;
pub use cosh::cosh;
pub use erf::erf;
pub use erfc::erfc;
pub use exp::exp;
pub use fma::HARDWARE_FMA;
pub use log::log;
pub use log2::log2;
pub use log10::log10;
pub use pow::{pow, try_pow};
pub use sin::sin;
pub use sinh::sinh;
pub use tan::tan;
pub use tanh::tanh;

/// The error of [`try_atan2`] and [`try_pow`] for an input whose correct
/// rounding the accurate path of CORE-MATH cannot establish, where the C
/// prints a request to report the input and exits.
///
/// It carries the closest result that path reached. That result is within a
/// tiny fraction of an ulp of the exact value, so it is the correctly rounded
/// result or a double next to it. [`atan2`] and [`pow`] return it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RoundingUnproven {
    approximation: f64,
}

impl RoundingUnproven {
    pub(crate) const fn new(approximation: f64) -> Self {
        Self { approximation }
    }

    /// The closest result the accurate path reached: the correctly rounded
    /// result or a double next to it.
    pub const fn approximation(self) -> f64 {
        self.approximation
    }
}

impl std::fmt::Display for RoundingUnproven {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "CORE-MATH cannot establish the correct rounding of this result; the closest result it reached is {:e}",
            self.approximation
        )
    }
}

impl std::error::Error for RoundingUnproven {}

/// The nearest integer to `y` (ties to even, in the default rounding mode), for
/// |y| < 2^51, as an integer. It is what a C `(int64_t)roundeven(y)` gives
/// for such `y`, without the checks of Rust's saturating `as` cast (two
/// compares and two conditional moves) on the critical path: adding
/// 1.5*2^52 rounds `y` to an integer and leaves it in the low bits of the sum.
#[inline(always)]
pub(crate) fn nearest_i64(y: f64) -> i64 {
    (y + b(0x4338000000000000))
        .to_bits()
        .wrapping_sub(0x4338000000000000) as i64
}

/// The negation of the C's `asdouble(asuint64(x) & ~((1 << k) - 1))`, for a
/// positive `x` in [2^(52-k), 2^(53-k)), where the ulp is 2^-k: `-x` with
/// its fraction cleared, the same bits as the C but the sign. A caller
/// computing `t = that - c` writes `-c - neg_clear_fraction(x, k)`, which is
/// exact and the same.
///
/// GCC clears the bits in the vector register (`vandpd`, one cycle). LLVM
/// does so only for a value with no other use, and `x` also gives the table
/// indices, so it moves `x` to a general register and back, about seven
/// cycles on the critical path of cosh, sinh and tanh. `-x` is a value of
/// its own, and its mask needs the sign constant, not the absolute-value
/// one: when the two masks share a constant, LLVM may load it into a
/// register in the integer domain (`vpbroadcastq`, `vpand`), and each
/// crossing between the integer and floating-point domains costs a cycle on
/// Zen 2. `-x` gets `vxorpd` and `vandpd`.
#[inline(always)]
pub(crate) fn neg_clear_fraction(x: f64, k: u32) -> f64 {
    f64::from_bits((-x).to_bits() & !((1u64 << k) - 1))
}

// Comparing as doubles. The first test of cosh, sinh, tanh and atanh, and
// the first two of tan, compare x or |x| as a double where the C compares
// its bits as an integer. They take the same branches: the bits of a NaN
// exceed every threshold, so it fails the C's `<` tests and passes its `>`
// and `>=` ones, and as a double it fails every comparison, so where the
// C's test passes for a NaN the Rust one is `!(ax < T)` or tests for NaN.
//
// The reason is the domain of the vector operations that make |x| or -x. An
// x86 bitwise operation on a vector register runs in the integer domain
// (`vpand`, `vpxor`) or the floating-point one (`vandpd`, `vxorpd`), and on
// Zen 2 each crossing between them costs a cycle. LLVM chooses the domain
// from the instructions around the operation, and moving the bits of x or
// |x| to a general register for the first comparison led it to `vpand` or
// `vpxor` at the start of the critical path, two cycles more than the
// `vandpd` GCC uses. A first comparison as a double keeps the
// floating-point domain.
//
// The later tests stay integer comparisons, as in the C. Where the
// benchmark's inputs make a branch unpredictable (|x| > 5 in cosh and sinh,
// |x| < 1/4 in atanh), comparing as a double there cost 8-16% of
// throughput, most likely because the integer comparison runs on otherwise
// idle units and so resolves a mispredicted branch sooner.

/// A binary64 value from its bits: Rust has no hexadecimal float literal,
/// and CORE-MATH's constants are written as such.
#[inline(always)]
pub(crate) const fn b(bits: u64) -> f64 {
    f64::from_bits(bits)
}

/// The elements of `parts`, in order, as one array of length `N`. A table
/// too long for one file (the 500-line rule) is written in parts, each in a
/// file of its own, and joined here at compile time: a part missing or added
/// makes `N` wrong and the build fail.
pub(crate) const fn join<T: Copy, const N: usize>(parts: &[&[T]]) -> [T; N] {
    let mut joined = [parts[0][0]; N];
    let mut n = 0;
    let mut p = 0;
    while p < parts.len() {
        let mut i = 0;
        while i < parts[p].len() {
            joined[n] = parts[p][i];
            n += 1;
            i += 1;
        }
        p += 1;
    }
    assert!(n == N);
    joined
}
