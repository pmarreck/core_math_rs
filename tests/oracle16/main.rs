#![feature(f16)]
#![allow(dead_code, unused_imports)] // the registry is empty until the first function lands
//! The binary16 ports against CORE-MATH's own C, bit for bit, in each rounding
//! mode, with the exception flags, on every one of the 65,536 inputs: the
//! binary16 counterpart of tests/oracle and tests/oracle32.
//!
//! The check that runs this builds the C of src/binary16/DIR of the pinned
//! CORE-MATH for each function of tests/oracle16/functions.txt
//! (tests/core-math/oracle-build.sh; tests/oracle16/oracle16.c is the only code
//! of ours in it) and sets `CORE_MATH_ORACLE16` to the program. A binary16 function has only 65,536
//! inputs, so the inputs are all of them, in each mode: no special values, no
//! random inputs, nothing left out.
//!
//! A NaN result is equal to any NaN; every other result, signed zero included,
//! must have the same bits as the C's, and a NaN result of the port must have
//! the bits of the rule of src/nan.rs. `NAME_with` in each of the four modes is
//! compared with the C run after `fesetround` of that mode
//! (`oracle16-compare-rounding` lines), and `NAME_status`, result and the five
//! exception flags, with the C's flags (`oracle16 evalf`,
//! `oracle16-compare-status` lines), both held to the table of IEEE 754's flags
//! (`binary16/NAME_status.txt`). Where the port and the C differ and MPFR
//! shows the port to be right, the difference is counted and must be that of
//! `deviations.txt`; any other difference fails. Last, MPFR itself, correctly
//! rounded in each mode, is compared with the C and with the port on every
//! input (`oracle16-mpfr` lines): the port must be MPFR's everywhere, results
//! and flags, and the C's differences are counted in `deviations.txt` too.

// The registry comes first: its macro is read by the modules after it.
#[macro_use]
#[path = "../support/functions16.rs"]
mod functions;
mod compare;
#[path = "../support/ports16.rs"]
mod ports;
mod run;

pub use ports::{Port16, StatusPort16};

/// The tests written once for every function of the registry
/// (tests/support/functions16.rs): for each function NAME, in each of the four
/// rounding modes, `modes16::NAME::MODE_matches_core_math`,
/// `exception_status16::NAME::MODE_matches_core_math`, `mpfr16::NAME::MODE_is_correctly_rounded`
/// and `exception_status16::NAME::core_math_c_raises_the_flags_of_ieee_754_on_the_table`.
macro_rules! generated_tests {
    ($($name:ident: $mc:ident($($mf:ident),+), $sc:ident($($sf:ident),+);)*) => {
        /// The plain functions (`expf16`, round-to-nearest) against the C, as `modes16` compares
        /// `NAME_with::<Nearest>`: the two must have the same digest.
        mod plain16 {$(
            #[test]
            fn $name() {
                crate::compare::run_plain(stringify!($name), crate::Port16::$mc(core_math_rs::$name));
            }
        )*}

        mod modes16 {$(
            pub mod $name {
                fn port<R: core_math_rs::Rounding>() -> crate::Port16 {
                    crate::Port16::$mc($(core_math_rs::$mf::<R>),+)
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

        mod exception_status16 {$(
            pub mod $name {
                fn port<R: core_math_rs::Rounding>() -> crate::StatusPort16 {
                    crate::StatusPort16::$sc($(core_math_rs::$sf::<R>),+)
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

        mod mpfr16 {$(
            pub mod $name {
                fn port<R: core_math_rs::Rounding>() -> crate::StatusPort16 {
                    crate::StatusPort16::$sc($(core_math_rs::$sf::<R>),+)
                }
                #[test]
                fn nearest_is_correctly_rounded() {
                    crate::compare::compare_mpfr(stringify!($name), "nearest", &port::<core_math_rs::Nearest>());
                }
                #[test]
                fn upward_is_correctly_rounded() {
                    crate::compare::compare_mpfr(stringify!($name), "upward", &port::<core_math_rs::Upward>());
                }
                #[test]
                fn downward_is_correctly_rounded() {
                    crate::compare::compare_mpfr(stringify!($name), "downward", &port::<core_math_rs::Downward>());
                }
                #[test]
                fn toward_zero_is_correctly_rounded() {
                    crate::compare::compare_mpfr(stringify!($name), "towardzero", &port::<core_math_rs::TowardZero>());
                }
            }
        )*}
    };
}

for_each_function16!(generated_tests);
