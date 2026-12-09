# The controls of erf, sourced by check.sh (see tests/core-math/lib.sh for `control` and
# `unit_control`): each makes erf wrong in one way and requires the tests to fail.
controls_erf() {
    control erf-table-ulp erf_matches_core_math src/erf/tables_c_2.rs 'b(0xbfc2274b86833f6e)' 'b(0xbfc2274b86833f6f)'
    control erf-accurate-table-ulp erf_matches_core_math src/erf/tables_c2_2.rs 'b(0x3fa5a08e85af27e0)' 'b(0x3fa5a08e85af27e1)'
    control erf-exception-ulp erf_matches_core_math src/erf/tables_exceptions_1.rs 'b(0x3cecb7727228d5e1)' 'b(0x3cecb7727228d5e2)'
    control erf-split-fma erf_matches_core_math src/erf/mod.rs '(hi, fma(a, b, -hi))' '(hi, a * b - hi)'
}
