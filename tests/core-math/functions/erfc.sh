# The controls of erfc, sourced by check.sh (see tests/core-math/lib.sh for `control` and
# `unit_control`): each makes erfc wrong in one way and requires the tests to fail.
controls_erfc() {
    control erfc-table-ulp erfc_matches_core_math src/erfc/tables_c_2.rs 'b(0x3fefc67bcf2d7b8f' 'b(0x3fefc67bcf2d7b90'
    control erfc-accurate-table-ulp erfc_matches_core_math src/erfc/tables_c2_3.rs 'b(0x3fefffff9d446ccc' 'b(0x3fefffff9d446ccd'
    control erfc-exp-table-ulp erfc_matches_core_math src/erfc/tables_t1.rs 'b(0x3ff0e3ec32d3d1a2' 'b(0x3ff0e3ec32d3d1a3'
    control erfc-exp2-table-ulp erfc_matches_core_math src/erfc/tables_t2.rs 'b(0x3ff003779a95f959' 'b(0x3ff003779a95f95a'
    control erfc-asympt-table-ulp erfc_matches_core_math src/erfc/tables_t.rs 'b(0x3fe20dd75041e3fc' 'b(0x3fe20dd75041e3fd'
    control erfc-asympt-accurate-table-ulp erfc_matches_core_math src/erfc/tables_tacc.rs 'b(0x3fe20dd7503e730d' 'b(0x3fe20dd7503e730e'
    control erfc-exception-positive-ulp erfc_matches_core_math src/erfc/tables_exceptions_positive.rs 'b(0x3fefffffffffffef' 'b(0x3feffffffffffff0'
    control erfc-exception-negative-ulp erfc_matches_core_math src/erfc/tables_exceptions_negative.rs 'b(0x3ff000000000000b' 'b(0x3ff000000000000c'
    control erfc-exception-asympt-ulp erfc_matches_core_math src/erfc/tables_exceptions_asympt.rs 'b(0x22f5c4d8d179be8c' 'b(0x22f5c4d8d179be8d'
    control erfc-split-fma erfc_matches_core_math src/erfc/erf.rs '(hi, fma(a, b, -hi))' '(hi, a * b - hi)'
    control erfc-split-fma-exp-accurate erfc_matches_core_math src/erfc/exp_accurate.rs 'let mut yh = fma(-k as f64, LOG2HACC, xh);' 'let mut yh = -k as f64 * LOG2HACC + xh;'
}
