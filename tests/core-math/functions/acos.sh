# The controls of acos, sourced by check.sh (see tests/core-math/lib.sh for `control` and
# `unit_control`): each makes acos wrong in one way and requires the tests to fail.
controls_acos() {
    control acos-table-ulp acos_matches_core_math src/acos/tables.rs b\(0x3ff0055a27e0d033\) b\(0x3ff0055a27e0d034\)
    control acos-split-fma acos_matches_core_math src/acos/mod.rs 't = fma(x, x, -b(0x3f80000000000000) * jd);' 't = x * x - b(0x3f80000000000000) * jd;'
    # The NaN rule (src/nan.rs): a NaN argument returned as the default NaN (the C's payload-dropping
    # result), in the plain function and in a directed mode (both run the same body); an argument beyond 1
    # given a NaN that is not the default one.
    control acos-nan-payload-dropped acos_matches_core_math src/acos/mod.rs 'return quieted(x);' 'return f64::from_bits(0x7ff8000000000000);' 'NAN BITS'
    control acos-nan-payload-dropped-directed modes::acos::downward_matches_core_math src/acos/mod.rs 'return quieted(x);' 'return f64::from_bits(0x7ff8000000000000);' 'NAN BITS'
    control acos-invalid-not-default-nan modes::acos::upward_matches_core_math src/acos/mod.rs 'return DEFAULT_NAN;' 'return f64::from_bits(0xfff8000000000000);' 'NAN BITS'
    # acos(-1) is the sum of the pair of pi, rounded in the mode (the pair of 1 is zero, whose sum is +0).
    control acos-one-sum-plain-upward modes::acos::upward_matches_core_math src/acos/mod.rs 'return round_sum::<R>(f0h, f0l);' 'return f0h + f0l;'
    unit_control acos-unit-one-sum-plain acos::modes::tests::zero_is_pi_over_two_and_minus_one_is_pi_and_one_is_zero src/acos/mod.rs 'return round_sum::<R>(f0h, f0l);' 'return f0h + f0l;'
    # The rounding tests (src/acos/modes.rs): the C's own, where the shared fast form declines, run in
    # round-to-nearest (the central range's and the small argument's), and the two sums (the unit test
    # builds operands on which a plain sum differs).
    control acos-test-fallback-plain modes::acos::downward_matches_core_math src/acos/mod.rs 'ends_directed::<R>(fh, fl, eps)' 'ends::<Nearest>(fh, fl, eps)'
    control acos-small-test-fallback-plain modes::acos::upward_matches_core_math src/acos/mod.rs 'ends_directed::<R>(h, l, EPS1)' 'ends::<Nearest>(h, l, EPS1)'
    unit_control acos-unit-test-inner-sum-plain-upper-end acos::modes::tests::the_sums_of_the_test_round_in_the_mode src/acos/modes.rs 'let ub = round_sum::<R>(fh, round_sum::<R>(fl, eps));' 'let ub = round_sum::<R>(fh, fl + eps);'
    unit_control acos-unit-test-inner-sum-plain-lower-end acos::modes::tests::the_sums_of_the_test_round_in_the_mode src/acos/modes.rs 'let lb = round_sum::<R>(fh, round_sum::<R>(fl, -eps));' 'let lb = round_sum::<R>(fh, fl - eps);'
    unit_control acos-unit-test-outer-sum-plain-upper-end acos::modes::tests::the_sums_of_the_test_round_in_the_mode src/acos/modes.rs 'let ub = round_sum::<R>(fh, round_sum::<R>(fl, eps));' 'let ub = fh + round_sum::<R>(fl, eps);'
    unit_control acos-unit-test-outer-sum-plain-lower-end acos::modes::tests::the_sums_of_the_test_round_in_the_mode src/acos/modes.rs 'let lb = round_sum::<R>(fh, round_sum::<R>(fl, -eps));' 'let lb = fh + round_sum::<R>(fl, -eps);'
    control acos-test-outer-sum-plain-upper-end modes::acos::upward_matches_core_math src/acos/modes.rs 'let ub = round_sum::<R>(fh, round_sum::<R>(fl, eps));' 'let ub = fh + round_sum::<R>(fl, eps);'
    # The shared fast form's direction in a directed mode, and toward zero's sign.
    control acos-scaled-downward-wrong-way modes::acos::downward_matches_core_math src/rounding/scaled.rs 'RoundingMode::Downward => f64::from_bits(half_gap | SIGN),' 'RoundingMode::Downward => f64::from_bits(half_gap),'
    # The accurate path (src/acos/refine.rs) emulates the C's directed arithmetic operation by operation:
    # each kind of operation made plain (to nearest) must be caught by the oracle or by the unit test of the
    # arguments a hundred bits from a double. No known input is sensitive to the square root, the square, the
    # product of the pi tail, `muldd`, the additions and the exceptions 2, 3 and 5 (which the fast path or the
    # accurate path already decides in every directed mode): they have no control.
    control acos-accurate-div-plain modes::acos::upward_matches_core_math src/acos/refine.rs 'round_div::<R>(0.5, ch),' '0.5 / ch,'
    control acos-accurate-dv-plain modes::acos::upward_matches_core_math src/acos/refine.rs 'let dv = sub::<R>(sub::<R>(ch_part, sh_part), sub::<R>(dsc, dcs));' 'let dv = (ch_part - sh_part) - (dsc - dcs);'
    control acos-accurate-sum-plain-upward modes::acos::upward_matches_core_math src/acos/refine.rs '    round_sum::<R>(ph, pl)' '    ph + pl'
    control acos-accurate-sum-plain-downward modes::acos::downward_matches_core_math src/acos/refine.rs '    round_sum::<R>(ph, pl)' '    ph + pl'
    control acos-accurate-sum-plain-toward-zero modes::acos::toward_zero_matches_core_math src/acos/refine.rs '    round_sum::<R>(ph, pl)' '    ph + pl'
    control acos-dd-sub-plain modes::acos::upward_matches_core_math src/rounding/dd.rs '    round_sum::<R>(x, -y)' '    x - y'
    unit_control acos-unit-hard-sum-plain acos::modes::tests::the_arguments_a_hundred_bits_from_a_double_are_rounded_as_mpfr_does src/acos/refine.rs '    round_sum::<R>(ph, pl)' '    ph + pl'
    unit_control acos-unit-hard-sub-plain acos::modes::tests::the_arguments_a_hundred_bits_from_a_double_are_rounded_as_mpfr_does src/rounding/dd.rs '    round_sum::<R>(x, -y)' '    x - y'
    unit_control acos-unit-hard-div-plain acos::modes::tests::the_arguments_a_hundred_bits_from_a_double_are_rounded_as_mpfr_does src/acos/refine.rs 'round_div::<R>(0.5, ch),' '0.5 / ch,'
    # The table of exceptions: its five sums rounded in the mode (the last is a difference).
    control acos-exception-1-sum-plain modes::acos::upward_matches_core_math src/acos/refine.rs 'return round_sum::<R>(b(0x3e98000000000024), b(0x3b30000000000000));' 'return b(0x3e98000000000024) + b(0x3b30000000000000);'
    control acos-exception-4-sum-plain modes::acos::upward_matches_core_math src/acos/refine.rs 'return round_sum::<R>(b(0x3e88000000000009), b(0x3b20000000000000));' 'return b(0x3e88000000000009) + b(0x3b20000000000000);'
    unit_control acos-unit-exceptions-1-sum-plain acos::modes::tests::the_table_of_exceptions_is_rounded_in_each_mode src/acos/refine.rs 'return round_sum::<R>(b(0x3e98000000000024), b(0x3b30000000000000));' 'return b(0x3e98000000000024) + b(0x3b30000000000000);'
    unit_control acos-unit-exceptions-3-sum-plain acos::modes::tests::the_table_of_exceptions_is_rounded_in_each_mode src/acos/refine.rs 'return round_sum::<R>(b(0x3ff91e006d41d8d8), b(0x3ca8000000000000));' 'return b(0x3ff91e006d41d8d8) + b(0x3ca8000000000000);'
    unit_control acos-unit-exceptions-4-sum-plain acos::modes::tests::the_table_of_exceptions_is_rounded_in_each_mode src/acos/refine.rs 'return round_sum::<R>(b(0x3e88000000000009), b(0x3b20000000000000));' 'return b(0x3e88000000000009) + b(0x3b20000000000000);'
    # The exception flags of acos (src/acos/status.rs): each decision made wrong in one mode must be caught
    # by the comparison with the flags the C raises under fesetround of that mode. Invalid dropped for a
    # signaling NaN and for an argument beyond 1 (and for the infinities), acos(1) taken as inexact, the
    # inexact dropped for the zeros, an underflow and an overflow raised, and a result that is not
    # acos_with's.
    control acos-status-invalid-dropped exception_status::acos::nearest_matches_core_math src/acos/status.rs 'if ix & (1 << 51) == 0 {' 'if ix & (1 << 51) == 2 {'
    control acos-status-domain-not-invalid exception_status::acos::upward_matches_core_math src/acos/status.rs 'if aix > ONE {' 'if aix > 0x4000_0000_0000_0000 {'
    control acos-status-infinity-not-invalid exception_status::acos::downward_matches_core_math src/acos/status.rs 'if aix > ONE {' 'if aix > ONE && aix < 0x7ff0_0000_0000_0000 {'
    control acos-status-one-inexact exception_status::acos::nearest_matches_core_math src/acos/status.rs 'if ix == ONE {' 'if ix == ONE + 1 {'
    control acos-status-zero-exact exception_status::acos::toward_zero_matches_core_math src/acos/status.rs 'if ix == ONE {' 'if ix == ONE || aix == 0 {'
    control acos-status-minus-one-exact exception_status::acos::upward_matches_core_math src/acos/status.rs 'if ix == ONE {' 'if ix == ONE || ix == ONE | (1 << 63) {'
    control acos-status-underflow-raised exception_status::acos::downward_matches_core_math src/acos/status.rs '    Status::INEXACT' '    if aix < 0x0010_0000_0000_0000 { Status::INEXACT | Status::UNDERFLOW } else { Status::INEXACT }'
    control acos-status-overflow-raised exception_status::acos::toward_zero_matches_core_math src/acos/status.rs 'if aix > ONE {' 'if aix > ONE || aix == 0x3fe0_0000_0000_0000 { return Status::INEXACT | Status::OVERFLOW; } if aix > ONE {'
    control acos-status-wrong-result exception_status::acos::upward_matches_core_math src/acos/status.rs '(acos_with::<R>(x), flags(x))' '(acos_with::<crate::Nearest>(x), flags(x))'
    # The table of flags written from IEEE 754 (tests/support/acos_status.txt), wrong in one row: both the
    # port's test and the C's comparison with the table must fail.
    control acos-status-table-port acos::matches_the_table_in_downward_mode tests/support/acos_status.txt 'one                  0x3ff0000000000000  -   -   -   -' 'one                  0x3ff0000000000000  -   -   X   -' "table entries differ from IEEE 754" status_tables
    control acos-status-table-c exception_status::acos::core_math_c_raises_the_flags_of_ieee_754_on_the_table tests/support/acos_status.txt 'signaling-nan        0x7ff4000000000000  I   I   I   I' 'signaling-nan        0x7ff4000000000000  I   I   -   I' "table entries differ from IEEE 754"
    control acos-status-table-port-zero acos::matches_the_table_in_upward_mode tests/support/acos_status.txt '+zero                0x0000000000000000  X   X   X   X' '+zero                0x0000000000000000  X   -   X   X' "table entries differ from IEEE 754" status_tables
}
