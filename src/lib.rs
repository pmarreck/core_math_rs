//! Correctly rounded binary64, binary32 and binary16 functions translated from CORE-MATH
//! (<https://core-math.gitlabpages.inria.fr/>) so that a program computes the
//! same bits on every platform.
//!
//! Each function lives in a module of its own that follows the C operation
//! for operation, tables and helpers included. The one fused multiply-add is
//! in `fma`.

#![forbid(unsafe_code)]
// The binary16 functions use Rust's `f16`, behind a feature gate on the pinned nightly
// toolchain: the cargo feature `f16` turns the gate on (see Cargo.toml).
#![cfg_attr(feature = "f16", feature(f16))]

mod acos;
mod acosh;
mod acospi;
mod asin;
mod asinh;
mod asinpi;
mod atan;
mod atan2;
mod atan2f;
mod atan2pi;
mod atan2pif;
mod atanh;
mod atanpi;
mod cbrt;
mod compoundf;
mod cos;
#[cfg(feature = "f16")]
mod cosf16;
mod cosh;
mod cospi;
mod erf;
mod erfc;
mod exp;
mod exp10;
mod exp10m1;
mod exp2;
mod exp2m1;
mod exp_family;
mod expf;
#[cfg(feature = "f16")]
mod expf16;
mod expm1;
mod fma;
mod hyperbolic;
mod hypot;
mod hypotf;
mod lgamma;
mod log;
mod log10;
#[cfg(feature = "f16")]
mod log10f16;
mod log10p1;
mod log1p;
mod log2;
#[cfg(feature = "f16")]
mod log2f16;
mod log2p1;
mod logf;
#[cfg(feature = "f16")]
mod logf16;
mod modefloat;
mod nan;
mod pow;
mod powf;
#[cfg(test)]
mod proof_vectors;
mod rounding;
mod rsqrt;
#[cfg(feature = "f16")]
mod rsqrtf16;
mod sin;
mod sincos;
mod sinf;
#[cfg(feature = "f16")]
mod sinf16;
mod sinh;
mod sinpi;
#[cfg(feature = "f16")]
mod sqrtf16;
mod status;
mod tan;
#[cfg(feature = "f16")]
mod tanf16;
mod tanh;
mod tanpi;
mod tgamma;

pub use acos::{acos, acos_status, acos_with};
pub use acosh::{acosh, acosh_status, acosh_with};
pub use acospi::{acospi, acospi_status, acospi_with};
pub use asin::{asin, asin_status, asin_with};
pub use asinh::{asinh, asinh_status, asinh_with};
pub use asinpi::{asinpi, asinpi_status, asinpi_with};
pub use atan::{atan, atan_status, atan_with};
pub use atan2::{atan2, atan2_status, atan2_with, try_atan2};
pub use atan2f::{atan2f, atan2f_status, atan2f_with};
pub use atan2pi::{atan2pi, atan2pi_status, atan2pi_with};
pub use atan2pif::{atan2pif, atan2pif_status, atan2pif_with};
pub use atanh::{atanh, atanh_status, atanh_with};
pub use atanpi::{atanpi, atanpi_status, atanpi_with};
pub use cbrt::{cbrt, cbrt_status, cbrt_with};
pub use compoundf::{compoundf, compoundf_status, compoundf_with};
pub use cos::{cos, cos_status, cos_with};
#[cfg(feature = "f16")]
pub use cosf16::{cosf16, cosf16_status, cosf16_with};
pub use cosh::{cosh, cosh_status, cosh_with};
pub use cospi::{cospi, cospi_status, cospi_with};
pub use erf::{erf, erf_status, erf_with};
pub use erfc::{erfc, erfc_status, erfc_with};
pub use exp::{exp, exp_status, exp_with};
pub use exp2::{exp2, exp2_status, exp2_with};
pub use exp2m1::{exp2m1, exp2m1_status, exp2m1_with};
pub use exp10::{exp10, exp10_status, exp10_with};
pub use exp10m1::{exp10m1, exp10m1_status, exp10m1_with};
pub use expf::{expf, expf_status, expf_with};
#[cfg(feature = "f16")]
pub use expf16::{expf16, expf16_status, expf16_with};
pub use expm1::{expm1, expm1_status, expm1_with};
pub use fma::HARDWARE_FMA;
pub use hypot::{hypot, hypot_status, hypot_with};
pub use hypotf::{hypotf, hypotf_status, hypotf_with};
pub use lgamma::{lgamma, lgamma_r, lgamma_r_status, lgamma_r_with, lgamma_status, lgamma_with};
pub use log::{log, log_status, log_with};
pub use log1p::{log1p, log1p_status, log1p_with};
pub use log2::{log2, log2_status, log2_with};
#[cfg(feature = "f16")]
pub use log2f16::{log2f16, log2f16_status, log2f16_with};
pub use log2p1::{log2p1, log2p1_status, log2p1_with};
pub use log10::{log10, log10_status, log10_with};
#[cfg(feature = "f16")]
pub use log10f16::{log10f16, log10f16_status, log10f16_with};
pub use log10p1::{log10p1, log10p1_status, log10p1_with};
pub use logf::{logf, logf_status, logf_with};
#[cfg(feature = "f16")]
pub use logf16::{logf16, logf16_status, logf16_with};
pub use pow::{pow, pow_status, pow_with, try_pow};
pub use powf::{powf, powf_status, powf_with};
pub use rounding::{Downward, Nearest, Rounding, RoundingMode, TowardZero, Upward};
pub use rsqrt::{rsqrt, rsqrt_status, rsqrt_with};
#[cfg(feature = "f16")]
pub use rsqrtf16::{rsqrtf16, rsqrtf16_status, rsqrtf16_with};
pub use sin::{sin, sin_status, sin_with};
pub use sincos::{sincos, sincos_status, sincos_with};
pub use sinf::{sinf, sinf_status, sinf_with};
#[cfg(feature = "f16")]
pub use sinf16::{sinf16, sinf16_status, sinf16_with};
pub use sinh::{sinh, sinh_status, sinh_with};
pub use sinpi::{sinpi, sinpi_status, sinpi_with};
#[cfg(feature = "f16")]
pub use sqrtf16::{sqrtf16, sqrtf16_status, sqrtf16_with};
pub use status::Status;
pub use tan::{tan, tan_status, tan_with};
#[cfg(feature = "f16")]
pub use tanf16::{tanf16, tanf16_status, tanf16_with};
pub use tanh::{tanh, tanh_status, tanh_with};
pub use tanpi::{tanpi, tanpi_status, tanpi_with};
pub use tgamma::{tgamma, tgamma_status, tgamma_with};

