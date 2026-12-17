//! The functions that have rounding modes (`NAME_with::<R>`) and exception
//! status (`NAME_status::<R>`): one line each, read by every test that is
//! written once for all of them. Included, with `#[macro_use]`, by the oracle
//! (`tests/oracle/main.rs`) and by `tests/status_tables.rs`.
//!
//! A line is `NAME: MODES(function...), STATUS(function...);` where
//!
//! - MODES is the shape of the function with a rounding mode, a variant of
//!   `Port` (`tests/support/ports.rs`): `One(f)` and `Two(f)` for a total
//!   function of one or two arguments, `TryTwo(fallible, total)` for a
//!   function of two arguments that can give up (`Result<f64,
//!   RoundingUnproven>`) together with its total form;
//! - STATUS is the shape of the function with status, a variant of
//!   `StatusPort`: `One(f)` and `Two(f)` return `(f64, Status)`; `TryOne(f)`
//!   and `TryTwo(f)` return `Result<(f64, Status), RoundingUnproven>`;
//! - each function is named as the crate exports it, and is generic over the
//!   rounding mode (`core_math_rs::exp_with::<R>`).
//!
//! A line needs the table of the function's flags (`NAME_status.txt` in this
//! directory, with the directives the check reads) and the function in
//! `tests/oracle/functions.txt`; the check fails when a table has no line
//! here, a line has no table, or either has no controls file. See
//! docs/plan_context/full-port.md, "Adding a function's modes and status".
macro_rules! for_each_function {
    ($callback:ident) => {
        $callback! {
            exp: One(exp_with), One(exp_status);
            exp10: One(exp10_with), One(exp10_status);
            exp2: One(exp2_with), One(exp2_status);
            expm1: One(expm1_with), One(expm1_status);
            cbrt: One(cbrt_with), One(cbrt_status);
            log: One(log_with), One(log_status);
            pow: Two(pow_with), TryTwo(pow_status);
            log1p: One(log1p_with), One(log1p_status);
            log2p1: One(log2p1_with), One(log2p1_status);
            log10p1: One(log10p1_with), One(log10p1_status);
            rsqrt: One(rsqrt_with), One(rsqrt_status);
            sin: One(sin_with), One(sin_status);
            cos: One(cos_with), One(cos_status);
            tan: One(tan_with), One(tan_status);
            sinpi: One(sinpi_with), One(sinpi_status);
            cospi: One(cospi_with), One(cospi_status);
            tanpi: One(tanpi_with), One(tanpi_status);
        }
    };
}
