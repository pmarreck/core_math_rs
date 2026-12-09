# The controls of log, sourced by check.sh (see tests/core-math/lib.sh for `control` and
# `unit_control`): each makes log wrong in one way and requires the tests to fail.
controls_log() {
    control log-table-ulp log_matches_core_math src/log/log_tables.rs 'b(0xbfd615ddb4bec000)' 'b(0xbfd615ddb4bec001)'
    control log-accurate-table-ulp log_matches_core_math src/log/dint_log_tables.rs 'd(0xed393b1c22351281' 'd(0xed393b1c22351282'
    control log-accurate-inverse-ulp log_matches_core_math src/log/dint_tables.rs 'd(0x8fb823ee08fb823f' 'd(0x8fb823ee08fb8240'
    control log-accurate-poly-ulp log_matches_core_math src/log/dint_tables.rs 'd(0xaaaaaaaaaaaaaaaa, 0xaaaaaaaaa5c48b54' 'd(0xaaaaaaaaaaaaaaab, 0xaaaaaaaaa5c48b54'
    control log-split-fma log_matches_core_math src/log/mod.rs 'let z = fma(r, y, -1.0); // exact' 'let z = r * y - 1.0;'
}
