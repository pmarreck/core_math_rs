# The controls of asinh, sourced by check.sh (see tests/core-math/lib.sh for `control` and
# `unit_control`): each makes asinh wrong in one way and requires the tests to fail.
controls_asinh() {
    control asinh-table-ulp asinh_matches_core_math src/asinh/tables.rs b\(0x3feea4b000000000\) b\(0x3feea4b000000001\)
    control asinh-refine-table-ulp asinh_matches_core_math src/asinh/log_tables.rs b\(0x3fc62e42faba0000\) b\(0x3fc62e42faba0001\)
    control asinh-split-fma asinh_matches_core_math src/asinh/mod.rs 'let dx = fma(r, tf, -1.0);' 'let dx = r * tf - 1.0;'
}
