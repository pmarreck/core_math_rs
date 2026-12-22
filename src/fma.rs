//! The one fused multiply-add of the crate.
//!
//! Every place the CORE-MATH C calls `__builtin_fma` calls [`fma`] here, and
//! nothing else in the crate fuses a multiplication and an addition: Rust
//! never contracts `a * b + c` by itself, so a multiplication and an addition
//! written apart stay apart, as in the C compiled with `-ffp-contract=off`.
//!
//! Where the target has a fused multiply-add instruction (x86-64-v3 and
//! arm64) this is that instruction. Elsewhere (baseline x86-64, WebAssembly)
//! `f64::mul_add` would call the platform C library's `fma`, which this pure
//! Rust crate does not depend on, so it is the software `libm::fma`, which is
//! exactly rounded too. This is the only file that calls `mul_add`; the check
//! (tests/core-math/check.sh) fails on any other call.

/// Whether [`fma`] is the hardware instruction rather than `libm::fma`.
pub const HARDWARE_FMA: bool = cfg!(any(target_feature = "fma", target_arch = "aarch64"));

/// `a * b + c` computed with a single rounding.
#[cfg(any(target_feature = "fma", target_arch = "aarch64"))]
#[inline(always)]
pub(crate) fn fma(a: f64, b: f64, c: f64) -> f64 {
    a.mul_add(b, c)
}

/// `a * b + c` computed with a single rounding.
#[cfg(not(any(target_feature = "fma", target_arch = "aarch64")))]
#[inline(always)]
pub(crate) fn fma(a: f64, b: f64, c: f64) -> f64 {
    libm::fma(a, b, c)
}

/// `a * b + c` for floats computed with a single rounding: the C's `fmaf`
/// (`__builtin_fmaf`) to nearest. The binary32 functions use it through
/// `crate::rounding::fma32`, which also gives it in the other modes.
#[cfg(any(target_feature = "fma", target_arch = "aarch64"))]
#[inline(always)]
pub(crate) fn fmaf(a: f32, b: f32, c: f32) -> f32 {
    a.mul_add(b, c)
}

/// `a * b + c` for floats computed with a single rounding.
#[cfg(not(any(target_feature = "fma", target_arch = "aarch64")))]
#[inline(always)]
pub(crate) fn fmaf(a: f32, b: f32, c: f32) -> f32 {
    libm::fmaf(a, b, c)
}
