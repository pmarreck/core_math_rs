# The controls of sinf16, sourced by check.sh (see tests/core-math/functions16/expf16.sh).
controls_sinf16() {
    control16 sinf16-sine-of-high-part modes16::sinf16::nearest_matches_core_math src/sinf16/tables.rs '0x3f14a2ef,' '0x3f1ca2ef,'
    control16 sinf16-sine-of-low-part modes16::sinf16::nearest_matches_core_math src/sinf16/tables_s2.rs '0x3987ffff,' '0x398fffff,'
    control16 sinf16-cosine-of-high-part-index modes16::sinf16::nearest_matches_core_math src/sinf16/mod.rs 'f32::from_bits(C1[i1]),' 'f32::from_bits(C1[i1 ^ 64]),'
    control16 sinf16-cosine-of-low-part-index modes16::sinf16::nearest_matches_core_math src/sinf16/mod.rs 'f32::from_bits(C2[i2]),' 'f32::from_bits(C2[i2 ^ 64]),'
    control16 sinf16-high-index modes16::sinf16::nearest_matches_core_math src/sinf16/mod.rs 'let i1 = usize::from(u >> 5);' 'let i1 = usize::from((u >> 5) ^ 1);'
    control16 sinf16-low-index modes16::sinf16::nearest_matches_core_math src/sinf16/mod.rs 'let i2 = usize::from(((u >> 10) << 5) | (u & 0x1f));' 'let i2 = usize::from(((u >> 10) << 5) | (u & 0x1e));'
    control16 sinf16-wrong-function modes16::sinf16::nearest_matches_core_math tests/support/functions16.rs 'sinf16: One(sinf16_with), One(sinf16_status);' 'sinf16: One(expf16_with), One(expf16_status);'
    control16 sinf16-wrong-plain-function plain16::sinf16 tests/oracle16/main.rs 'crate::Port16::$mc(core_math_rs::$name)' 'crate::Port16::One(core_math_rs::expf16)'
    # The two exceptional arguments of the C: each constant, each sign, and the test for them.
    control16 sinf16-exceptional-first-value modes16::sinf16::nearest_matches_core_math src/sinf16/mod.rs 'const FIRST: u32 = 0x38fc_de81;' 'const FIRST: u32 = 0x3904_de81;'
    control16 sinf16-exceptional-second-value modes16::sinf16::nearest_matches_core_math src/sinf16/mod.rs 'const SECOND: u32 = 0x38bd_a6e1;' 'const SECOND: u32 = 0x38c5_a6e1;'
    control16 sinf16-exceptional-first-sign modes16::sinf16::nearest_matches_core_math src/sinf16/mod.rs '(FIRST, negative)' '(FIRST, !negative)'
    control16 sinf16-exceptional-second-sign modes16::sinf16::nearest_matches_core_math src/sinf16/mod.rs '(SECOND, !negative)' '(SECOND, negative)'
    control16 sinf16-exceptional-skipped modes16::sinf16::upward_matches_core_math src/sinf16/mod.rs 'if m == 0x658c || m == 0x6429 {' 'if m == 0x658d || m == 0x6429 {'
    control16 sinf16-exceptional-conversion-plain modes16::sinf16::upward_matches_core_math src/sinf16/mod.rs 'to_f16::<R>(f32::from_bits(magnitude | (u32::from(flip) << 31)))' 'to_f16::<Nearest>(f32::from_bits(magnitude | (u32::from(flip) << 31)))'
    # The float operations and the conversion, in the mode.
    control16 sinf16-conversion-plain modes16::sinf16::upward_matches_core_math src/sinf16/mod.rs 'to_f16::<R>(fma32::<R>(s1, c2, mul32::<R>(c1, s2)))' 'to_f16::<Nearest>(fma32::<R>(s1, c2, mul32::<R>(c1, s2)))'
    control16 sinf16-fma-unfused modes16::sinf16::downward_matches_core_math src/sinf16/mod.rs 'to_f16::<R>(fma32::<R>(s1, c2, mul32::<R>(c1, s2)))' 'to_f16::<R>(mul32::<R>(s1, c2) + mul32::<R>(c1, s2))'
    unit_control sinf16-unit-fma-unfused sinf16::tests::the_product_the_fused_sum_and_the_conversion_are_each_rounded_in_the_mode src/sinf16/mod.rs 'to_f16::<R>(fma32::<R>(s1, c2, mul32::<R>(c1, s2)))' 'to_f16::<R>(mul32::<R>(s1, c2) + mul32::<R>(c1, s2))'
    unit_control sinf16-unit-product-plain sinf16::tests::the_product_the_fused_sum_and_the_conversion_are_each_rounded_in_the_mode src/sinf16/mod.rs 'to_f16::<R>(fma32::<R>(s1, c2, mul32::<R>(c1, s2)))' 'to_f16::<R>(fma32::<R>(s1, c2, c1 * s2))'
    control16 rounding-to-f16-toward-zero-wrong-sign modes16::sinf16::toward_zero_matches_core_math src/rounding/half.rs 'RoundingMode::TowardZero => d < 0.0 && m < d,' 'RoundingMode::TowardZero => d < 0.0 && m > d,'
    # The NaN rule and the infinities.
    control16 sinf16-nan-argument modes16::sinf16::nearest_matches_core_math src/sinf16/mod.rs 'quieted16(u)' '0x7e00' 'NAN BITS'
    control16 sinf16-infinity-valid modes16::sinf16::nearest_matches_core_math src/sinf16/mod.rs '            DEFAULT_NAN16' '            0x7c00'
    control16 sinf16-infinity-sign modes16::sinf16::nearest_matches_core_math src/sinf16/mod.rs '            DEFAULT_NAN16' '            DEFAULT_NAN16 | (u & 0x8000)' 'NAN BITS'
    # The exception flags of sinf16 (src/sinf16/status.rs).
    control16 sinf16-status-inexact-zero exception_status16::sinf16::nearest_matches_core_math src/sinf16/status.rs '    if aix == 0 {' '    if aix == 1 {'
    control16 sinf16-status-infinity-valid mpfr16::sinf16::upward_is_correctly_rounded src/sinf16/status.rs '    if aix == 0x7c00 {' '    if aix == 0x7c01 {' 'differ from MPFR'
    control16 sinf16-status-underflow-threshold exception_status16::sinf16::downward_matches_core_math src/sinf16/status.rs 'if result & 0x7fff < 0x0400 {' 'if result & 0x7fff < 0x0401 {'
    control16 sinf16-status-underflow-dropped exception_status16::sinf16::toward_zero_matches_core_math src/sinf16/status.rs 'status |= Status::UNDERFLOW;' 'status |= Status::NONE;'
    control16 sinf16-status-invalid-dropped exception_status16::sinf16::nearest_matches_core_math src/sinf16/status.rs 'if ix & (1 << 9) == 0 {' 'if ix & (1 << 9) == 2 {'
    control16 sinf16-status-wrong-result exception_status16::sinf16::upward_matches_core_math src/sinf16/status.rs 'let result = sinf16_with::<R>(x);' 'let result = sinf16_with::<crate::Nearest>(x);'
    unit_control sinf16-unit-least-normal-flags sinf16::status::tests::the_flags_are_the_ones_ieee_754_requires src/sinf16/status.rs 'if result & 0x7fff < 0x0400 {' 'if result & 0x7fff < 0x0401 {'
    control16 sinf16-status-mpfr-underflow mpfr16::sinf16::upward_is_correctly_rounded src/sinf16/status.rs 'if result & 0x7fff < 0x0400 {' 'if result & 0x7fff < 0x0401 {' 'differ from MPFR'
    control16 sinf16-status-table-port tables16::sinf16::matches_the_table_in_downward_mode tests/support/binary16/sinf16_status.txt 'least-normal         0x0400  X   X   UX  UX' 'least-normal         0x0400  X   X   X   UX' 'table entries differ from IEEE 754' status_tables16
    control16 sinf16-status-table-c exception_status16::sinf16::core_math_c_raises_the_flags_of_ieee_754_on_the_table tests/support/binary16/sinf16_status.txt 'minus-least-normal   0x8400  X   UX  X   UX' 'minus-least-normal   0x8400  X   X   X   UX' 'table entries differ from IEEE 754'
}
