# Helpers of the binary16 controls, sourced by check.sh after lib.sh.

# control16 NAME TEST FILE OLD NEW [MESSAGE [TARGET]]: `control` of lib.sh for the binary16 tests:
# the integration test TARGET is `oracle16` unless given (lib.sh gives a target whose name ends in 16
# the `f16` feature), and MESSAGE is the harness's own ("differ from CORE-MATH" unless given).
control16() {
    control "$1" "$2" "$3" "$4" "$5" "${6:-differ from CORE-MATH}" "${7:-oracle16}"
}

# controls_binary16_helpers: the helpers of src/rounding/half.rs and the binary16 NaN rule, each made
# wrong in one way. The oracle sees a wrong conversion at once, so each is also held by the unit test
# that compares it with integer arithmetic, which must fail.
controls_binary16_helpers() {
    unit_control to-f16-upward-wrong-way rounding::half::tests::a_float_and_a_double_convert_to_a_binary16_as_the_integer_reference_rounds_them src/rounding/half.rs 'RoundingMode::Upward => m < d,' 'RoundingMode::Upward => m > d,'
    unit_control to-f16-toward-zero-wrong-sign rounding::half::tests::a_float_and_a_double_convert_to_a_binary16_as_the_integer_reference_rounds_them src/rounding/half.rs 'RoundingMode::TowardZero => d < 0.0 && m < d,' 'RoundingMode::TowardZero => d < 0.0 && m > d,'
    unit_control to-f16-downward-wrong-way rounding::half::tests::a_float_and_a_double_convert_to_a_binary16_as_the_integer_reference_rounds_them src/rounding/half.rs 'RoundingMode::Downward => m > d,' 'RoundingMode::Downward => m < d,'
    unit_control to-f16-directed-modes-plain rounding::half::tests::every_float_converts_as_the_integer_reference_rounds_it src/rounding/half.rs 'directed::<R>(n, f64::from(x))' 'n'
    unit_control to-f16-next-down-not-mirrored rounding::half::tests::the_next_value_up_and_down_is_the_adjacent_one_for_every_pattern src/rounding/half.rs 'next_up16(s ^ 0x8000) ^ 0x8000' 'next_up16(s)'
    unit_control to-f16-next-up-from-zero rounding::half::tests::the_next_value_up_and_down_is_the_adjacent_one_for_every_pattern src/rounding/half.rs '    if s & 0x7fff == 0 {' '    if s == 0 {'
    unit_control to-f16-double-through-float rounding::half::tests::a_double_just_above_a_tie_is_not_rounded_through_a_float src/rounding/half.rs 'let n = d as f16;' 'let n = (d as f32) as f16;'
    unit_control nan-quieting-dropped16 nan::tests::a_binary16_nan_keeps_its_sign_and_payload_and_becomes_quiet src/nan.rs '        bits | QUIET16' '        bits'
    unit_control nan-default-negative16 nan::tests::the_binary16_default_nan_is_positive_quiet_with_zero_payload src/nan.rs 'pub(crate) const DEFAULT_NAN16: u16 = 0x7e00;' 'pub(crate) const DEFAULT_NAN16: u16 = 0xfe00;'
}
