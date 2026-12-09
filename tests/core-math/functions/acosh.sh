# The controls of acosh, sourced by check.sh (see tests/core-math/lib.sh for `control` and
# `unit_control`): each makes acosh wrong in one way and requires the tests to fail.
controls_acosh() {
    control acosh-table-ulp acosh_matches_core_math src/acosh/tables.rs b\(0x3feea4b000000000\) b\(0x3feea4b000000001\)
    control acosh-refine-table-ulp acosh_matches_core_math src/acosh/refine_tables.rs b\(0x3fce7f9c11f08000\) b\(0x3fce7f9c11f08001\)
    control acosh-split-fma acosh_matches_core_math src/acosh/mod.rs 'let dx = fma(r, tf, -1.0);' 'let dx = r * tf - 1.0;'
}
