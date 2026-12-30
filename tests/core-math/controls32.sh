# Helpers of the binary32 controls, sourced by check.sh after lib.sh.

# control32 NAME TEST FILE OLD NEW [MESSAGE [TARGET]]: `control` of lib.sh for the binary32 tests:
# the integration test TARGET is `oracle32` unless given, and MESSAGE is the harness's own
# ("differ from CORE-MATH" unless given).
control32() {
    control "$1" "$2" "$3" "$4" "$5" "${6:-differ from CORE-MATH}" "${7:-oracle32}"
}

# controls_binary32_helpers: the helpers of src/rounding/single.rs, each made wrong in one way. The
# oracle sees a wrong conversion at once, but not a wrong sum or fused multiply-add of the float
# branches of sinf (which differ from the right ones only for operands the oracle's inputs do not
# contain, as a sum of floats whose exponents are far apart), so each is also held by the unit test
# that compares it with integer arithmetic, which must fail.
controls_binary32_helpers() {
    unit_control to-f32-upward-wrong-way rounding::single::tests::a_double_converts_to_a_float_as_the_integer_reference_rounds_it src/rounding/single.rs 'RoundingMode::Upward => m < d,' 'RoundingMode::Upward => m > d,'
    unit_control to-f32-toward-zero-wrong-sign rounding::single::tests::a_double_converts_to_a_float_as_the_integer_reference_rounds_it src/rounding/single.rs 'RoundingMode::TowardZero => d < 0.0 && m < d,' 'RoundingMode::TowardZero => d < 0.0 && m > d,'
    unit_control to-f32-downward-wrong-way rounding::single::tests::a_double_converts_to_a_float_as_the_integer_reference_rounds_it src/rounding/single.rs 'RoundingMode::Downward => m > d,' 'RoundingMode::Downward => m < d,'
    unit_control mul32-nearest-in-the-mode rounding::single::tests::a_float_product_sum_and_fused_product_are_rounded_once_in_the_mode src/rounding/single.rs 'to_f32::<R>(f64::from(a) * f64::from(b))' 'to_f32::<crate::Nearest>(f64::from(a) * f64::from(b))'
    unit_control add32-plain-double-sum rounding::single::tests::a_float_product_sum_and_fused_product_are_rounded_once_in_the_mode src/rounding/single.rs 'to_f32::<R>(round_sum::<R>(f64::from(a), f64::from(b)))' 'to_f32::<R>(f64::from(a) + f64::from(b))'
    unit_control fma32-without-sticky rounding::single::tests::a_float_product_sum_and_fused_product_are_rounded_once_in_the_mode src/rounding/single.rs 'let sum = sum_to_odd(product, addend);' 'let sum = product + addend;'
    unit_control fma32-nearest-unfused rounding::single::tests::a_float_product_sum_and_fused_product_are_rounded_once_in_the_mode src/rounding/single.rs 'return fmaf(a, b, c);' 'return a * b + c;'
    unit_control fma32-nearest-unfused-baseline rounding::single::tests::a_float_product_sum_and_fused_product_are_rounded_once_in_the_mode src/rounding/single.rs 'return fmaf(a, b, c);' 'return a * b + c;' baseline
    unit_control fma32-infinity-rounded rounding::single::tests::a_fused_product_of_zeros_infinities_and_nans_is_the_ieee_one_in_every_mode src/rounding/single.rs 'if R::MODE == RoundingMode::Nearest || !(product.is_finite() && addend.is_finite()) {' 'if R::MODE == RoundingMode::Nearest {'
    unit_control fma32-exact-zero-plain rounding::single::tests::a_fused_product_of_zeros_infinities_and_nans_is_the_ieee_one_in_every_mode src/rounding/single.rs 'return round_sum::<R>(product, addend) as f32;' 'return sum as f32;'
    unit_control nan-quieting-dropped nan::tests::a_binary32_nan_keeps_its_sign_and_payload_and_becomes_quiet src/nan.rs 'f32::from_bits(bits | QUIET32)' 'f32::from_bits(bits)'
    unit_control nan-two-order nan::tests::of_two_binary32_nans_a_signaling_one_comes_first_then_the_first_argument src/nan.rs 'if is_signaling32(a_bits) || (a_is_nan && !is_signaling32(b_bits)) {' 'if a_is_nan {'
    unit_control nan-two-signaling-test nan::tests::of_two_binary32_nans_a_signaling_one_comes_first_then_the_first_argument src/nan.rs 'bits & !(1 << 31) > INFINITY32 && bits & QUIET32 == 0' 'bits & !(1 << 31) > INFINITY32 && bits & QUIET32 != 0'
    unit_control nan32-default-negative nan::tests::the_binary32_default_nan_is_positive_quiet_with_zero_payload src/nan.rs 'f32::from_bits(0x7fc0_0000);' 'f32::from_bits(0xffc0_0000);'
}
