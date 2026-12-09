# The controls of asin, sourced by check.sh (see tests/core-math/lib.sh for `control` and
# `unit_control`): each makes asin wrong in one way and requires the tests to fail.
controls_asin() {
    control asin-table-ulp asin_matches_core_math src/asin/tables.rs b\(0x3ff0055a27e0d033\) b\(0x3ff0055a27e0d034\)
    control asin-split-fma asin_matches_core_math src/asin/mod.rs 't = fma(x, x, -b(0x3f80000000000000) * jd);' 't = x * x - b(0x3f80000000000000) * jd;'
}
