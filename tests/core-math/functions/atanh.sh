# The controls of atanh, sourced by check.sh (see tests/core-math/lib.sh for `control` and
# `unit_control`): each makes atanh wrong in one way and requires the tests to fail.
controls_atanh() {
    control atanh-table-ulp atanh_matches_core_math src/atanh/tables.rs b\(0x3feea4b000000000\) b\(0x3feea4b000000001\)
    control atanh-refine-table-ulp atanh_matches_core_math src/atanh/refine_tables.rs b\(0x3fd3687a98aac000\) b\(0x3fd3687a98aac001\)
    control atanh-split-fma atanh_matches_core_math src/atanh/mod.rs 'let dx = fma(r, tf, -0.5);' 'let dx = r * tf - 0.5;'
}