/// The error of [`try_atan2`] and [`try_pow`] for an input whose correct
/// rounding the accurate path of CORE-MATH cannot establish, where the C
/// prints a request to report the input and exits.
///
/// It carries the closest result that path reached. That result is within a
/// tiny fraction of an ulp of the exact value, so it is the correctly rounded
/// result or a double next to it. [`atan2`] and [`pow`] return it.
///
/// No input is currently known to trigger this error. The scaled
/// exceptional cases of atan2 with subnormal `y` are now decided.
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

/// `y.round_ties_even()`, the C's `roundeven`. On x86-64 without SSE4.1 (a
/// baseline build) Rust calls the C library's `rint` for it, out of line;
/// this computes it inline there instead. Below 2^52, adding 2^52 to |y|
/// rounds it to an integer, ties to even, and subtracting 2^52 is exact; the
/// sign is `y`'s (so -0.3 gives -0). From 2^52 on, and for infinities and
/// NaN, `y` is its own rounding.
#[inline(always)]
pub(crate) fn round_ties_even(y: f64) -> f64 {
    #[cfg(all(target_arch = "x86_64", not(target_feature = "sse4.1")))]
    {
        let a = y.abs();
        if a < b(0x4330000000000000) {
            ((a + b(0x4330000000000000)) - b(0x4330000000000000)).copysign(y)
        } else {
            y
        }
    }
    #[cfg(not(all(target_arch = "x86_64", not(target_feature = "sse4.1"))))]
    {
        y.round_ties_even()
    }
}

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

#[cfg(test)]
mod tests {
    /// The error names the closest result and is a standard error.
    #[test]
    fn the_error_is_a_standard_error_that_names_the_approximation() {
        let error = super::RoundingUnproven::new(1.5);
        assert_eq!(error.approximation(), 1.5);
        let message = error.to_string();
        assert!(
            message.contains(&format!("{:e}", error.approximation())),
            "the message should name the approximation: {message}"
        );
        let _: &dyn std::error::Error = &error;
    }

    /// `round_ties_even` is the standard library's, bit for bit, on the edges
    /// of its method (ties, 2^52, signed zeros, infinities, NaN) and on a
    /// million bit patterns; in a baseline x86-64 build the standard library's
    /// calls the C library's `rint`.
    #[test]
    fn round_ties_even_is_the_standard_librarys() {
        let same = |y: f64| {
            let (ours, std) = (super::round_ties_even(y), y.round_ties_even());
            assert!(
                ours.to_bits() == std.to_bits() || (ours.is_nan() && std.is_nan()),
                "round_ties_even({y:e}) is {ours:e}, not {std:e}"
            );
        };
        let two52 = 4503599627370496.0_f64;
        let edges = [
            0.0,
            0.3,
            0.5,
            0.49999999999999994,
            1.5,
            2.5,
            3.5,
            1e-300,
            5e-324,
            2251799813685247.5,
            two52 - 0.5,
            two52 - 1.0,
            two52,
            two52 + 1.0,
            2.0 * two52,
            1e300,
            f64::MAX,
            f64::INFINITY,
        ];
        for y in edges {
            same(y);
            same(-y);
        }
        same(f64::NAN);
        let mut state = 0x434f52454d415448_u64;
        for _ in 0..1_000_000 {
            // splitmix64
            state = state.wrapping_add(0x9e3779b97f4a7c15);
            let mut z = state;
            z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
            z ^= z >> 31;
            same(f64::from_bits(z));
            // and the values near the integers where the method rounds
            same(f64::from_bits(z) % two52);
        }
    }
}
