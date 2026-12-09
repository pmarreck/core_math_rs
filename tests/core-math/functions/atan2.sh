# The controls of atan2, sourced by check.sh (see tests/core-math/lib.sh for `control` and
# `unit_control`): each makes atan2 wrong in one way and requires the tests to fail.
controls_atan2() {
    control atan2-table-ulp atan2_matches_core_math src/atan2/tables.rs b\(0x3f8fff555bbb7300\) b\(0x3f8fff555bbb7301\)
    control atan2-refine-table-ulp atan2_matches_core_math src/atan2/refine_tables.rs 0xb08498b17b88c39a, 0xb08498b17b88c39b,
    control atan2-split-fma atan2_matches_core_math src/atan2/mod.rs 'let zn = fma(-t0, x, y);' 'let zn = -t0 * x + y;'
    # atan2's table of the inputs the C gives up on, bypassed: the port gives up again, which
    # the harness reports as unproven against MPFR's result. (The controls of the give-up path itself
    # are unit controls below: no known input reaches it through the public functions.)
    control atan2-table-bypassed atan2_matches_core_math src/atan2/mod.rs 'known::correctly_rounded(y0, x0, Nearest::MODE)' 'None'
    # The two-argument path of the harness: the arguments swapped.
    control atan2-swapped-arguments atan2_matches_core_math tests/oracle/cases.rs 'port: Port::TryTwo(try_atan2, atan2),' 'port: Port::TryTwo(|y, x| try_atan2(x, y), |y, x| atan2(x, y)),'
    # atan2's give-up path, reached directly (bypassing the table): it must report the input, and
    # approximate with the C's own conversion (the continuing oracle).
    unit_control atan2-unproven-unreported atan2::known::tests::the_give_up_returns_the_continuing_approximation src/atan2/tint.rs 'if undecided { Err(r) }' 'if undecided { Ok(r) }'
    unit_control atan2-unproven-approximation atan2::known::tests::the_give_up_returns_the_continuing_approximation src/atan2/tint.rs '{ Err(r) }' '{ Err(-r) }'
    # atan2's table, one ulp off, caught by the comparison with MPFR: a nearest result, and a result
    # of a directed mode.
    unit_control atan2-known-nearest-ulp atan2::known::tests::the_table_matches_mpfr src/atan2/known.rs 'nearest: 0x3d0e000000000026,' 'nearest: 0x3d0e000000000027,'
    unit_control atan2-known-directed-ulp atan2::known::tests::the_table_matches_mpfr src/atan2/known.rs 'downward: 0x3d0e000000000025,' 'downward: 0x3d0e000000000024,'
}

# verify_atan2: check.sh calls verify_NAME, when it is defined, for each function after its
# comparison lines. atan2's table against MPFR (unit test): all 25 inputs, with y positive and
# negated, in all four rounding modes, without a mismatch; and the give-up path reached directly.
verify_atan2() {
    local mpfr_line giveup_line
    # The two lines are printed by unit tests that run beside others (libtest, with several threads and
    # --nocapture, writes "test NAME ... " in pieces on its own thread), so a line a test prints can land
    # inside the line of another test that finishes at that moment: "test a::b ... atan2 give-up: ...".
    # The line is whole (a println is one write) but not at the start of the log's line, so it is taken
    # from its first word to the end of the line, not from the start (found as 3 failures in 360 runs of
    # the unit tests under load, where the anchored match failed).
    local interleaved
    interleaved=$(printf '%s\n' "test a::b ... atan2 give-up: 50 pairs report the continuing C's approximation" ok |
        grep -oE 'atan2 give-up: .*')
    [[ $interleaved == "atan2 give-up: 50 pairs report the continuing C's approximation" ]] ||
        die "control interleaved-lines: the line of a test was not found after another test's prefix: $interleaved"
    mpfr_line=$(grep -oE 'mpfr-compare atan2 .*' "$log") || die "no comparison of the atan2 table with MPFR ran with fma=$mode"
    printf '  %s\n' "$mpfr_line"
    [[ $mpfr_line == 'mpfr-compare atan2 inputs=25 negated_inputs=25 modes=4 results=200 mismatches=0' ]] ||
        die "the atan2 table and MPFR disagree, or the comparison is short: $mpfr_line"
    giveup_line=$(grep -oE 'atan2 give-up: .*' "$log") || die "the atan2 give-up test did not run with fma=$mode"
    printf '  %s\n' "$giveup_line"
    [[ $giveup_line == 'atan2 give-up: 50 pairs report the continuing C'*"'s approximation" ]] ||
        die "the atan2 give-up test is short: $giveup_line"
}
