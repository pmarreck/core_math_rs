# The controls that belong to no one function, sourced by check.sh (see lib.sh for `control` and
# `unit_control`): the rounding helpers, the oracle program itself and the log keeping.
controls_general() {
    local flags_dir chatty_dir log
    check_output_reading
    # The C's table test, of the first function of the registry (any function's would do).
    local table_test=exception_status::${registered[0]}::core_math_c_raises_the_flags_of_ieee_754_on_the_table
    # A C whose flags are not read (oracle.c's evalf writes none): the table shows it.
    flags_dir=$work/control-evalf-flags-dropped
    cp -r "$work/crate" "$flags_dir"
    sed -i 's|int f = fetestexcept(FE_ALL_EXCEPT);|int f = 0;|' "$flags_dir/tests/oracle/oracle.c"
    cmp -s "$flags_dir/tests/oracle/oracle.c" "$work/crate/tests/oracle/oracle.c" && die 'control evalf-flags-dropped changed nothing in oracle.c'
    mkdir "$work/flags-dropped"
    cc "${cflags[@]}" -Wall -Wextra -Werror -I"$work/oracle" -o "$work/flags-dropped/oracle" "$flags_dir/tests/oracle/oracle.c" "$work"/oracle/*.o -lm
    log=$work/logs/control-evalf-flags-dropped.txt
    if CORE_MATH_ORACLE=$work/flags-dropped/oracle run_tests "$flags_dir" '-C target-feature=+fma' "$work/target-fma" "$log" \
        --test oracle -- --exact "$table_test"; then
        die 'control evalf-flags-dropped: the table test passed although the C'"'"'s flags are not read'
    fi
    keep_log "$log" "$out/controls/evalf-flags-dropped.txt"
    grep -qxF "test $table_test ... FAILED" "$log" && grep -qF 'table entries differ from IEEE 754' "$log" ||
        { cat "$log" >&2; die 'control evalf-flags-dropped failed, but not by the table of IEEE 754'"'"'s flags'; }
    printf 'control evalf-flags-dropped fails as it should: %s\n' "$(grep -m1 -E '^[0-9]+ of [0-9]+ table entries differ' "$log")"
    # The harness of the old design, which read the C's standard output: the
    # oracle writes its results there, the harness reads them there, and the chatty
    # C's own output lands among them. The chatty-C test must fail.
    chatty_dir=$work/control-chatty-stdout
    cp -r "$work/crate" "$chatty_dir"
    sed -i 's|results = fopen(argv\[argc - 1\], "wb");|results = stdout;|' "$chatty_dir/tests/oracle/oracle.c"
    sed -i 's|bits_of(&fs::read(results).unwrap())|bits_of(\&output.stdout)|' "$chatty_dir/tests/oracle/run.rs"
    cmp -s "$chatty_dir/tests/oracle/oracle.c" "$work/crate/tests/oracle/oracle.c" && die 'control chatty-stdout changed nothing in oracle.c'
    cmp -s "$chatty_dir/tests/oracle/run.rs" "$work/crate/tests/oracle/run.rs" && die 'control chatty-stdout changed nothing in run.rs'
    mkdir "$work/chatty-stdout"
    cc "${cflags[@]}" -Dexit=oracle_exit -I"$work/chatty" -Wall -Wextra -Werror -o "$work/chatty-stdout/oracle" \
        "$chatty_dir/tests/oracle/oracle.c" "$work/chatty/chatty.o" -lm
    log=$work/logs/control-chatty-stdout.txt
    if CORE_MATH_CHATTY_ORACLE=$work/chatty-stdout/oracle run_tests "$chatty_dir" '-C target-feature=+fma' "$work/target-fma" "$log" \
        --test oracle -- --exact chatty_c_does_not_disturb_the_results; then
        die 'control chatty-stdout: the chatty-C test passed although the results travel on standard output'
    fi
    keep_log "$log" "$out/controls/chatty-stdout.txt"
    grep -qE '^test chatty_c_does_not_disturb_the_results \.\.\. FAILED$' "$log" || { cat "$log" >&2; die 'control chatty-stdout failed, but not in the chatty-C test'; }
    printf 'control chatty-stdout fails as it should: %s\n' "$(grep -m1 -E 'partial word|changed the result|left == right' "$log")"
    # The NaN rule (src/nan.rs), which the comparison with the C cannot see (it takes any NaN for
    # any NaN): the default NaN given x86-64's sign (acos of |x| > 1 shows it), and a NaN argument
    # returned as the default NaN, its payload dropped (exp of a NaN shows it).
    control nan-default-negative acos_matches_core_math src/nan.rs 'f64::from_bits(0x7ff8_0000_0000_0000);' 'f64::from_bits(0xfff8_0000_0000_0000);' 'NAN BITS'
    control nan-payload-dropped exp_matches_core_math src/nan.rs 'f64::from_bits(bits | QUIET)' 'DEFAULT_NAN' 'NAN BITS'
    # Of two NaN arguments, the first taken before a signaling one (the order of quieted_of_two in
    # src/nan.rs; owner, 2026-12-13): atan2 of a quiet y and a signaling x shows it, and the unit test.
    control nan-two-first-before-signaling atan2_matches_core_math src/nan.rs 'if is_signaling(a_bits) || (a_is_nan && !is_signaling(b_bits)) {' 'if a_is_nan {' 'NAN BITS'
    unit_control nan-two-unit-first-before-signaling nan::tests::of_two_nans_a_signaling_one_comes_first_then_the_first_argument src/nan.rs 'if is_signaling(a_bits) || (a_is_nan && !is_signaling(b_bits)) {' 'if a_is_nan {'
    # The rounding helpers against the exact sum and product as integers: a helper that moves the wrong way
    # downward, an emulated fused multiply-add without the low part of the product, and a sum rounded to
    # odd that is even.
    unit_control rounding-helper-wrong-way rounding::tests::sums_round_as_the_exact_sum_does src/rounding.rs 'RoundingMode::Downward => e < 0.0,' 'RoundingMode::Downward => e > 0.0,'
    unit_control scaled-tininess-from-stored-field rounding::scale::tests::the_same_normal_result_can_have_different_underflow_flags src/rounding/scale.rs 'if top53 < -1022 {' 'if field == 0 && top53 < -1022 {'
    unit_control rounding-fma-without-low-part-unit rounding::tests::fma::fused_multiply_adds_round_as_the_exact_value_does src/rounding.rs 'let v = sum_to_odd(tl, ul);' 'let v = tl;'
    unit_control rounding-odd-sum-even rounding::tests::fma::a_sum_rounded_to_odd_is_the_odd_neighbor src/rounding.rs 'if e == 0.0 || s.to_bits() & 1 == 1 {' 'if e == 0.0 || s.to_bits() & 1 == 0 {'
    # round_sum's error from TwoSum again (in place of Fast2Sum on the operands ordered by magnitude):
    # wrong near the largest double, where TwoSum's s - a overflows. And Fast2Sum without the ordering:
    # wrong where the second operand is the larger.
    unit_control round-sum-two-sum rounding::tests::sums_near_the_largest_double_round_as_the_exact_sum_does src/rounding.rs 'let e = small - (s - big);' 'let e = { let z = s - a; (a - (s - z)) + (b - z) };'
    unit_control round-sum-unordered rounding::tests::sums_round_as_the_exact_sum_does src/rounding.rs 'let (big, small) = if a.abs() >= b.abs() { (a, b) } else { (b, a) };' 'let (big, small) = (a, b);'
    # round_product's error sign read by comparison with zero: a product whose error rounds to zero (one
    # that underflows, say) loses the sign.
    unit_control round-product-sign-by-comparison rounding::tests::small_products_round_as_the_exact_product_does src/rounding.rs 'let above = || fma(-a, b, s).is_sign_negative();' 'let above = || fma(-a, b, s) < 0.0;'
    # round_fma's emulation without each of its conditions (a product of at least 2^-969, a product and
    # an addend below 2^1021), and a zero addend added to the product rounded in the mode (two roundings)
    # in place of the product rounded once.
    unit_control round-fma-small-product-unchecked rounding::tests::fma::fused_multiply_adds_outside_the_former_contract src/rounding.rs '(EXACT_PRODUCT..NO_OVERFLOW).contains(&product)' '(product > 0.0 && product < NO_OVERFLOW)'
    unit_control round-fma-large-product-unchecked rounding::tests::fma::fused_multiply_adds_outside_the_former_contract src/rounding.rs '(EXACT_PRODUCT..NO_OVERFLOW).contains(&product)' 'product >= EXACT_PRODUCT'
    unit_control round-fma-large-addend-unchecked rounding::tests::fma::fused_multiply_adds_agree_with_the_integer_fma src/rounding.rs 'addend > 0.0 && addend < NO_OVERFLOW' 'addend > 0.0 && addend.is_finite()'
    unit_control round-fma-zero-addend-summed rounding::tests::fma::fused_multiply_adds_outside_the_former_contract src/rounding.rs '        round_product::<R>(a, b)' '        round_sum::<R>(round_product::<R>(a, b), c)'
    # The integer fused multiply-add (round_fma's edge path) with the bits shifted out of the smaller term
    # dropped (no rounding to odd), with an exact zero of the wrong sign downward, and with ties rounded
    # away from zero: the check of every triple of a small format fails.
    unit_control exact-fma-no-odd-bit rounding::exact_fma::tests::every_triple_of_a_format_of_four_bits_rounds_as_the_exact_value_does src/rounding/exact_fma.rs '(m >> d) | u128::from(m & ((1 << d) - 1) != 0)' '(m >> d)'
    unit_control exact-fma-zero-sign rounding::exact_fma::tests::every_triple_of_a_format_of_four_bits_rounds_as_the_exact_value_does src/rounding/exact_fma.rs 'let negative = mode == RoundingMode::Downward;' 'let negative = false;'
    unit_control exact-fma-ties-away rounding::exact_fma::tests::every_triple_of_a_format_of_four_bits_rounds_as_the_exact_value_does src/rounding/exact_fma.rs '(rest == half && m & 1 == 1)' '(rest == half)'
    # The inline round_ties_even of builds without SSE4.1 (FMA implies SSE4.1, so
    # this control builds for baseline x86-64): without its sign, -0.3 rounds to +0.
    unit_control round-ties-even-sign tests::round_ties_even_is_the_standard_librarys src/lib.rs '- b(0x4330000000000000)).copysign(y)' '- b(0x4330000000000000))' baseline
    # The bias of round_sum_biased 2^-19 of a half gap short (in place of 2^-53): sums that far from
    # a double, outside the slack the helper promises, come out wrong.
    unit_control biased-sum-bias-short rounding::biased_sum::tests::the_biased_sum_is_the_mode_s_except_within_its_slack_of_a_double src/rounding/biased_sum.rs '(54 << 52)) | FRACTION)' '(54 << 52)) | (FRACTION - (1 << 33)))'
}

# check_output_reading: the check reads what tests print and libtest's `test NAME ... ok|FAILED`
# lines from the log of run_tests, and that must not depend on how libtest and the tests interleave
# their writes (see run_tests). Two controls:
# (1) What the old way of running (--nocapture) could produce, as a synthetic log: a test's line
#     after `test NAME ... `, and `ok` or `FAILED` on a line of their own. The greps that read lines
#     at their start miss both (the old greps must fail here: the log is the case they were wrong on).
# (2) A binary of 600 tiny tests that each print a line, run 20 times with the flags run_tests gives:
#     every line must be at the start of its line and every `test NAME ... ok` whole (about 1 line in
#     1,200 was lost under --nocapture on a loaded machine), and the failing test, when asked to fail,
#     must make the binary exit with a failure and have its `FAILED` line whole.
check_output_reading() {
    local dir=$work/output-reading run lines oks
    mkdir "$dir"
    printf '%s\n' 'test a ... oracle-compare f hardware_fma=true mismatches=0 digest=0' ok \
        'test b ... ' FAILED >"$dir/old-interleaved.txt"
    if grep -qE '^oracle-compare ' "$dir/old-interleaved.txt" || grep -qE '^test a \.\.\. ok$' "$dir/old-interleaved.txt" ||
        grep -qE '^test b \.\.\. FAILED$' "$dir/old-interleaved.txt"; then
        die 'control output-reading: the greps of the check found a line in a log where tests interleaved with libtest'
    fi
    rustc --edition 2024 -O --test tests/core-math/interleave/tiny.rs -o "$dir/tiny" ||
        die 'control output-reading: the binary of tiny tests did not build'
    for run in $(seq 1 20); do
        "$dir/tiny" --show-output --test-threads=3 >"$dir/run.out" 2>"$dir/run.err" ||
            die "control output-reading: the tiny tests failed in run $run"
        lines=$(grep -c '^interleave-line ' "$dir/run.out") || true
        oks=$(grep -cE '^test [a-z0-9_]+ \.\.\. ok$' "$dir/run.out") || true
        [[ $lines == 601 && $oks == 601 ]] ||
            die "control output-reading: run $run of the tiny tests has $lines of 601 lines printed and $oks of 601 passes at the start of a line"
    done
    if INTERLEAVE_FAIL=1 "$dir/tiny" --show-output --test-threads=3 >"$dir/fail.out" 2>"$dir/fail.err"; then
        die 'control output-reading: the tiny tests passed although one was asked to fail'
    fi
    grep -qxF 'test fails_when_asked ... FAILED' "$dir/fail.out" ||
        die 'control output-reading: the failing tiny test has no whole FAILED line'
    printf 'control output-reading: the old reading misses interleaved lines; 20 runs of 601 tiny tests lost none\n'
}
