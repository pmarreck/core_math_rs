# The controls of asin, sourced by check.sh (see tests/core-math/lib.sh for `control` and
# `unit_control`): each makes asin wrong in one way and requires the tests to fail.
controls_asin() {
    control asin-table-ulp asin_matches_core_math src/asin/tables.rs b\(0x3ff0055a27e0d033\) b\(0x3ff0055a27e0d034\)
    control asin-split-fma asin_matches_core_math src/asin/mod.rs 't = fma(x, x, -b(0x3f80000000000000) * jd);' 't = x * x - b(0x3f80000000000000) * jd;'
    # The NaN rule (src/nan.rs): a NaN argument returned as the default NaN (the C's payload-dropping
    # result), in the plain function and in a directed mode (both run the same body); an argument beyond 1
    # given a NaN that is not the default one.
    control asin-nan-payload-dropped asin_matches_core_math src/asin/mod.rs 'return quieted(x);' 'return f64::from_bits(0x7ff8000000000000);' 'NAN BITS'
    control asin-nan-payload-dropped-directed modes::asin::downward_matches_core_math src/asin/mod.rs 'return quieted(x);' 'return f64::from_bits(0x7ff8000000000000);' 'NAN BITS'
    control asin-invalid-not-default-nan modes::asin::upward_matches_core_math src/asin/mod.rs 'return DEFAULT_NAN;' 'return f64::from_bits(0xfff8000000000000);' 'NAN BITS'
    # The tiny range (|x| < 0x1.7137449123ef6p-26, the C's fma(2^-55, x, x) in the mode): rounded in another
    # mode, the addend's sign changed (x moves toward zero instead of away), the range extended to 2^-24
    # (where asin(x) is more than a gap beyond x), a zero argument that loses its sign.
    control asin-tiny-downward-as-upward modes::asin::downward_matches_core_math src/asin/mod.rs 'round_fma::<R>(b(0x3c80000000000000), x, x)' 'round_fma::<crate::Upward>(b(0x3c80000000000000), x, x)'
    control asin-tiny-upward-as-downward modes::asin::upward_matches_core_math src/asin/mod.rs 'round_fma::<R>(b(0x3c80000000000000), x, x)' 'round_fma::<crate::Downward>(b(0x3c80000000000000), x, x)'
    control asin-tiny-toward-zero-as-upward modes::asin::toward_zero_matches_core_math src/asin/mod.rs 'round_fma::<R>(b(0x3c80000000000000), x, x)' 'round_fma::<crate::Upward>(b(0x3c80000000000000), x, x)'
    control asin-tiny-minus-addend modes::asin::upward_matches_core_math src/asin/mod.rs 'round_fma::<R>(b(0x3c80000000000000), x, x)' 'round_fma::<R>(b(0xbc80000000000000), x, x)'
    control asin-tiny-threshold modes::asin::upward_matches_core_math src/asin/mod.rs 'if ax < 0x7cae26e892247dec {' 'if ax < 0x7cc0000000000000 {'
    control asin-tiny-zero-sign modes::asin::upward_matches_core_math src/asin/mod.rs 'round_fma::<R>(b(0x3c80000000000000), x, x)' 'round_fma::<R>(b(0x3c80000000000000), x, x.abs())'
    unit_control asin-unit-tiny-as-nearest asin::modes::tests::the_tiny_range_upward_is_the_closed_form src/asin/mod.rs 'round_fma::<R>(b(0x3c80000000000000), x, x)' 'round_fma::<crate::Nearest>(b(0x3c80000000000000), x, x)'
    # asin(+-1) is the sum of pi/2's pair, rounded in the mode.
    control asin-one-sum-plain-upward modes::asin::upward_matches_core_math src/asin/mod.rs 'return round_sum::<R>(f0h, f0l);' 'return f0h + f0l;'
    unit_control asin-unit-one-sum-plain asin::modes::tests::plus_or_minus_one_is_the_double_below_pi_over_two_or_the_next src/asin/mod.rs 'return round_sum::<R>(f0h, f0l);' 'return f0h + f0l;'
    # The rounding test (src/asin/modes.rs): the C's own, where the shared fast form declines, run in
    # round-to-nearest, and its two sums (the unit test builds operands on which a plain sum differs).
    control asin-test-fallback-plain modes::asin::downward_matches_core_math src/asin/mod.rs 'ends_directed::<R>(fh, fl, eps)' 'ends::<Nearest>(fh, fl, eps)'
    unit_control asin-unit-test-inner-sum-plain-upper-end asin::modes::tests::the_sums_of_the_test_round_in_the_mode src/asin/modes.rs 'let ub = round_sum::<R>(fh, round_sum::<R>(fl, eps));' 'let ub = round_sum::<R>(fh, fl + eps);'
    unit_control asin-unit-test-inner-sum-plain-lower-end asin::modes::tests::the_sums_of_the_test_round_in_the_mode src/asin/modes.rs 'let lb = round_sum::<R>(fh, round_sum::<R>(fl, -eps));' 'let lb = round_sum::<R>(fh, fl - eps);'
    unit_control asin-unit-test-outer-sum-plain-upper-end asin::modes::tests::the_sums_of_the_test_round_in_the_mode src/asin/modes.rs 'let ub = round_sum::<R>(fh, round_sum::<R>(fl, eps));' 'let ub = fh + round_sum::<R>(fl, eps);'
    unit_control asin-unit-test-outer-sum-plain-lower-end asin::modes::tests::the_sums_of_the_test_round_in_the_mode src/asin/modes.rs 'let lb = round_sum::<R>(fh, round_sum::<R>(fl, -eps));' 'let lb = fh + round_sum::<R>(fl, -eps);'
    # The shared fast form's direction in a directed mode, and toward zero's sign.
    control asin-scaled-downward-wrong-way modes::asin::downward_matches_core_math src/rounding/scaled.rs 'RoundingMode::Downward => f64::from_bits(half_gap | SIGN),' 'RoundingMode::Downward => f64::from_bits(half_gap),'
    control asin-scaled-toward-zero-wrong-sign modes::asin::toward_zero_matches_core_math src/rounding/scaled.rs '_ => f64::from_bits(half_gap | (!bits & SIGN)),' '_ => f64::from_bits(half_gap | SIGN),'
    # The accurate path (src/asin/refine.rs) emulates the C's directed arithmetic operation by operation.
    # Each kind of operation made plain (to nearest) must be caught by the oracle or by the unit test of the
    # arguments a hundred bits from a double (whose expected results are MPFR's). No known input is sensitive
    # to the square root, the square (its product and its fused multiply-add), the product of the pi tail,
    # the additions and the fused multiply-add of the double-double helpers and the polynomial tail: no control.
    control asin-accurate-div-plain modes::asin::upward_matches_core_math src/asin/refine.rs 'round_div::<R>(0.5, ch),' '0.5 / ch,'
    control asin-accurate-magic-plain modes::asin::upward_matches_core_math src/asin/refine.rs 'let sc = sub::<R>(round_fma::<R>(sh, dch, MAGIC), MAGIC);' 'let sc = crate::fma::fma(sh, dch, MAGIC) - MAGIC;'
    control asin-accurate-dv-plain modes::asin::upward_matches_core_math src/asin/refine.rs 'let dv = sub::<R>(sub::<R>(ch_part, sh_part), sub::<R>(dsc, dcs));' 'let dv = (ch_part - sh_part) - (dsc - dcs);'
    unit_control asin-unit-hard-sub-plain asin::modes::tests::the_arguments_a_hundred_bits_from_a_double_are_rounded_as_mpfr_does src/rounding/dd.rs '    round_sum::<R>(x, -y)' '    x - y'
    unit_control asin-unit-hard-mul-plain asin::modes::tests::the_arguments_a_hundred_bits_from_a_double_are_rounded_as_mpfr_does src/rounding/dd.rs '    round_product::<R>(x, y)' '    x * y'
    unit_control asin-unit-hard-fastsum-plain asin::modes::tests::the_arguments_a_hundred_bits_from_a_double_are_rounded_as_mpfr_does src/rounding/dd.rs '(sh, add::<R>(add::<R>(xl, yl), sl))' '(sh, (xl + yl) + sl)'
    unit_control asin-unit-hard-twosum-fasttwosum-plain asin::modes::tests::the_arguments_a_hundred_bits_from_a_double_are_rounded_as_mpfr_does src/rounding/dd.rs '    (s, sub::<R>(y, z))' '    (s, y - z)'
    control asin-accurate-sum-plain-upward modes::asin::upward_matches_core_math src/asin/refine.rs 'let mut res = round_sum::<R>(ph, pl);' 'let mut res = ph + pl;'
    control asin-accurate-sum-plain-downward modes::asin::downward_matches_core_math src/asin/refine.rs 'let mut res = round_sum::<R>(ph, pl);' 'let mut res = ph + pl;'
    control asin-accurate-sum-plain-toward-zero modes::asin::toward_zero_matches_core_math src/asin/refine.rs 'let mut res = round_sum::<R>(ph, pl);' 'let mut res = ph + pl;'
    unit_control asin-unit-hard-arguments-sum-plain asin::modes::tests::the_arguments_a_hundred_bits_from_a_double_are_rounded_as_mpfr_does src/asin/refine.rs 'let mut res = round_sum::<R>(ph, pl);' 'let mut res = ph + pl;'
    # The table of exceptions: its sums rounded in the mode (positive and negative argument) and the sign
    # of its first tail.
    control asin-exceptions-sum-plain-upward modes::asin::upward_matches_core_math src/asin/refine.rs 'round_sum::<R>(DB[lo][1], DB[lo][2])' 'DB[lo][1] + DB[lo][2]'
    unit_control asin-unit-exceptions-sum-plain asin::modes::tests::the_table_of_exceptions_is_rounded_in_each_mode src/asin/refine.rs 'round_sum::<R>(DB[lo][1], DB[lo][2])' 'DB[lo][1] + DB[lo][2]'
    unit_control asin-unit-exceptions-sum-plain-negative asin::modes::tests::the_table_of_exceptions_is_rounded_in_each_mode src/asin/refine.rs 'round_sum::<R>(-DB[lo][1], -DB[lo][2])' '-DB[lo][1] - DB[lo][2]'
    # The exception flags of asin (src/asin/status.rs): each decision made wrong in one mode must be caught
    # by the comparison with the flags the C raises under fesetround of that mode. Invalid dropped for a
    # signaling NaN and for an argument beyond 1, the zero taken as inexact, the subnormal arguments taken
    # as exact, underflow dropped, raised for the least normal, dropped for the largest subnormal, an
    # overflow raised for a large argument, and a result that is not asin_with's.
    control asin-status-invalid-dropped exception_status::asin::nearest_matches_core_math src/asin/status.rs 'if ix & (1 << 51) == 0 {' 'if ix & (1 << 51) == 2 {'
    control asin-status-domain-not-invalid exception_status::asin::upward_matches_core_math src/asin/status.rs 'if aix > ONE {' 'if aix > 0x4000_0000_0000_0000 {'
    control asin-status-infinity-not-invalid exception_status::asin::downward_matches_core_math src/asin/status.rs 'if aix > ONE {' 'if aix > ONE && aix < 0x7ff0_0000_0000_0000 {'
    control asin-status-zero-inexact exception_status::asin::nearest_matches_core_math src/asin/status.rs 'if aix == 0 {' 'if aix == 1 {'
    control asin-status-inexact-subnormal exception_status::asin::nearest_matches_core_math src/asin/status.rs 'if aix == 0 {' 'if aix < 0x0010_0000_0000_0000 {'
    control asin-status-underflow-dropped exception_status::asin::upward_matches_core_math src/asin/status.rs 'if aix < LEAST_NORMAL {' 'if false {'
    control asin-status-underflow-least-normal exception_status::asin::downward_matches_core_math src/asin/status.rs 'if aix < LEAST_NORMAL {' 'if aix <= LEAST_NORMAL {'
    control asin-status-underflow-largest-subnormal exception_status::asin::upward_matches_core_math src/asin/status.rs 'if aix < LEAST_NORMAL {' 'if aix < LEAST_NORMAL - 1 {'
    control asin-status-overflow-raised exception_status::asin::toward_zero_matches_core_math src/asin/status.rs 'if aix == 0 {' 'if aix > 0x3fe0_0000_0000_0000 { return Status::INEXACT | Status::OVERFLOW; } if aix == 0 {'
    control asin-status-wrong-result exception_status::asin::upward_matches_core_math src/asin/status.rs '(asin_with::<R>(x), flags(x))' '(asin_with::<crate::Nearest>(x), flags(x))'
    # The table of flags written from IEEE 754 (tests/support/asin_status.txt), wrong in one row: both the
    # port's test and the C's comparison with the table must fail.
    control asin-status-table-port asin::matches_the_table_in_downward_mode tests/support/asin_status.txt 'one                  0x3ff0000000000000  X   X   X   X' 'one                  0x3ff0000000000000  X   X   -   X' "table entries differ from IEEE 754" status_tables
    control asin-status-table-c exception_status::asin::core_math_c_raises_the_flags_of_ieee_754_on_the_table tests/support/asin_status.txt 'signaling-nan        0x7ff4000000000000  I   I   I   I' 'signaling-nan        0x7ff4000000000000  I   I   -   I' "table entries differ from IEEE 754"
    control asin-status-table-port-underflow asin::matches_the_table_in_upward_mode tests/support/asin_status.txt 'largest-subnormal    0x000fffffffffffff  UX  UX  UX  UX' 'largest-subnormal    0x000fffffffffffff  UX  X   UX  UX' "table entries differ from IEEE 754" status_tables
}
