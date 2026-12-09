# The controls of pow, sourced by check.sh (see tests/core-math/lib.sh for `control` and
# `unit_control`): each makes pow wrong in one way and requires the tests to fail.
controls_pow() {
    control pow-table-ulp pow_matches_core_math src/pow/tables.rs 'b(0x3ff02c9a3e778061)' 'b(0x3ff02c9a3e778062)'
    control pow-log-table-ulp pow_matches_core_math src/pow/log_tables.rs 'b(0xbfcc2968558c2000)' 'b(0xbfcc2968558c2001)'
    control pow-accurate-t1-ulp pow_matches_core_math src/pow/dint_tables.rs 'd(0x8164d1f3bc030773, 0x7be56527bd14def5, 0, 0x0)' 'd(0x8164d1f3bc030774, 0x7be56527bd14def5, 0, 0x0)'
    control pow-accurate-log-ulp pow_matches_core_math src/pow/dint_log_tables.rs 'd(0x914a0fde7bcb2d12, 0x1429ed3aea197a5d, -2, 0x1)' 'd(0x914a0fde7bcb2d13, 0x1429ed3aea197a5d, -2, 0x1)'
    control pow-accurate-inverse-ulp pow_matches_core_math src/pow/dint_inverse_tables.rs 'd(0xaa00000000000000, 0x0, 0, 0x0)' 'd(0xaa00000000000001, 0x0, 0, 0x0)'
    control pow-last-log2-ulp pow_matches_core_math src/pow/qint_tables.rs '0xc9e3b39803f2f6af,' '0xc9e3b39813f2f6af,'
    control pow-last-q3-ulp pow_matches_core_math src/pow/qint_tables.rs 'q(0x8000000000000000, 0x0, 0x0, 0x262ce809, 0, 0x0)' 'q(0x8000000000000000, 0x1000000000, 0x0, 0x262ce809, 0, 0x0)'
    control pow-last-inverse-ulp pow_matches_core_math src/pow/qint_inverse_1.rs 'q(0xaf00000000000000, 0x0, 0x0, 0x0, 0, 0x0)' 'q(0xaf00000000000000, 0x10000000, 0x0, 0x0, 0, 0x0)'
    control pow-last-log-inv-ulp pow_matches_core_math src/pow/qint_log_inv_1_1.rs '        0xd5b6506cc17a01f1,' '        0xd5b6506cd17a01f1,'
    control pow-last-t1-ulp pow_matches_core_math src/pow/qint_t1_1.rs '        0x7be56527bd14def4,' '        0x7be56527cd14def4,'
    control pow-exact-low pow_matches_core_math src/pow/exact.rs 'if g_f <= -1075.0 {' 'if g_f <= -1074.0 {'
    control pow-exact-value pow_matches_core_math src/pow/exact.rs 'let r = (k * s) as f64;' 'let r = (k * s + 1) as f64;'
    control pow-split-fma pow_matches_core_math src/pow/pow_h.rs '(hi, fma(a, b, -hi))' '(hi, a * b - hi)'
    control pow-split-fma-exp pow_matches_core_math src/pow/fast.rs 'let zh = fma(LOG2H, -k, rh);' 'let zh = LOG2H * -k + rh;'
    control pow-split-fma-log pow_matches_core_math src/pow/fast.rs 'let z = fma(r, t, -1.0); // exact' 'let z = r * t - 1.0;'
    # The give-up of pow, which no known input reaches: a unit test.
    unit_control pow-unproven-unreported pow::tests::the_give_up_returns_the_closest_result src/pow/mod.rs 'Err(qint_tod(&qz))' 'Ok(qint_tod(&qz))'
    unit_control pow-unproven-approximation pow::tests::the_give_up_returns_the_closest_result src/pow/mod.rs 'Err(qint_tod(&qz))' 'Err(-qint_tod(&qz))'
}
