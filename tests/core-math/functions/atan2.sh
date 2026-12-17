# The controls of atan2, sourced by check.sh (see tests/core-math/lib.sh for `control` and
# `unit_control`): each makes atan2 wrong in one way and requires the tests to fail.
controls_atan2() {
    # Of two NaN arguments (src/nan.rs: a signaling one before a quiet one, else the first): the
    # second always taken, and the first always taken, as before 2026-12-13. Only the NaN rule sees
    # them, on the special inputs' pairs of NaNs.
    control atan2-nan-second atan2_matches_core_math src/atan2/mod.rs 'return quieted_of_two(y0, x0);' 'return quieted_of_two(x0, y0);' 'NAN BITS'
    control atan2-nan-first-before-signaling atan2_matches_core_math src/atan2/mod.rs 'return quieted_of_two(y0, x0);' 'return f64::from_bits((if y0.is_nan() { iy } else { ix }) | 1 << 51);' 'NAN BITS'
    control atan2-table-ulp atan2_matches_core_math src/atan2/tables.rs b\(0x3f8fff555bbb7300\) b\(0x3f8fff555bbb7301\)
    control atan2-refine-table-ulp atan2_matches_core_math src/atan2/refine_tables.rs 0xb08498b17b88c39a, 0xb08498b17b88c39b,
    control atan2-split-fma atan2_matches_core_math src/atan2/mod.rs 'let zn = fma(-t0, x, y);' 'let zn = -t0 * x + y;'
    # atan2's exceptional cases (tint.h's exceptions), bypassed: the port gives up on the inputs
    # of atan2.wc that the C answers with y/x, which the harness reports as unproven. (The
    # controls of the give-up path itself are unit controls below: no known input reaches it
    # through the public functions.)
    control atan2-exceptions-bypassed atan2_matches_core_math src/atan2/tint.rs 'return y / x;' 'return 0.0;'
    # The exceptional cases' answer one ulp off, against MPFR's correctly rounded results: on the
    # 25 reported pairs, and on upstream's families (every entry, signs and scalings).
    unit_control atan2-exceptions-ulp atan2::known::tests::the_exceptional_cases_give_mpfrs_result src/atan2/tint.rs 'return y / x;' 'return f64::from_bits((y / x).to_bits() + 1);'
    unit_control atan2-exception-families-ulp atan2::known::tests::upstreams_exceptional_families_give_mpfrs_result src/atan2/tint.rs 'return y / x;' 'return f64::from_bits((y / x).to_bits() + 1);'

    # The two-argument path of the harness: the arguments swapped.
    control atan2-swapped-arguments atan2_matches_core_math tests/oracle/cases.rs 'port: Port::TryTwo(try_atan2, atan2),' 'port: Port::TryTwo(|y, x| try_atan2(x, y), |y, x| atan2(x, y)),'
    # atan2's give-up path, reached directly with undecided values: it must report them, with the
    # value correctly rounded as the closest result.
    unit_control atan2-unproven-unreported atan2::tint::tests::the_give_up_reports_the_closest_result src/atan2/tint.rs 'if undecided { Err(r) }' 'if undecided { Ok(r) }'
    unit_control atan2-unproven-approximation atan2::tint::tests::the_give_up_reports_the_closest_result src/atan2/tint.rs '{ Err(r) }' '{ Err(-r) }'
    # atan2's table, one ulp off, caught by the comparison with MPFR: a nearest result, and a result
    # of a directed mode.
    unit_control atan2-known-nearest-ulp atan2::known::tests::the_table_matches_mpfr src/atan2/known.rs 'nearest: 0x3d0e000000000026,' 'nearest: 0x3d0e000000000027,'
    unit_control atan2-known-directed-ulp atan2::known::tests::the_table_matches_mpfr src/atan2/known.rs 'downward: 0x3d0e000000000025,' 'downward: 0x3d0e000000000024,'
}

# verify_atan2: check.sh calls verify_NAME, when it is defined, for each function after its
# comparison lines. atan2's table against MPFR (unit test): all 25 inputs, with y positive and
# negated, in all four rounding modes, without a mismatch; the exceptional cases' answers on them
# against the table; and the give-up path reached directly.
verify_atan2() {
    local mpfr_line exceptions_line families_line giveup_line
    # The lines are read from the start of the log's lines: run_tests captures each test's output, so they are whole (see run_tests).
    mpfr_line=$(grep -E '^mpfr-compare atan2 ' "$log") || die "no comparison of the atan2 table with MPFR ran with fma=$mode"
    printf '  %s\n' "$mpfr_line"
    [[ $mpfr_line == 'mpfr-compare atan2 inputs=25 negated_inputs=25 modes=4 results=200 mismatches=0' ]] ||
        die "the atan2 table and MPFR disagree, or the comparison is short: $mpfr_line"
    exceptions_line=$(grep -E '^atan2 exceptions: ' "$log") || die "the atan2 exceptions test did not run with fma=$mode"
    printf '  %s\n' "$exceptions_line"
    [[ $exceptions_line == "atan2 exceptions: 50 pairs give MPFR's correctly rounded result" ]] ||
        die "the atan2 exceptions test is short: $exceptions_line"
    families_line=$(grep -E '^atan2 exception families: ' "$log") || die "the atan2 exception families test did not run with fma=$mode"
    printf '  %s\n' "$families_line"
    [[ $families_line == 'atan2 exception families: inputs=87572 subnormal_y=328 gave_up=32 wrong=0' ]] ||
        die "the atan2 exception families test is short, or its give-ups are not the 32 known: $families_line"
    giveup_line=$(grep -E '^atan2 give-up: ' "$log") || die "the atan2 give-up test did not run with fma=$mode"
    printf '  %s\n' "$giveup_line"
    [[ $giveup_line == 'atan2 give-up: 8 undecided values report the closest result' ]] ||
        die "the atan2 give-up test is short: $giveup_line"
}
