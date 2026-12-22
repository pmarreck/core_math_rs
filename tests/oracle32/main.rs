//! The binary32 ports against CORE-MATH's own C, bit for bit, in each rounding
//! mode, with the exception flags: the binary32 counterpart of tests/oracle.
//!
//! The check that runs this builds the C of src/binary32/DIR of the pinned
//! CORE-MATH for each function of tests/oracle32/functions.txt
//! (tests/core-math/oracle-build.sh; tests/oracle32/oracle32.c is the only code
//! of ours in it) and sets `CORE_MATH_ORACLE32` to the program. For each
//! function the inputs are
//!
//! - the special values: zeros, infinities, NaNs, subnormals, the extremes, the
//!   neighbors of every exponent boundary, the integers and their reciprocals,
//!   and each place where the C changes branch or where the results change
//!   character, which `cases.rs` lists for each function;
//! - three kinds of random inputs from a fixed seed: uniform bit patterns,
//!   random mantissas with exponents spread uniformly over the range that
//!   matters to the function, and uniform values of an interval around where
//!   the function is not trivial.
//!
//! CORE-MATH has no worst-case file for these functions. The campaign that
//! compares every one of the 2^32 inputs (tools/exhaustive32) is not part of
//! this check; it is what the report rests on for the arithmetic the port does
//! in round-to-nearest (docs/plan_context/binary32.md).
//!
//! A NaN result is equal to any NaN; every other result, signed zero included,
//! must have the same bits as the C's, and a NaN result of the port must have
//! the bits of the rule of src/nan.rs. `NAME_with` in each of the four modes is
//! compared with the C run after `fesetround` of that mode (`oracle32-compare-rounding`
//! lines), and `NAME_status`, result and the five exception flags, with the
//! C's flags (`oracle32 evalf`, `oracle32-compare-status` lines), both held to
//! the table of IEEE 754's flags (`binary32/NAME_status.txt`). Where the port
//! and the C differ and MPFR shows the port to be right, the difference is
//! counted and must be that of `deviations.txt`; any other difference fails.

// The registry comes first: its macro is read by the modules after it.
#[macro_use]
#[path = "../support/functions32.rs"]
mod functions;
mod cases;
mod compare;
mod inputs;
#[path = "../support/ports32.rs"]
mod ports;
mod run;

pub use ports::{Port32, StatusPort32};

/// One function under test and what is particular to it.
#[derive(Clone, Copy)]
pub struct Case {
    pub name: &'static str,
    pub port: Port32,
    /// Bits where the C changes branch or the result its character.
    pub thresholds: &'static [u32],
    /// The inputs are positive only.
    pub positive: bool,
    /// Biased exponents the second kind of random inputs spreads over.
    pub exponents: (u32, u32),
    /// The interval the third kind of random inputs fills.
    pub interval: (f32, f32),
    /// More special inputs, particular to the function.
    pub extra: fn(&mut Vec<u32>),
}

/// The tests written once for every function of the registry
/// (tests/support/functions32.rs): for each function NAME, in each of the four
/// rounding modes, `modes32::NAME::MODE_matches_core_math`,
/// `exception_status32::NAME::MODE_matches_core_math` and
/// `exception_status32::NAME::core_math_c_raises_the_flags_of_ieee_754_on_the_table`.
macro_rules! generated_tests {
    ($($name:ident: $mc:ident($($mf:ident),+), $sc:ident($($sf:ident),+);)*) => {
        /// The plain functions (`expf`, round-to-nearest) against the C, as `modes32` compares
        /// `NAME_with::<Nearest>`: the two must have the same digest.
        mod plain32 {$(
            #[test]
            fn $name() {
                crate::compare::run_plain(stringify!($name));
            }
        )*}

        mod modes32 {$(
            pub mod $name {
                fn port<R: core_math_rs::Rounding>() -> crate::Port32 {
                    crate::Port32::$mc($(core_math_rs::$mf::<R>),+)
                }
                #[test]
                fn nearest_matches_core_math() {
                    crate::compare::run_mode(stringify!($name), "nearest", port::<core_math_rs::Nearest>());
                }
                #[test]
                fn upward_matches_core_math() {
                    crate::compare::run_mode(stringify!($name), "upward", port::<core_math_rs::Upward>());
                }
                #[test]
                fn downward_matches_core_math() {
                    crate::compare::run_mode(stringify!($name), "downward", port::<core_math_rs::Downward>());
                }
                #[test]
                fn toward_zero_matches_core_math() {
                    crate::compare::run_mode(stringify!($name), "towardzero", port::<core_math_rs::TowardZero>());
                }
            }
        )*}

        mod exception_status32 {$(
            pub mod $name {
                fn port<R: core_math_rs::Rounding>() -> crate::StatusPort32 {
                    crate::StatusPort32::$sc($(core_math_rs::$sf::<R>),+)
                }
                #[test]
                fn nearest_matches_core_math() {
                    crate::compare::compare_status(stringify!($name), "nearest", &port::<core_math_rs::Nearest>());
                }
                #[test]
                fn upward_matches_core_math() {
                    crate::compare::compare_status(stringify!($name), "upward", &port::<core_math_rs::Upward>());
                }
                #[test]
                fn downward_matches_core_math() {
                    crate::compare::compare_status(stringify!($name), "downward", &port::<core_math_rs::Downward>());
                }
                #[test]
                fn toward_zero_matches_core_math() {
                    crate::compare::compare_status(stringify!($name), "towardzero", &port::<core_math_rs::TowardZero>());
                }

                #[test]
                fn core_math_c_raises_the_flags_of_ieee_754_on_the_table() {
                    crate::compare::check_c_against_table(stringify!($name));
                }
            }
        )*}
    };
}

for_each_function32!(generated_tests);
