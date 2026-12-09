# The controls of tanh, sourced by check.sh (see tests/core-math/lib.sh for `control` and
# `unit_control`): each makes tanh wrong in one way and requires the tests to fail.
controls_tanh() {
    control tanh-table-ulp tanh_matches_core_math src/tanh/tables.rs b\(0x3ff02c9a3e778061\) b\(0x3ff02c9a3e778062\)
    control tanh-split-fma tanh_matches_core_math src/tanh/mod.rs 'let mut phh_rest = fma(xh, ch, -phh);' 'let mut phh_rest = xh * ch - phh;'
}
