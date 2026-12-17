# The controls of log10, sourced by check.sh (see tests/core-math/lib.sh for `control` and
# `unit_control`): each makes log10 wrong in one way and requires the tests to fail.
controls_log10() {
    controls_log10_modes
    control log10-table-ulp log10_matches_core_math src/log10/log_tables.rs 'b(0xbfd615ddb4bec000)' 'b(0xbfd615ddb4bec001)'
    control log10-accurate-table-ulp log10_matches_core_math src/log10/dint_log_tables.rs 'd(0xed393b1c22351281' 'd(0xed393b1c22351282'
    control log10-accurate-inverse-ulp log10_matches_core_math src/log10/dint_tables.rs 'd(0x8fb823ee08fb823f' 'd(0x8fb823ee08fb8240'
    control log10-accurate-constant-ulp log10_matches_core_math src/log10/dint_tables.rs 'd(0xde5bd8a937287195' 'd(0xde5bd8a937287196'
    control log10-split-fma log10_matches_core_math src/log10/mod.rs 'let z = fma(r, y, -1.0); // exact' 'let z = r * y - 1.0;'
}

# The rounding modes and exception status of log10 (src/log10/modes.rs, src/log10/accurate.rs,
# src/log10/status.rs, src/rounding/scaled.rs), as log's: each decision made wrong in one mode must be
# caught by log10_with and log10_status against the C run under fesetround of that mode.
controls_log10_modes() {
    # The rounding test of the fast path (round_pair_scaled): the direction of the half gap in one
    # directed mode, and toward zero's sign.
    control log10-scaled-downward-wrong-way modes::log10::downward_matches_core_math src/rounding/scaled.rs 'RoundingMode::Downward => f64::from_bits(half_gap | SIGN),' 'RoundingMode::Downward => f64::from_bits(half_gap),'
    control log10-scaled-toward-zero-wrong-sign modes::log10::toward_zero_matches_core_math src/rounding/scaled.rs '_ => f64::from_bits(half_gap | (!bits & SIGN)),' '_ => f64::from_bits(half_gap | SIGN),'
    # The error bound of the fast path used too narrowly (CORE-MATH notes that its C fails with 0x1.59p-70
    # for x=0x1.8301ae420f027p+864 rndz), where it is defined (both tests use it).
    control log10-error-bound-narrow modes::log10::toward_zero_matches_core_math src/log10/mod.rs 'const ERR: f64 = b(0x3ba0400000000000);' 'const ERR: f64 = b(0x3ba0400000000000) * 0.02;'
    # The C's own test in the mode, as plain sums (see the log2 controls for why these are unit controls).
    unit_control log10-unit-c-test-lower-plain-downward log10::modes::tests::the_c_test_in_downward_mode_sends_an_interval_around_a_double_to_the_accurate_path src/log10/modes.rs 'let left = round_sum::<R>(h, round_sum::<R>(l, -ERR));' 'let left = h + (l - ERR);'
    unit_control log10-unit-c-test-upper-plain-upward log10::modes::tests::the_c_test_in_upward_mode_sends_an_interval_around_a_double_to_the_accurate_path src/log10/modes.rs 'let right = round_sum::<R>(h, round_sum::<R>(l, ERR));' 'let right = h + (l + ERR);'
    unit_control log10-unit-c-test-lower-plain-toward-zero log10::modes::tests::the_c_test_in_toward_zero_mode_sends_an_interval_around_a_double_to_the_accurate_path src/log10/modes.rs 'let left = round_sum::<R>(h, round_sum::<R>(l, -ERR));' 'let left = h + (l - ERR);'
    unit_control log10-unit-c-test-upper-plain-toward-zero log10::modes::tests::the_c_test_in_toward_zero_mode_sends_an_interval_around_a_double_to_the_accurate_path src/log10/modes.rs 'let right = round_sum::<R>(h, round_sum::<R>(l, ERR));' 'let right = h + (l + ERR);'
    # The accurate path's last sum as the plain sum (what round-to-nearest gives), in each directed mode.
    control log10-accurate-final-sum-plain-upward modes::log10::upward_matches_core_math src/log10/accurate.rs 'let rf = round_sum::<R>(b(r), if a.sgn == 0 { rd } else { -rd });' 'let rf = b(r) + if a.sgn == 0 { rd } else { -rd };'
    control log10-accurate-final-sum-plain-downward modes::log10::downward_matches_core_math src/log10/accurate.rs 'let rf = round_sum::<R>(b(r), if a.sgn == 0 { rd } else { -rd });' 'let rf = b(r) + if a.sgn == 0 { rd } else { -rd };'
    control log10-accurate-final-sum-plain-toward-zero modes::log10::toward_zero_matches_core_math src/log10/accurate.rs 'let rf = round_sum::<R>(b(r), if a.sgn == 0 { rd } else { -rd });' 'let rf = b(r) + if a.sgn == 0 { rd } else { -rd };'
    unit_control log10-unit-accurate-final-sum-plain log10::modes::tests::the_fast_path_agrees_with_the_accurate_path_upward src/log10/accurate.rs 'let rf = round_sum::<R>(b(r), if a.sgn == 0 { rd } else { -rd });' 'let rf = b(r) + if a.sgn == 0 { rd } else { -rd };'
    # The exact case (10^n for n from 0 to 22: an integer in every mode, +0 for 1, never -0), and the
    # special cases, which are the same in every mode.
    control log10-one-negative-zero modes::log10::downward_matches_core_math src/log10/modes.rs 'return n;' 'return if n == 0.0 { -0.0 } else { n };'
    control log10-exact-case-off-by-ulp modes::log10::toward_zero_matches_core_math src/log10/modes.rs 'return n;' 'return f64::from_bits(n.to_bits() ^ (n != 0.0) as u64);'
    control log10-exact-case-dropped modes::log10::upward_matches_core_math src/log10/mod.rs 'if v == POW10[n] {' 'if v == POW10[n] && n == 99 {'
    control log10-exact-case-one-dropped modes::log10::downward_matches_core_math src/log10/mod.rs 'if v == POW10[n] {' 'if v == POW10[n] && n != 0 {'
    control log10-exact-table-entry-wrong modes::log10::toward_zero_matches_core_math src/log10/mod.rs '0x4480f0cf064dd592,' '0x4480f0cf064dd593,'
    unit_control log10-unit-exact-case-dropped log10::modes::tests::a_power_of_ten_gives_its_exponent_in_every_mode src/log10/mod.rs 'if v == POW10[n] {' 'if v == POW10[n] && n == 99 {'
    control log10-negative-is-zero modes::log10::toward_zero_matches_core_math src/log10/modes.rs 'return Some(DEFAULT_NAN); // x < 0' 'return Some(0.0); // x < 0'
    control log10-zero-positive-infinity modes::log10::upward_matches_core_math src/log10/modes.rs 'return Some(f64::NEG_INFINITY);' 'return Some(f64::INFINITY);'
    control log10-nan-payload-dropped modes::log10::downward_matches_core_math src/log10/modes.rs 'return Some(quieted(x));' 'return Some(DEFAULT_NAN);'
    # The exception flags: each decision made wrong in one mode must be caught by the comparison with
    # the flags the C raises: division by zero for a zero, invalid for a negative number (infinity
    # included), a power of ten as inexact (1, the others, the greatest one, one table entry), +inf as
    # inexact, invalid dropped for a signaling NaN, the sign of a zero, and a result that is not
    # log10_with's.
    control log10-status-zero-invalid exception_status::log10::upward_matches_core_math src/log10/status.rs 'return Status::DIVIDE_BY_ZERO;' 'return Status::INVALID;'
    control log10-status-negative-zero exception_status::log10::downward_matches_core_math src/log10/status.rs 'if magnitude == 0 {' 'if bits == 0 {'
    control log10-status-minus-infinity exception_status::log10::nearest_matches_core_math src/log10/status.rs 'if bits >> 63 != 0 {' 'if bits >> 63 != 0 && magnitude < 0x7ff0_0000_0000_0000 {'
    control log10-status-powers-of-ten-inexact exception_status::log10::downward_matches_core_math src/log10/status.rs 'x == f64::INFINITY || is_power_of_ten(x)' 'x == f64::INFINITY'
    control log10-status-one-inexact exception_status::log10::toward_zero_matches_core_math src/log10/status.rs 'let mut power = 1.0;' 'let mut power = 10.0;'
    control log10-status-greatest-power-inexact exception_status::log10::upward_matches_core_math src/log10/status.rs 'for _ in 0..=22 {' 'for _ in 0..22 {'
    control log10-status-power-step-wrong exception_status::log10::nearest_matches_core_math src/log10/status.rs 'power *= 10.0;' 'power *= 10.5;'
    control log10-status-plus-infinity-inexact exception_status::log10::toward_zero_matches_core_math src/log10/status.rs 'x == f64::INFINITY || is_power_of_ten(x)' 'is_power_of_ten(x)'
    control log10-status-invalid-dropped exception_status::log10::nearest_matches_core_math src/log10/status.rs 'if bits & (1 << 51) == 0 {' 'if bits & (1 << 51) == 2 {'
    control log10-status-wrong-result exception_status::log10::upward_matches_core_math src/log10/status.rs 'let result = log10_with::<R>(x);' 'let result = log10_with::<crate::Nearest>(x);'
    # The table of flags written from IEEE 754 (tests/support/log10_status.txt), wrong in one row: both
    # the port's test and the C's comparison with the table must fail.
    control log10-status-table-port log10::matches_the_table_in_upward_mode tests/support/log10_status.txt 'one                  0x3ff0000000000000  -   -   -   -' 'one                  0x3ff0000000000000  -   X   -   -' "table entries differ from IEEE 754" status_tables
    control log10-status-table-c exception_status::log10::core_math_c_raises_the_flags_of_ieee_754_on_the_table tests/support/log10_status.txt 'ten-to-22            0x4480f0cf064dd592  -   -   -   -' 'ten-to-22            0x4480f0cf064dd592  -   X   -   -' "table entries differ from IEEE 754"
    control log10-status-table-c-inexact exception_status::log10::core_math_c_raises_the_flags_of_ieee_754_on_the_table tests/support/log10_status.txt 'ten-to-23-as-double  0x44b52d02c7e14af6  X   X   X   X' 'ten-to-23-as-double  0x44b52d02c7e14af6  -   X   X   X'  "table entries differ from IEEE 754"
}
