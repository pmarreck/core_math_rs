//! The binary16 functions that have rounding modes (`NAMEf16_with::<R>`) and
//! exception status (`NAMEf16_status::<R>`): one line each, read by every test
//! and tool that is written once for all of them. Included, with
//! `#[macro_use]`, by the binary16 oracle (`tests/oracle16/main.rs`), by
//! `tests/status_tables16.rs` and by the benchmark program
//! (`examples/perf16.rs`).
//!
//! A line is `NAME: MODES(function), STATUS(function);` where MODES is the
//! shape of the function with a rounding mode, a variant of `Port16`
//! (`tests/support/ports16.rs`), STATUS the shape of the function with status,
//! a variant of `StatusPort16`, and each function is named as the crate exports
//! it, generic over the rounding mode (`core_math_rs::expf16_with::<R>`).
//!
//! A line needs the table of the function's flags
//! (`tests/support/binary16/NAME_status.txt`, with the directives the check
//! reads) and the function in `tests/oracle16/functions.txt`; the check fails
//! when a table has no line here, a line has no table, or either has no controls
//! file. See docs/plan_context/binary16.md.
macro_rules! for_each_function16 {
    ($callback:ident) => {
        $callback! {
            expf16: One(expf16_with), One(expf16_status);
            logf16: One(logf16_with), One(logf16_status);
            log2f16: One(log2f16_with), One(log2f16_status);
            log10f16: One(log10f16_with), One(log10f16_status);
            sinf16: One(sinf16_with), One(sinf16_status);
            cosf16: One(cosf16_with), One(cosf16_status);
            tanf16: One(tanf16_with), One(tanf16_status);
            rsqrtf16: One(rsqrtf16_with), One(rsqrtf16_status);
            sqrtf16: One(sqrtf16_with), One(sqrtf16_status);
        }
    };
}
