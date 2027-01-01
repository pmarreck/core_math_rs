# The controls of logf16, sourced by check.sh (see tests/core-math/functions16/expf16.sh).
controls_logf16() {
    control16 logf16-exponent-entry modes16::logf16::nearest_matches_core_math src/logf16/tables.rs '0xc1051592,' '0xc10d1592,'
    control16 logf16-fraction-entry modes16::logf16::nearest_matches_core_math src/logf16/tables.rs '0x3e6e0de5,' '0x3e660de5,'
    control16 logf16-subnormal-entry modes16::logf16::nearest_matches_core_math src/logf16/tables.rs '0xc14d9f1a,' '0xc1459f1a,'
    control16 logf16-exponent-index modes16::logf16::nearest_matches_core_math src/logf16/mod.rs 'let i1 = usize::from(u >> 10);' 'let i1 = usize::from((u >> 10) ^ 1);'
    control16 logf16-fraction-index modes16::logf16::nearest_matches_core_math src/logf16/mod.rs 'let i2 = usize::from(u & 0x3ff);' 'let i2 = usize::from(u & 0x3fe);'
    control16 logf16-wrong-function modes16::logf16::nearest_matches_core_math tests/support/functions16.rs 'logf16: One(logf16_with), One(logf16_status);' 'logf16: One(expf16_with), One(expf16_status);'
    control16 logf16-wrong-plain-function plain16::logf16 tests/oracle16/main.rs 'crate::Port16::$mc(core_math_rs::$name)' 'crate::Port16::One(core_math_rs::expf16)'
    # The subnormal arguments have a table of their own, and +0 is its first entry.
    control16 logf16-subnormal-table-skipped modes16::logf16::nearest_matches_core_math src/logf16/mod.rs '    if i1 == 0 {' '    if i1 == 0 && i2 == 0 {'
    # The conversion to binary16 in the mode, and the float sum before it in the mode.
    control16 logf16-conversion-plain modes16::logf16::downward_matches_core_math src/logf16/mod.rs 'to_f16::<R>(add32::<R>(t1, t2))' 'to_f16::<Nearest>(add32::<R>(t1, t2))'
    control16 logf16-subnormal-conversion-plain modes16::logf16::upward_matches_core_math src/logf16/mod.rs 'return to_f16::<R>(f32::from_bits(T3[i2]));' 'return to_f16::<Nearest>(f32::from_bits(T3[i2]));'
    control16 rounding-to-f16-downward-wrong-way modes16::logf16::downward_matches_core_math src/rounding/half.rs 'RoundingMode::Downward => m > d,' 'RoundingMode::Downward => m < d,'
    unit_control logf16-sum-plain logf16::tests::the_float_sum_and_the_conversion_are_each_rounded_in_the_mode src/logf16/mod.rs 'to_f16::<R>(add32::<R>(t1, t2))' 'to_f16::<R>(t1 + t2)'
    # The special arguments: the NaN rule, and the signs and infinities.
    control16 logf16-nan-argument modes16::logf16::nearest_matches_core_math src/logf16/mod.rs 'return f16::from_bits(quieted16(u));' 'return f16::from_bits(0x7e00);' 'NAN BITS'
    control16 logf16-negative-nan-default modes16::logf16::nearest_matches_core_math src/logf16/mod.rs '    f16::from_bits(DEFAULT_NAN16)' '    f16::from_bits(DEFAULT_NAN16 | 0x8000)' 'NAN BITS'
    control16 logf16-negative-zero-sign modes16::logf16::nearest_matches_core_math src/logf16/mod.rs 'return f16::from_bits(MINUS_INFINITY);' 'return f16::from_bits(0x7c00);'
    control16 logf16-negative-nan-as-number modes16::logf16::nearest_matches_core_math src/logf16/mod.rs 'if u & 0x7fff > 0x7c00 || u == 0x7c00 {' 'if u & 0x7fff > 0x7c00 && u >> 15 == 0 || u == 0x7c00 {' 'NAN BITS'
    unit_control logf16-unit-negative-nan-sign logf16::status::tests::the_zeros_the_infinities_and_the_nans_follow_the_rule src/logf16/mod.rs '    f16::from_bits(DEFAULT_NAN16)' '    f16::from_bits(DEFAULT_NAN16 | 0x8000)'
    # The exception flags of logf16 (src/logf16/status.rs).
    control16 logf16-status-divide-by-zero-dropped mpfr16::logf16::nearest_is_correctly_rounded src/logf16/status.rs 'return Status::DIVIDE_BY_ZERO;' 'return Status::NONE;' 'differ from MPFR'
    control16 logf16-status-one-inexact exception_status16::logf16::upward_matches_core_math src/logf16/status.rs 'if ix == 0x7c00 || ix == 0x3c00 {' 'if ix == 0x7c00 {'
    control16 logf16-status-negative-valid exception_status16::logf16::downward_matches_core_math src/logf16/status.rs '    if ix >> 15 != 0 {' '    if ix >> 15 != 0 && aix > 0x0400 {'
    control16 logf16-status-invalid-dropped exception_status16::logf16::toward_zero_matches_core_math src/logf16/status.rs 'if ix & (1 << 9) == 0 {' 'if ix & (1 << 9) == 2 {'
    control16 logf16-status-wrong-result exception_status16::logf16::upward_matches_core_math src/logf16/status.rs '(logf16_with::<R>(x), flags(x.to_bits()))' '(logf16_with::<crate::Nearest>(x), flags(x.to_bits()))'
    control16 logf16-status-mpfr-inexact mpfr16::logf16::downward_is_correctly_rounded src/logf16/status.rs 'if ix == 0x7c00 || ix == 0x3c00 {' 'if ix == 0x7c00 {' 'differ from MPFR'
    control16 logf16-status-table-port tables16::logf16::matches_the_table_in_toward_zero_mode tests/support/binary16/logf16_status.txt 'minus-one            0xbc00  I   I   I   I' 'minus-one            0xbc00  I   I   I   X' 'table entries differ from IEEE 754' status_tables16
    control16 logf16-status-table-c exception_status16::logf16::core_math_c_raises_the_flags_of_ieee_754_on_the_table tests/support/binary16/logf16_status.txt 'two                  0x4000  X   X   X   X' 'two                  0x4000  X   X   -   X' 'table entries differ from IEEE 754'
}
