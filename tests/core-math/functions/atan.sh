# The controls of atan, sourced by check.sh (see tests/core-math/lib.sh for `control` and
# `unit_control`): each makes atan wrong in one way and requires the tests to fail.
controls_atan() {
    control atan-table-ulp atan_matches_core_math src/atan/tables.rs b\(0x3f89224e047e368e\) b\(0x3f89224e047e368f\)
    control atan-split-fma atan_matches_core_math src/atan/mod.rs 'let mut ahhl = fma(ch, xh, -ahhh);' 'let mut ahhl = ch * xh - ahhh;'
}
