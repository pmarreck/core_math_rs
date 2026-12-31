//! The binary32 functions that have rounding modes (`NAMEf_with::<R>`) and
//! exception status (`NAMEf_status::<R>`): one line each, read by every test
//! and tool that is written once for all of them. Included, with
//! `#[macro_use]`, by the binary32 oracle (`tests/oracle32/main.rs`), by
//! `tests/status_tables32.rs` and by the exhaustive campaign
//! (`examples/exhaustive32.rs`).
//!
//! A line is `NAME: MODES(function), STATUS(function);` where MODES is the
//! shape of the function with a rounding mode, a variant of `Port32`
//! (`tests/support/ports32.rs`), STATUS the shape of the function with status,
//! a variant of `StatusPort32`, and each function is named as the crate exports
//! it, generic over the rounding mode (`core_math_rs::expf_with::<R>`).
//!
//! A line needs the table of the function's flags
//! (`tests/support/binary32/NAME_status.txt`, with the directives the check
//! reads) and the function in `tests/oracle32/functions.txt`; the check fails
//! when a table has no line here, a line has no table, or either has no controls
//! file. See docs/plan_context/binary32.md.
macro_rules! for_each_function32 {
    ($callback:ident) => {
        $callback! {
            expf: One(expf_with), One(expf_status);
            logf: One(logf_with), One(logf_status);
            sinf: One(sinf_with), One(sinf_status);
            hypotf: Two(hypotf_with), Two(hypotf_status);
            atan2f: Two(atan2f_with), Two(atan2f_status);
            atan2pif: Two(atan2pif_with), Two(atan2pif_status);
            powf: Two(powf_with), Two(powf_status);
            compoundf: Two(compoundf_with), Two(compoundf_status);
        }
    };
}
