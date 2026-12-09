# The controls that belong to no one function, sourced by check.sh (see lib.sh for `control` and
# `unit_control`): the rounding helpers, the oracle program itself and the log keeping.
controls_general() {
    local flags_dir chatty_dir log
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
    # The rounding helpers against the exact sum and product as integers: a helper that moves the wrong way
    # downward, an emulated fused multiply-add without the low part of the product, and a sum rounded to
    # odd that is even.
    unit_control rounding-helper-wrong-way rounding::tests::sums_round_as_the_exact_sum_does src/rounding.rs 'RoundingMode::Downward => e < 0.0,' 'RoundingMode::Downward => e > 0.0,'
    unit_control rounding-fma-without-low-part-unit rounding::tests::fused_multiply_adds_round_as_the_exact_value_does src/rounding.rs 'let v = sum_to_odd(tl, ul);' 'let v = tl;'
    unit_control rounding-odd-sum-even rounding::tests::a_sum_rounded_to_odd_is_the_odd_neighbor src/rounding.rs 'if e == 0.0 || s.to_bits() & 1 == 1 {' 'if e == 0.0 || s.to_bits() & 1 == 0 {'
    # The inline round_ties_even of builds without SSE4.1 (FMA implies SSE4.1, so
    # this control builds for baseline x86-64): without its sign, -0.3 rounds to +0.
    unit_control round-ties-even-sign tests::round_ties_even_is_the_standard_librarys src/lib.rs '- b(0x4330000000000000)).copysign(y)' '- b(0x4330000000000000))' baseline
}
