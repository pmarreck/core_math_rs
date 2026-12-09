# The controls of acos, sourced by check.sh (see tests/core-math/lib.sh for `control` and
# `unit_control`): each makes acos wrong in one way and requires the tests to fail.
controls_acos() {
    control acos-table-ulp acos_matches_core_math src/acos/tables.rs b\(0x3ff0055a27e0d033\) b\(0x3ff0055a27e0d034\)
    control acos-split-fma acos_matches_core_math src/acos/mod.rs 't = fma(x, x, -b(0x3f80000000000000) * jd);' 't = x * x - b(0x3f80000000000000) * jd;'
}
