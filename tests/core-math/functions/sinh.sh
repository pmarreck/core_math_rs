# The controls of sinh, sourced by check.sh (see tests/core-math/lib.sh for `control` and
# `unit_control`): each makes sinh wrong in one way and requires the tests to fail.
controls_sinh() {
    control sinh-table-ulp sinh_matches_core_math src/sinh/tables.rs b\(0x3ff02c9a3e778061\) b\(0x3ff02c9a3e778062\)
    control sinh-split-fma sinh_matches_core_math src/sinh/mod.rs 'let mut tl = t0h * t1l + t1h * t0l + fma(t0h, t1h, -th);' 'let mut tl = t0h * t1l + t1h * t0l + (t0h * t1h - th);'
}
