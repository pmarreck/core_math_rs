//! The tests written once for every function of the registry
//! (`tests/support/functions.rs`), as macros it calls: for each function
//! NAME, in each of the four rounding modes,
//!
//! - `modes::NAME::MODE_matches_core_math`: `NAME_with::<MODE>` against the C
//!   run under `fesetround` of that mode (`oracle-compare-rounding` lines);
//! - `exception_status::NAME::MODE_matches_core_math`: `NAME_status::<MODE>`
//!   against the result and the flags the C raises (`oracle-compare-status`
//!   lines);
//!
//! and `exception_status::NAME::core_math_c_raises_the_flags_of_ieee_754_on_the_table`.
//! The check requires the lines of each (tests/core-math/verify.sh) and
//! that no other function has such tests.

/// One test of `modes`: `$port` builds the port for the rounding mode.
macro_rules! mode_test {
    ($name:ident, $port:ident, $test:ident, $mode:literal, $marker:ident) => {
        #[test]
        fn $test() {
            crate::compare::run_mode(stringify!($name), $mode, $port::<core_math_rs::$marker>());
        }
    };
}

/// One test of `exception_status`.
macro_rules! status_test {
    ($name:ident, $port:ident, $test:ident, $mode:literal, $marker:ident) => {
        #[test]
        fn $test() {
            crate::status::compare_status(
                stringify!($name),
                $mode,
                &$port::<core_math_rs::$marker>(),
            );
        }
    };
}

macro_rules! generated_tests {
    ($($name:ident: $mc:ident($($mf:ident),+), $sc:ident($($sf:ident),+);)*) => {
        /// `NAME_with` in each rounding mode against the C of `NAME` run in it.
        mod modes {$(
            pub mod $name {
                fn port<R: core_math_rs::Rounding>() -> crate::Port {
                    crate::Port::$mc($(core_math_rs::$mf::<R>),+)
                }
                mode_test!($name, port, nearest_matches_core_math, "nearest", Nearest);
                mode_test!($name, port, upward_matches_core_math, "upward", Upward);
                mode_test!($name, port, downward_matches_core_math, "downward", Downward);
                mode_test!($name, port, toward_zero_matches_core_math, "towardzero", TowardZero);
            }
        )*}

        /// `NAME_status` in each rounding mode against the result and the flags
        /// of the C of `NAME` run in it (`oracle evalf`), and the C against the
        /// table of IEEE 754's flags.
        mod exception_status {$(
            pub mod $name {
                fn port<R: core_math_rs::Rounding>() -> crate::StatusPort {
                    crate::StatusPort::$sc($(core_math_rs::$sf::<R>),+)
                }
                status_test!($name, port, nearest_matches_core_math, "nearest", Nearest);
                status_test!($name, port, upward_matches_core_math, "upward", Upward);
                status_test!($name, port, downward_matches_core_math, "downward", Downward);
                status_test!($name, port, toward_zero_matches_core_math, "towardzero", TowardZero);

                #[test]
                fn core_math_c_raises_the_flags_of_ieee_754_on_the_table() {
                    crate::status::check_c_against_table(stringify!($name));
                }
            }
        )*}
    };
}
