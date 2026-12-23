# The controls of tan, sourced by check.sh (see tests/core-math/lib.sh for `control` and
# `unit_control`): each makes tan wrong in one way and requires the tests to fail.
controls_tan() {
    control tan-table-ulp tan_matches_core_math src/tan/tables_sc_2.rs 'b(0x3fcdf5164301377a)' 'b(0x3fcdf5164301377b)'
    control tan-sin-table-ulp tan_matches_core_math src/tan/tables_s.rs 'd(0x8402702f5b30f2a9, 0xcb07b25a7b0372a7, -1, 0)' 'd(0x8402702f5b30f2aa, 0xcb07b25a7b0372a7, -1, 0)'
    control tan-cos-table-ulp tan_matches_core_math src/tan/tables_c.rs 'd(0xf7241712d4edde49, 0xf99107e50d631330, 0, 0)' 'd(0xf7241712d4edde4a, 0xf99107e50d631330, 0, 0)'
    control tan-reduction-table-ulp tan_matches_core_math src/tan/tables.rs '0x6dc91b8e909374b8' '0x6dc91b8e909374b9'
    control tan-inverse-table-ulp tan_matches_core_math src/tan/dint_tables.rs '0xfd08e5500fd08e56' '0xed08e5500fd08e56'
    control tan-psfast-ulp tan_matches_core_math src/tan/tables.rs 'b(0x401921fb54442d18)' 'b(0x401921fb54442d19)'
    control tan-pcfast-ulp tan_matches_core_math src/tan/tables.rs 'b(0x3ff0000000000000)' 'b(0x3ff0000000000001)'
    control tan-accurate-ps-ulp tan_matches_core_math src/tan/tables.rs 'd(0xc90fdaa22168c234, 0xc4c6628b80dc1cd1, 3, 0)' 'd(0xc90fdaa22168c235, 0xc4c6628b80dc1cd1, 3, 0)'
    control tan-accurate-pc-ulp tan_matches_core_math src/tan/tables.rs 'd(0x9de9e64df22ef2d2, 0x56e26cd9808c1949, 5, 1)' 'd(0x9de9e64df22ef2d3, 0x56e26cd9808c1949, 5, 1)'
    control tan-exception-ulp tan_matches_core_math src/tan/accurate.rs 'b(0x3e9e000000000151), // 0x1.e000000000151p-22' 'b(0x3e9e000000000152), // 0x1.e000000000151p-22'
    control tan-split-fma tan_matches_core_math src/tan/mod.rs '(hi, fma(a, b, -hi))' '(hi, a * b - hi)'
    control tan-split-fma-div tan_matches_core_math src/tan/mod.rs 'let eh = fma(ah, -h, bh);' 'let eh = ah * -h + bh;'
    # A unit test of the table of exceptions, which the fast path reaches only on their few arguments.
    unit_control tan-exception-unit-ulp tan::accurate::tests::exceptions_are_rounded_correctly src/tan/accurate.rs 'b(0x3eae000000000546), // 0x1.e000000000546p-21' 'b(0x3eae000000000547), // 0x1.e000000000546p-21'
    # The NaN rule (src/nan.rs): tan(-inf) as its argument with the quiet bit set (the port's earlier NaN,
    # negative), not the default NaN of an invalid operation; a NaN argument returned as the default NaN
    # (the C's payload-dropping result), in the plain function and in the directed modes.
    control tan-infinity-nan-signed tan_matches_core_math src/tan/mod.rs 'return DEFAULT_NAN; // `x - x` of the C: the invalid exception is dropped' 'return f64::from_bits(x.to_bits() | (1 << 51)); // `x - x` of the C: the invalid exception is dropped' 'NAN BITS'
    control tan-nan-payload-dropped tan_matches_core_math src/tan/mod.rs 'return quieted(x); // NaN' 'return DEFAULT_NAN; // NaN' 'NAN BITS'
    control tan-nan-payload-dropped-directed modes::tan::downward_matches_core_math src/tan/modes.rs 'return quieted(x);' 'return DEFAULT_NAN;' 'NAN BITS'
    control tan-infinity-not-nan modes::tan::upward_matches_core_math src/tan/modes.rs 'return DEFAULT_NAN;' 'return x;'
    # The directed modes share the fast path with the plain function, so the mutations of its division
    # are also caught in a directed mode: the fused multiply-add of the quotient's remainder split.
    control tan-split-fma-div-upward modes::tan::upward_matches_core_math src/tan/mod.rs 'let eh = fma(ah, -h, bh);' 'let eh = ah * -h + bh;'
    control tan-split-fma-div-toward-zero modes::tan::toward_zero_matches_core_math src/tan/mod.rs 'let eh = fma(ah, -h, bh);' 'let eh = ah * -h + bh;'
    # The rounding modes of tan (src/tan/modes.rs): each decision made wrong in one directed mode must be
    # caught by tan_with in that mode against the C run under fesetround. The decision is the one sin and
    # cos have (src/rounding/decide.rs): the step from the nearest double toward the side of the error, in
    # each mode.
    control tan-upward-wrong-side modes::tan::upward_matches_core_math src/rounding/decide.rs 'RoundingMode::Upward => i64::from(e_positive) * sign,' 'RoundingMode::Upward => i64::from(!e_positive) * sign,'
    control tan-downward-wrong-side modes::tan::downward_matches_core_math src/rounding/decide.rs 'RoundingMode::Downward => i64::from(!e_positive) * -sign,' 'RoundingMode::Downward => i64::from(e_positive) * -sign,'
    control tan-toward-zero-wrong-side modes::tan::toward_zero_matches_core_math src/rounding/decide.rs 'RoundingMode::TowardZero => -i64::from(s_positive != e_positive),' 'RoundingMode::TowardZero => -i64::from(s_positive == e_positive),'
    # The fast rounding test is the shared round_pair_scaled (src/rounding/scaled.rs): the direction of its
    # half gap in a directed mode and toward zero's sign.
    control tan-scaled-downward-wrong-way modes::tan::downward_matches_core_math src/rounding/scaled.rs 'RoundingMode::Downward => f64::from_bits(half_gap | SIGN),' 'RoundingMode::Downward => f64::from_bits(half_gap),'
    control tan-scaled-toward-zero-wrong-sign modes::tan::toward_zero_matches_core_math src/rounding/scaled.rs '_ => f64::from_bits(half_gap | (!bits & SIGN)),' '_ => f64::from_bits(half_gap | SIGN),'
    # A fast path that decides within err of a double (the accurate path's cases), and one that is given
    # the signed bound (negative for a negative quotient), which every decision then passes.
    control tan-decide-threshold modes::tan::downward_matches_core_math src/rounding/decide.rs 'let decides = e.abs() > eps && s.is_finite();' 'let decides = e.abs() > 0.0 && s.is_finite();'
    control tan-err-ignored modes::tan::upward_matches_core_math src/tan/modes.rs 'decide::<R>(h, l, err.abs())' 'decide::<R>(h, l, 0.0)'
    control tan-err-signed modes::tan::downward_matches_core_math src/tan/modes.rs 'decide::<R>(h, l, err.abs())' 'decide::<R>(h, l, err)'
    # The accurate path's last operations (src/tan/dint.rs `dint_tod`): the sum of the 53 upper bits and
    # the round and sticky bits as a plain sum (nearest, whatever the mode). The final product by a power of
    # two rounds only for a subnormal result, which tan never has, so it has no control.
    control tan-accurate-plain-sum-upward modes::tan::upward_matches_core_math src/tan/dint.rs 'round_sum::<R>(f64::from_bits(r), rd)' 'f64::from_bits(r) + rd'
    control tan-accurate-plain-sum-downward modes::tan::downward_matches_core_math src/tan/dint.rs 'round_sum::<R>(f64::from_bits(r), rd)' 'f64::from_bits(r) + rd'
    control tan-accurate-plain-sum-toward-zero modes::tan::toward_zero_matches_core_math src/tan/dint.rs 'round_sum::<R>(f64::from_bits(r), rd)' 'f64::from_bits(r) + rd'
    unit_control tan-unit-dint-tod-upward tan::dint::tests::dint_tod_rounds_upward_as_the_integers_do src/tan/dint.rs 'round_sum::<R>(f64::from_bits(r), rd)' 'f64::from_bits(r) + rd'
    unit_control tan-unit-dint-tod-toward-zero tan::dint::tests::dint_tod_rounds_toward_zero_as_the_integers_do src/tan/dint.rs 'round_sum::<R>(f64::from_bits(r), rd)' 'f64::from_bits(r) + rd'
    # The table of exceptions (src/tan/accurate.rs): its sums round in the mode, for each sign of the
    # argument, and the second row's tiny addend with its sign flipped. The table's result equals the
    # accurate path's own for both arguments (the unit test passes with the table never consulted), so
    # there is no control for its consultation.
    unit_control tan-exceptions-plain-sum tan::modes::tests::the_exceptions_are_rounded_in_each_mode src/tan/accurate.rs 'round_sum::<R>(e[1], e[2])' 'e[1] + e[2]'
    unit_control tan-exceptions-plain-sum-negative tan::modes::tests::the_exceptions_are_rounded_in_each_mode src/tan/accurate.rs 'round_sum::<R>(-e[1], -e[2])' '-e[1] - e[2]'
    unit_control tan-exceptions-wrong-addend-sign tan::modes::tests::the_exceptions_are_rounded_in_each_mode src/tan/accurate.rs 'b(0xb6c658bcedb6e1d4), // -0x1.658bcedb6e1d4p-147' 'b(0x36c658bcedb6e1d4), // -0x1.658bcedb6e1d4p-147'
    control tan-exception-second-ulp-upward modes::tan::upward_matches_core_math src/tan/accurate.rs 'b(0x3eae000000000546), // 0x1.e000000000546p-21' 'b(0x3eae000000000547), // 0x1.e000000000546p-21'
    control tan-exceptions-wrong-addend-sign-upward modes::tan::upward_matches_core_math src/tan/accurate.rs 'b(0xb6c658bcedb6e1d4), // -0x1.658bcedb6e1d4p-147' 'b(0x36c658bcedb6e1d4), // -0x1.658bcedb6e1d4p-147'
    control tan-exceptions-plain-sum-negative-upward modes::tan::upward_matches_core_math src/tan/accurate.rs 'round_sum::<R>(-e[1], -e[2])' '-e[1] - e[2]'
    control tan-exceptions-plain-sum-downward modes::tan::downward_matches_core_math src/tan/accurate.rs 'round_sum::<R>(e[1], e[2])' 'e[1] + e[2]'
    unit_control tan-unit-exceptions-reached tan::modes::tests::each_exception_reaches_the_table_in_the_modes_the_fast_path_cannot_decide_it src/rounding/decide.rs 'let decides = e.abs() > eps && s.is_finite();' 'let decides = e.abs() > 0.0 && s.is_finite();'
    # The unit tests of the directed paths: the shared decision against the integer accurate path, and the
    # closed form of the tiny range.
    unit_control tan-unit-decide-upward tan::modes::tests::the_fast_path_agrees_with_the_accurate_path_upward src/rounding/decide.rs 'RoundingMode::Upward => i64::from(e_positive) * sign,' 'RoundingMode::Upward => i64::from(!e_positive) * sign,'
    unit_control tan-unit-tiny-as-nearest tan::modes::tests::the_tiny_range_upward_is_the_closed_form src/tan/modes.rs 'return round_fma::<R>(x, b(0x3c90000000000000), x);' 'return round_fma::<crate::Nearest>(x, b(0x3c90000000000000), x);'
    # The tiny range (|x| <= 0x1.d12ed0af1a27ep-27, the C's fma(x, 0x1p-54, x) in the mode): rounded in
    # another mode, the addend's sign changed (x moves toward zero instead of away), the range extended to
    # 2^-24 (where tan(x) is more than a gap beyond x), a zero argument that loses its sign.
    control tan-tiny-downward-as-upward modes::tan::downward_matches_core_math src/tan/modes.rs 'return round_fma::<R>(x, b(0x3c90000000000000), x);' 'return round_fma::<Upward>(x, b(0x3c90000000000000), x);'
    control tan-tiny-upward-as-downward modes::tan::upward_matches_core_math src/tan/modes.rs 'return round_fma::<R>(x, b(0x3c90000000000000), x);' 'return round_fma::<Downward>(x, b(0x3c90000000000000), x);'
    control tan-tiny-toward-zero-as-upward modes::tan::toward_zero_matches_core_math src/tan/modes.rs 'return round_fma::<R>(x, b(0x3c90000000000000), x);' 'return round_fma::<Upward>(x, b(0x3c90000000000000), x);'
    control tan-tiny-minus-addend modes::tan::upward_matches_core_math src/tan/modes.rs 'return round_fma::<R>(x, b(0x3c90000000000000), x);' 'return round_fma::<R>(x, b(0xbc90000000000000), x);'
    control tan-tiny-threshold modes::tan::upward_matches_core_math src/tan/modes.rs 'if x.abs() <= b(0x3e4d12ed0af1a27e) {' 'if x.abs() <= b(0x3e70000000000000) {'
    control tan-tiny-zero-sign modes::tan::downward_matches_core_math src/tan/modes.rs 'return x;' 'return 0.0;'
    # The exception flags of tan (src/tan/status.rs): each decision made wrong in one mode must be caught
    # by the comparison with the flags the C raises under fesetround of that mode. Invalid dropped for an
    # infinity and for a signaling NaN, the zero taken as inexact, the subnormal arguments taken as exact,
    # the tiny range taken as exact, underflow dropped, raised for the least normal, dropped for the
    # largest subnormal, an overflow raised for a huge argument, and a result that is not tan_with's.
    control tan-status-infinity-not-invalid exception_status::tan::nearest_matches_core_math src/tan/status.rs 'if aix == 0x7ff0_0000_0000_0000 {' 'if aix == 0x7ff0_0000_0000_0001 {'
    control tan-status-invalid-dropped exception_status::tan::nearest_matches_core_math src/tan/status.rs 'if ix & (1 << 51) == 0 {' 'if ix & (1 << 51) == 2 {'
    control tan-status-zero-inexact exception_status::tan::nearest_matches_core_math src/tan/status.rs 'if aix == 0 {' 'if aix == 1 {'
    control tan-status-inexact-subnormal exception_status::tan::nearest_matches_core_math src/tan/status.rs 'if aix == 0 {' 'if aix < 0x0010_0000_0000_0000 {'
    control tan-status-inexact-tiny exception_status::tan::downward_matches_core_math src/tan/status.rs 'if aix == 0 {' 'if aix < 0x3e4d_12ed_0af1_a27f {'
    control tan-status-underflow-dropped exception_status::tan::upward_matches_core_math src/tan/status.rs 'if aix < LEAST_NORMAL {' 'if false {'
    control tan-status-underflow-least-normal exception_status::tan::downward_matches_core_math src/tan/status.rs 'if aix < LEAST_NORMAL {' 'if aix <= LEAST_NORMAL {'
    control tan-status-underflow-largest-subnormal exception_status::tan::upward_matches_core_math src/tan/status.rs 'if aix < LEAST_NORMAL {' 'if aix < LEAST_NORMAL - 1 {'
    control tan-status-overflow-raised exception_status::tan::toward_zero_matches_core_math src/tan/status.rs 'let mut status = Status::INEXACT;' 'let mut status = if aix > 0x7e00_0000_0000_0000 { Status::INEXACT | Status::OVERFLOW } else { Status::INEXACT };'
    control tan-status-wrong-result exception_status::tan::upward_matches_core_math src/tan/status.rs '(tan_with::<R>(x), flags(x))' '(tan_with::<crate::Nearest>(x), flags(x))'
    # The table of flags written from IEEE 754 (tests/support/tan_status.txt), wrong in one row: both the
    # port's test and the C's comparison with the table must fail.
    control tan-status-table-port tan::matches_the_table_in_downward_mode tests/support/tan_status.txt 'one                  0x3ff0000000000000  X   X   X   X' 'one                  0x3ff0000000000000  X   X   -   X' "table entries differ from IEEE 754" status_tables
    control tan-status-table-c exception_status::tan::core_math_c_raises_the_flags_of_ieee_754_on_the_table tests/support/tan_status.txt 'signaling-nan        0x7ff4000000000000  I   I   I   I' 'signaling-nan        0x7ff4000000000000  I   I   -   I' "table entries differ from IEEE 754"
    control tan-status-table-port-underflow tan::matches_the_table_in_upward_mode tests/support/tan_status.txt 'largest-subnormal    0x000fffffffffffff  UX  UX  UX  UX' 'largest-subnormal    0x000fffffffffffff  UX  X   UX  UX' "table entries differ from IEEE 754" status_tables
}
