# The controls of log10, sourced by check.sh (see tests/core-math/lib.sh for `control` and
# `unit_control`): each makes log10 wrong in one way and requires the tests to fail.
controls_log10() {
    control log10-table-ulp log10_matches_core_math src/log10/log_tables.rs 'b(0xbfd615ddb4bec000)' 'b(0xbfd615ddb4bec001)'
    control log10-accurate-table-ulp log10_matches_core_math src/log10/dint_log_tables.rs 'd(0xed393b1c22351281' 'd(0xed393b1c22351282'
    control log10-accurate-inverse-ulp log10_matches_core_math src/log10/dint_tables.rs 'd(0x8fb823ee08fb823f' 'd(0x8fb823ee08fb8240'
    control log10-accurate-constant-ulp log10_matches_core_math src/log10/dint_tables.rs 'd(0xde5bd8a937287195' 'd(0xde5bd8a937287196'
    control log10-split-fma log10_matches_core_math src/log10/mod.rs 'let z = fma(r, y, -1.0); // exact' 'let z = r * y - 1.0;'
}
