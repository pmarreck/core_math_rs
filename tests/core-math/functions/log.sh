# The controls of log, sourced by check.sh (see tests/core-math/lib.sh for `control` and
# `unit_control`): each makes log wrong in one way and requires the tests to fail.
controls_log() {
    controls_log_modes
    control log-table-ulp log_matches_core_math src/log/log_tables.rs 'b(0xbfd615ddb4bec000)' 'b(0xbfd615ddb4bec001)'
    control log-accurate-table-ulp log_matches_core_math src/log/dint_log_tables.rs 'd(0xed393b1c22351281' 'd(0xed393b1c22351282'
    control log-accurate-inverse-ulp log_matches_core_math src/log/dint_tables.rs 'd(0x8fb823ee08fb823f' 'd(0x8fb823ee08fb8240'
    control log-accurate-poly-ulp log_matches_core_math src/log/dint_tables.rs 'd(0xaaaaaaaaaaaaaaaa, 0xaaaaaaaaa5c48b54' 'd(0xaaaaaaaaaaaaaaab, 0xaaaaaaaaa5c48b54'
    control log-split-fma log_matches_core_math src/log/mod.rs 'let z = fma(r, y, -1.0); // exact' 'let z = r * y - 1.0;'
}

# The rounding modes and exception status of log (src/log/directed.rs, src/log/status.rs,
# src/rounding/scaled.rs), as exp's: each decision made wrong in one mode must be caught by
# log_with and log_status against the C run under fesetround of that mode.
controls_log_modes() {
    # The rounding test of the fast paths (round_pair_scaled): the direction of the half gap in one
    # directed mode, and toward zero's sign. A result in another binade, or a power of two, which the
    # test must refuse (checked by unit tests, since the oracle reaches them rarely).
    control log-scaled-downward-wrong-way modes::log::downward_matches_core_math src/rounding/scaled.rs 'RoundingMode::Downward => f64::from_bits(half_gap | SIGN),' 'RoundingMode::Downward => f64::from_bits(half_gap),'
    control log-scaled-toward-zero-wrong-sign modes::log::toward_zero_matches_core_math src/rounding/scaled.rs '_ => f64::from_bits(half_gap | (!bits & SIGN)),' '_ => f64::from_bits(half_gap | SIGN),'
    unit_control log-scaled-power-of-two rounding::scaled::tests::a_result_in_another_binade_or_a_power_of_two_is_refused src/rounding/scaled.rs 'let field = ub.to_bits().wrapping_sub(base).wrapping_sub(1);' 'let field = ub.to_bits().wrapping_sub(base);'
    unit_control log-scaled-other-binade rounding::scaled::tests::a_result_in_another_binade_or_a_power_of_two_is_refused src/rounding/scaled.rs 'if ub == lb && field < MANTISSA {' 'if ub == lb {'
    # round_pair_scaled's three conditions and its widening (proven in tests/proofs/round_pair_scaled_MODE.smt2): each
    # dropped or loosened must fail a unit test (the lemma's controls drop them as well).
    unit_control log-scaled-widening-dropped rounding::scaled::tests::a_certain_directed_result_is_the_exact_one_and_the_c_s src/rounding/scaled.rs 'let widened = eps + eps;' 'let widened = eps;'
    unit_control log-scaled-eps-unchecked rounding::scaled::tests::the_check_is_at_four_units src/rounding/scaled.rs '&& eps >= ULPS * f64::from_bits(s.to_bits() & EXPONENT)' ''
    unit_control log-scaled-eps-check-at-two-units rounding::scaled::tests::the_check_is_at_four_units src/rounding/scaled.rs 'f64::from_bits(0x3cd0_0000_0000_0000);' 'f64::from_bits(0x3cc0_0000_0000_0000);'
    unit_control log-scaled-field-unchecked rounding::scaled::tests::the_conditions_are_checked src/rounding/scaled.rs 'bits & EXPONENT >= MIN_FIELD &&' ''
    # round_pair_scaled_fast (src/rounding/scaled_fast.rs): direction of shift,
    # binade/power-of-two refusal, widening, and each guard condition.
    control log-scaled-fast-downward-wrong-way modes::log::downward_matches_core_math src/rounding/scaled_fast.rs 'RoundingMode::Downward => (top12 | 0x800) - 53,' 'RoundingMode::Downward => fh_exp - 53,'
    control log-scaled-fast-toward-zero-wrong-sign modes::log::toward_zero_matches_core_math src/rounding/scaled_fast.rs '_ => (top12 ^ 0x800) - 53,' '_ => (top12 | 0x800) - 53,'
    unit_control log-scaled-fast-power-of-two rounding::scaled_fast::tests::power_of_two_and_other_binade_are_refused src/rounding/scaled_fast.rs 'let field = ub.to_bits().wrapping_sub(base).wrapping_sub(1);' 'let field = ub.to_bits().wrapping_sub(base);'
    unit_control log-scaled-fast-other-binade rounding::scaled_fast::tests::power_of_two_and_other_binade_are_refused src/rounding/scaled_fast.rs 'if ub == lb && field < MANTISSA {' 'if ub == lb {'
    unit_control log-scaled-fast-widening-dropped rounding::scaled_fast::tests::a_certain_directed_result_matches_scaled_and_c_test src/rounding/scaled_fast.rs 'let widened = eps + eps;' 'let widened = eps;'
    unit_control log-scaled-fast-min-eps-unchecked rounding::scaled_fast::tests::guard_boundaries_are_enforced src/rounding/scaled_fast.rs 'eps >= FAST_MIN_EPS' 'true'
    unit_control log-scaled-fast-exp-unchecked rounding::scaled_fast::tests::guard_boundaries_are_enforced src/rounding/scaled_fast.rs 'fh_exp.wrapping_sub(FAST_MIN_EXP) < FAST_EXP_SPAN' 'true'
    unit_control log-scaled-fast-fl-unchecked rounding::scaled_fast::tests::guard_boundaries_are_enforced src/rounding/scaled_fast.rs 'fl.abs() < FAST_FL_BOUND' 'true'
    # The error bounds of the two fast paths used too narrowly (CORE-MATH notes that its C fails with a
    # bound of 0x1.3fp-69 for x=0x1.71f7c59ede8ep+125 rndz without fma, and with eps 0x1.30p-62 for
    # x=0x1.006b89404c919p+0). The main path's bound is narrowed where it is defined, to 0.3 of itself,
    # so both of its tests use it: round_pair_scaled declines when its eps is under 4 units in the last
    # place of |l| + the half gap, and then the C's test with the bound decides, so narrowing the bound
    # passed to round_pair_scaled alone gives no wrong result on the oracle's inputs (2026-12-12). The test widens
    # eps to 2 eps, which hides a bound narrowed to 0.3 or 0.1: the tiny path's width is narrowed to 0.02 (2026-12-13).
    control log-fast-error-bound-narrow modes::log::toward_zero_matches_core_math src/log/mod.rs 'const ERR: f64 = b(0x3bab600000000000);' 'const ERR: f64 = b(0x3b906c0000000000);'
    control log-tiny-error-bound-narrow modes::log::toward_zero_matches_core_math src/log/directed.rs 'let width = (TINY_EPS * r).abs();' 'let width = (TINY_EPS * r).abs() * 0.02;'
    # The accurate path's last sum as the plain sum (what round-to-nearest gives), in a directed mode.
    control log-accurate-final-sum-plain modes::log::upward_matches_core_math src/log/accurate.rs 'let rf = round_sum::<R>(b(r), if a.sgn == 0 { rd } else { -rd });' 'let rf = b(r) + if a.sgn == 0 { rd } else { -rd };'
    # The exact case, and the special cases of every mode.
    control log-one-negative-zero modes::log::downward_matches_core_math src/log/directed.rs 'return 0.0;' 'return -0.0;'
    control log-zero-positive-infinity modes::log::upward_matches_core_math src/log/directed.rs 'f64::NEG_INFINITY' 'f64::INFINITY'
    control log-negative-is-zero modes::log::toward_zero_matches_core_math src/log/directed.rs 'return Some(DEFAULT_NAN); // x < 0' 'return Some(0.0); // x < 0'
    # The exception flags: each decision made wrong in one mode must be caught by the comparison with
    # the flags the C raises: division by zero for a zero, invalid for a negative number (infinity
    # included), log(1) as inexact, log(+inf) as inexact, invalid dropped for a signaling NaN, the
    # sign of a zero, and a result that is not log_with's.
    control log-status-zero-invalid exception_status::log::upward_matches_core_math src/log/status.rs 'return Status::DIVIDE_BY_ZERO;' 'return Status::INVALID;'
    control log-status-negative-zero exception_status::log::downward_matches_core_math src/log/status.rs 'if magnitude == 0 {' 'if bits == 0 {'
    control log-status-minus-infinity exception_status::log::nearest_matches_core_math src/log/status.rs 'if bits >> 63 != 0 {' 'if bits >> 63 != 0 && magnitude < 0x7ff0_0000_0000_0000 {'
    control log-status-one-inexact exception_status::log::downward_matches_core_math src/log/status.rs 'bits == 0x3ff0_0000_0000_0000 {' 'bits == 0x3ff0_0000_0000_0001 {'
    control log-status-plus-infinity-inexact exception_status::log::toward_zero_matches_core_math src/log/status.rs 'if bits == 0x7ff0_0000_0000_0000 || bits == 0x3ff0_0000_0000_0000 {' 'if bits == 0x3ff0_0000_0000_0000 {'
    control log-status-invalid-dropped exception_status::log::nearest_matches_core_math src/log/status.rs 'if bits & (1 << 51) == 0 {' 'if bits & (1 << 51) == 2 {'
    control log-status-wrong-result exception_status::log::upward_matches_core_math src/log/status.rs 'let result = log_with::<R>(x);' 'let result = log_with::<crate::Nearest>(x);'
    # The table of flags written from IEEE 754 (tests/support/log_status.txt), wrong in one row: both
    # the port's test and the C's comparison with the table must fail.
    control log-status-table-port log::matches_the_table_in_upward_mode tests/support/log_status.txt 'one                  0x3ff0000000000000  -   -   -   -' 'one                  0x3ff0000000000000  -   X   -   -' "table entries differ from IEEE 754" status_tables
    control log-status-table-c exception_status::log::core_math_c_raises_the_flags_of_ieee_754_on_the_table tests/support/log_status.txt 'minus-one            0xbff0000000000000  I   I   I   I' 'minus-one            0xbff0000000000000  I   I   -   I' "table entries differ from IEEE 754"
}
