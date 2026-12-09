# The controls of cosh, sourced by check.sh (see tests/core-math/lib.sh for `control` and
# `unit_control`): each makes cosh wrong in one way and requires the tests to fail.
controls_cosh() {
    control cosh-table-ulp cosh_matches_core_math src/cosh/tables.rs b\(0x3ff02c9a3e778061\) b\(0x3ff02c9a3e778062\)
    control cosh-split-fma cosh_matches_core_math src/cosh/mod.rs 'let mut tl = t0h * t1l + t1h * t0l + fma(t0h, t1h, -th);' 'let mut tl = t0h * t1l + t1h * t0l + (t0h * t1h - th);'
}
