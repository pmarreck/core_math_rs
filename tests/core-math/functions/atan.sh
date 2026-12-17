# The controls of atan, sourced by check.sh (see tests/core-math/lib.sh for `control` and
# `unit_control`): each makes atan wrong in one way and requires the tests to fail.
controls_atan() {
    control atan-table-ulp atan_matches_core_math src/atan/tables.rs b\(0x3f89224e047e368e\) b\(0x3f89224e047e368f\)
    control atan-split-fma atan_matches_core_math src/atan/refine.rs 'let mut ahhl = round_fma::<R>(ch, xh, -ahhh);' 'let mut ahhl = ch * xh - ahhh;'
    # The NaN rule (src/nan.rs): a NaN argument returned as the default NaN (the C's payload-dropping
    # result), in the plain function and in a directed mode (both run the same body).
    control atan-nan-payload-dropped atan_matches_core_math src/atan/mod.rs 'return quieted(x);' 'return f64::from_bits(0x7ff8000000000000);' 'NAN BITS'
    control atan-nan-payload-dropped-directed modes::atan::downward_matches_core_math src/atan/mod.rs 'return quieted(x);' 'return f64::from_bits(0x7ff8000000000000);' 'NAN BITS'
    # The tiny range (|x| < 2^-27, the C's fma(-2^-54, x, x) in the mode): rounded in another mode, the
    # addend's sign changed (x moves away from zero instead of toward it), the range extended to 2^-24
    # (2^-24, where atan(x) is more than a gap below x), a zero argument that loses its sign.
    control atan-tiny-downward-as-upward modes::atan::downward_matches_core_math src/atan/mod.rs 'return round_fma::<R>(b(0xbc90000000000000), x, x);' 'return round_fma::<crate::Upward>(b(0xbc90000000000000), x, x);'
    control atan-tiny-upward-as-downward modes::atan::upward_matches_core_math src/atan/mod.rs 'return round_fma::<R>(b(0xbc90000000000000), x, x);' 'return round_fma::<crate::Downward>(b(0xbc90000000000000), x, x);'
    control atan-tiny-toward-zero-as-nearest modes::atan::toward_zero_matches_core_math src/atan/mod.rs 'return round_fma::<R>(b(0xbc90000000000000), x, x);' 'return round_fma::<crate::Nearest>(b(0xbc90000000000000), x, x);'
    control atan-tiny-plus-addend modes::atan::upward_matches_core_math src/atan/mod.rs 'return round_fma::<R>(b(0xbc90000000000000), x, x);' 'return round_fma::<R>(b(0x3c90000000000000), x, x);'
    control atan-tiny-threshold modes::atan::downward_matches_core_math src/atan/mod.rs 'if at < 0x3e40000000000000 {' 'if at < 0x3e70000000000000 {'
    control atan-tiny-zero-sign modes::atan::downward_matches_core_math src/atan/mod.rs 'return x;' 'return 0.0;'
    unit_control atan-unit-tiny-as-nearest atan::modes::tests::the_tiny_range_upward_is_the_closed_form src/atan/mod.rs 'return round_fma::<R>(b(0xbc90000000000000), x, x);' 'return round_fma::<crate::Nearest>(b(0xbc90000000000000), x, x);'
    # The rounding test of the small range (src/atan/modes.rs `asymmetric_test`): the C's two sums, each
    # rounded in the mode, with the lower end `-epsm` (half of `epsp`): the ends swapped to one side, the
    # sums plain, the inner sum plain, the outer sum plain.
    control atan-small-lower-end-sign modes::atan::upward_matches_core_math src/atan/mod.rs 'ends::<R>(x, f, epsp, -epsm)' 'ends::<R>(x, f, epsp, epsm)'
    control atan-small-plain-sums modes::atan::downward_matches_core_math src/atan/mod.rs 'ends::<R>(x, f, epsp, -epsm)' 'ends::<Nearest>(x, f, epsp, -epsm)'
    unit_control atan-unit-test-inner-sum-plain-upward atan::modes::tests::the_sums_of_the_test_round_in_the_mode src/atan/modes.rs 'let ub = round_sum::<R>(round_sum::<R>(f, up), outer);' 'let ub = round_sum::<R>(f + up, outer);'
    unit_control atan-unit-test-inner-sum-plain-lower-end atan::modes::tests::the_sums_of_the_test_round_in_the_mode src/atan/modes.rs 'let lb = round_sum::<R>(round_sum::<R>(f, down), outer);' 'let lb = round_sum::<R>(f + down, outer);'
    control atan-test-outer-sum-plain-downward modes::atan::downward_matches_core_math src/atan/modes.rs 'let lb = round_sum::<R>(round_sum::<R>(f, down), outer);' 'let lb = round_sum::<R>(f, down) + outer;'
    control atan-test-outer-sum-plain-upward modes::atan::upward_matches_core_math src/atan/modes.rs 'let ub = round_sum::<R>(round_sum::<R>(f, up), outer);' 'let ub = round_sum::<R>(f, up) + outer;'
    unit_control atan-unit-test-outer-sum-plain-toward-zero atan::modes::tests::the_sums_of_the_test_round_in_the_mode src/atan/modes.rs 'let ub = round_sum::<R>(round_sum::<R>(f, up), outer);' 'let ub = round_sum::<R>(f, up) + outer;'
    # The central range's test: the C's own, where the shared fast form declines, run in round-to-nearest.
    # (A control that narrows the interval the fast form is given, `e.abs() * 0.5`, survives the subset:
    # a decision it takes wrongly needs a value within half the bound of a double. The fast form's
    # contract is the helper's, with its own lemmas.)
    control atan-central-fallback-plain modes::atan::downward_matches_core_math src/atan/mod.rs 'ends_directed::<R>(ah, al, e, -e)' 'ends::<Nearest>(ah, al, e, -e)'
    # The shared fast form's direction in a directed mode, and toward zero's sign.
    control atan-scaled-downward-wrong-way modes::atan::downward_matches_core_math src/rounding/scaled.rs 'RoundingMode::Downward => f64::from_bits(half_gap | SIGN),' 'RoundingMode::Downward => f64::from_bits(half_gap),'
    control atan-scaled-toward-zero-wrong-sign modes::atan::toward_zero_matches_core_math src/rounding/scaled.rs '_ => f64::from_bits(half_gap | (!bits & SIGN)),' '_ => f64::from_bits(half_gap | SIGN),'
    # The sum of pi/2's pair for a huge argument (the C's `ah + al`), plain in a directed mode.
    control atan-pair-sum-plain-upward modes::atan::upward_matches_core_math src/atan/mod.rs 'return round_sum::<R>(ah, al);' 'return ah + al;'
    control atan-pair-sum-plain-downward modes::atan::downward_matches_core_math src/atan/mod.rs 'return round_sum::<R>(ah, al);' 'return ah + al;'
    unit_control atan-unit-pair-sum-plain atan::modes::tests::the_pair_range_is_the_double_below_pi_over_two_or_the_next src/atan/mod.rs 'return round_sum::<R>(ah, al);' 'return ah + al;'
    # The accurate path's last sum, plain, and its table of exceptions (the first row's sign, the sums plain).
    # No known input is sensitive to the product, the fused multiply-add, the division of the huge argument,
    # the products of the center, `adddd`, `muldd_acc`, `polydd` or the first `phi` of the accurate path, made plain:
    # they have no control (the final sum and the reciprocal are caught).
    control atan-accurate-reciprocal-plain modes::atan::upward_matches_core_math src/atan/refine.rs 'let r = round_div::<R>(1.0, v);' 'let r = 1.0 / v;'
    control atan-accurate-sum-plain-upward modes::atan::upward_matches_core_math src/atan/refine.rs 'round_sum::<R>(v1, v0)' 'v1 + v0'
    control atan-accurate-sum-plain-downward modes::atan::downward_matches_core_math src/atan/refine.rs 'round_sum::<R>(v1, v0)' 'v1 + v0'
    control atan-accurate-sum-plain-toward-zero modes::atan::toward_zero_matches_core_math src/atan/refine.rs 'round_sum::<R>(v1, v0)' 'v1 + v0'
    unit_control atan-unit-accurate-sum-plain atan::modes::tests::the_fast_path_agrees_with_the_accurate_path_upward src/atan/refine.rs 'round_sum::<R>(v1, v0)' 'v1 + v0'
    control atan-exceptions-sum-plain-upward modes::atan::upward_matches_core_math src/atan/refine.rs 'round_sum::<R>(entry[1].copysign(x), 1.0f64.copysign(x) * entry[2])' 'entry[1].copysign(x) + 1.0f64.copysign(x) * entry[2]'
    unit_control atan-unit-exceptions-sum-plain atan::modes::tests::the_table_of_exceptions_is_rounded_in_each_mode src/atan/refine.rs 'round_sum::<R>(entry[1].copysign(x), 1.0f64.copysign(x) * entry[2])' 'entry[1].copysign(x) + 1.0f64.copysign(x) * entry[2]'
    unit_control atan-unit-exceptions-sign atan::modes::tests::the_table_of_exceptions_is_rounded_in_each_mode src/atan/refine.rs 'b(0x3c20000000000000),' 'b(0xbc20000000000000),'
    # The exception flags of atan (src/atan/status.rs): each decision made wrong in one mode must be caught
    # by the comparison with the flags the C raises under fesetround of that mode. Invalid dropped for a
    # signaling NaN, the zero taken as inexact, the infinity taken as invalid, the subnormal arguments
    # taken as exact, underflow dropped, raised for the least normal in every mode (it depends on the mode),
    # dropped for the least normal where the mode moves toward zero, an overflow raised for a huge
    # argument, and a result that is not atan_with's.
    control atan-status-invalid-dropped exception_status::atan::nearest_matches_core_math src/atan/status.rs 'if ix & (1 << 51) == 0 {' 'if ix & (1 << 51) == 2 {'
    control atan-status-zero-inexact exception_status::atan::nearest_matches_core_math src/atan/status.rs 'if aix == 0 {' 'if aix == 1 {'
    control atan-status-infinity-invalid exception_status::atan::upward_matches_core_math src/atan/status.rs 'if aix == 0 {' 'if aix == 0x7ff0_0000_0000_0000 {'
    control atan-status-inexact-subnormal exception_status::atan::nearest_matches_core_math src/atan/status.rs 'if aix == 0 {' 'if aix < 0x0010_0000_0000_0000 {'
    control atan-status-underflow-dropped exception_status::atan::upward_matches_core_math src/atan/status.rs 'if aix < LEAST_NORMAL || (aix == LEAST_NORMAL && below) {' 'if false {'
    control atan-status-underflow-least-normal-always exception_status::atan::nearest_matches_core_math src/atan/status.rs 'if aix < LEAST_NORMAL || (aix == LEAST_NORMAL && below) {' 'if aix <= LEAST_NORMAL {'
    control atan-status-underflow-least-normal-never exception_status::atan::toward_zero_matches_core_math src/atan/status.rs 'if aix < LEAST_NORMAL || (aix == LEAST_NORMAL && below) {' 'if aix < LEAST_NORMAL {'
    control atan-status-underflow-downward-sign exception_status::atan::downward_matches_core_math src/atan/status.rs 'RoundingMode::Downward => !negative,' 'RoundingMode::Downward => negative,'
    control atan-status-underflow-upward-sign exception_status::atan::upward_matches_core_math src/atan/status.rs 'RoundingMode::Upward => negative,' 'RoundingMode::Upward => !negative,'
    control atan-status-overflow-raised exception_status::atan::toward_zero_matches_core_math src/atan/status.rs 'let negative = ix >> 63 != 0;' 'if aix > 0x7e00_0000_0000_0000 { return Status::INEXACT | Status::OVERFLOW; } let negative = ix >> 63 != 0;'
    control atan-status-wrong-result exception_status::atan::upward_matches_core_math src/atan/status.rs '(atan_with::<R>(x), flags::<R>(x))' '(atan_with::<crate::Nearest>(x), flags::<R>(x))'
    # The table of flags written from IEEE 754 (tests/support/atan_status.txt), wrong in one row: both the
    # port's test and the C's comparison with the table must fail.
    control atan-status-table-port atan::matches_the_table_in_downward_mode tests/support/atan_status.txt 'one                  0x3ff0000000000000  X   X   X   X' 'one                  0x3ff0000000000000  X   X   -   X' "table entries differ from IEEE 754" status_tables
    control atan-status-table-c exception_status::atan::core_math_c_raises_the_flags_of_ieee_754_on_the_table tests/support/atan_status.txt 'signaling-nan        0x7ff4000000000000  I   I   I   I' 'signaling-nan        0x7ff4000000000000  I   I   -   I' "table entries differ from IEEE 754"
    control atan-status-table-port-underflow atan::matches_the_table_in_upward_mode tests/support/atan_status.txt 'minus-least-normal   0x8010000000000000  X   UX  X   UX' 'minus-least-normal   0x8010000000000000  X   X   X   UX' "table entries differ from IEEE 754" status_tables
}
