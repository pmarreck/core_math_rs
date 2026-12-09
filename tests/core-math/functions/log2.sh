# The controls of log2, sourced by check.sh (see tests/core-math/lib.sh for `control` and
# `unit_control`): each makes log2 wrong in one way and requires the tests to fail.
controls_log2() {
    control log2-table-ulp log2_matches_core_math src/log2/tables.rs b\(0x3f9ffe3800000000\) b\(0x3f9ffe3800000001\)
    control log2-split-fma log2_matches_core_math src/log2/mod.rs 'let dxl = fma(r, tf, -o);' 'let dxl = r * tf - o;'
}
