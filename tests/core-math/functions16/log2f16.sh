# The controls of log2f16, sourced by check.sh (see tests/core-math/functions16/expf16.sh).
controls_log2f16() {
    control16 log2f16-exponent-entry modes16::log2f16::nearest_matches_core_math src/log2f16/tables.rs '0xc1600000,' '0xc1680000,'
    control16 log2f16-fraction-entry modes16::log2f16::nearest_matches_core_math src/log2f16/tables.rs '0x3ab8932a,' '0x3b38932a,'
    control16 log2f16-subnormal-entry modes16::log2f16::nearest_matches_core_math src/log2f16/tables.rs '0xc1b351ff,' '0xc1a351ff,'
    control16 log2f16-exponent-index modes16::log2f16::nearest_matches_core_math src/log2f16/mod.rs 'let i1 = usize::from(u >> 10);' 'let i1 = usize::from((u >> 10) ^ 1);'
    control16 log2f16-fraction-index modes16::log2f16::nearest_matches_core_math src/log2f16/mod.rs 'let i2 = usize::from(u & 0x3ff);' 'let i2 = usize::from(u & 0x3fe);'
    control16 log2f16-wrong-function modes16::log2f16::nearest_matches_core_math tests/support/functions16.rs 'log2f16: One(log2f16_with), One(log2f16_status);' 'log2f16: One(expf16_with), One(expf16_status);'
    control16 log2f16-wrong-plain-function plain16::log2f16 tests/oracle16/main.rs 'crate::Port16::$mc(core_math_rs::$name)' 'crate::Port16::One(core_math_rs::expf16)'
    # The subnormal arguments have a table of their own, and +0 is its first entry.
    control16 log2f16-subnormal-table-skipped modes16::log2f16::nearest_matches_core_math src/log2f16/mod.rs '    if i1 == 0 {' '    if i1 == 0 && i2 == 0 {'
    # The conversion to binary16 in the mode, and the float sum before it in the mode.
    control16 log2f16-conversion-plain modes16::log2f16::downward_matches_core_math src/log2f16/mod.rs 'to_f16::<R>(add32::<R>(t1, t2))' 'to_f16::<Nearest>(add32::<R>(t1, t2))'
    control16 log2f16-subnormal-conversion-plain modes16::log2f16::upward_matches_core_math src/log2f16/mod.rs 'return to_f16::<R>(f32::from_bits(T3[i2]));' 'return to_f16::<Nearest>(f32::from_bits(T3[i2]));'
    unit_control log2f16-sum-plain log2f16::tests::the_float_sum_and_the_conversion_are_each_rounded_in_the_mode src/log2f16/mod.rs 'to_f16::<R>(add32::<R>(t1, t2))' 'to_f16::<R>(t1 + t2)'
    # The special arguments: the NaN rule, and the signs and infinities.
    control16 log2f16-nan-argument modes16::log2f16::nearest_matches_core_math src/log2f16/mod.rs 'return f16::from_bits(quieted16(u));' 'return f16::from_bits(0x7e00);' 'NAN BITS'
    control16 log2f16-negative-nan-default modes16::log2f16::nearest_matches_core_math src/log2f16/mod.rs '    f16::from_bits(DEFAULT_NAN16)' '    f16::from_bits(DEFAULT_NAN16 | 0x8000)' 'NAN BITS'
    control16 log2f16-negative-zero-sign modes16::log2f16::nearest_matches_core_math src/log2f16/mod.rs 'return f16::from_bits(MINUS_INFINITY);' 'return f16::from_bits(0x7c00);'
    control16 log2f16-negative-nan-as-number modes16::log2f16::nearest_matches_core_math src/log2f16/mod.rs 'if u & 0x7fff > 0x7c00 || u == 0x7c00 {' 'if u & 0x7fff > 0x7c00 && u >> 15 == 0 || u == 0x7c00 {' 'NAN BITS'
    unit_control log2f16-unit-negative-nan-sign log2f16::status::tests::the_zeros_the_infinities_and_the_nans_follow_the_rule src/log2f16/mod.rs '    f16::from_bits(DEFAULT_NAN16)' '    f16::from_bits(DEFAULT_NAN16 | 0x8000)'
    # The exception flags of log2f16 (src/log2f16/status.rs).
    control16 log2f16-status-divide-by-zero-dropped mpfr16::log2f16::nearest_is_correctly_rounded src/log2f16/status.rs 'return Status::DIVIDE_BY_ZERO;' 'return Status::NONE;' 'differ from MPFR'
    control16 log2f16-status-normal-power-inexact exception_status16::log2f16::upward_matches_core_math src/log2f16/status.rs 'ix & 0x03ff == 0' 'ix == 0x7c00 || ix == 0x3c00'
    control16 log2f16-status-negative-valid exception_status16::log2f16::downward_matches_core_math src/log2f16/status.rs '    if ix >> 15 != 0 {' '    if ix >> 15 != 0 && aix > 0x0400 {'
    control16 log2f16-status-invalid-dropped exception_status16::log2f16::toward_zero_matches_core_math src/log2f16/status.rs 'if ix & (1 << 9) == 0 {' 'if ix & (1 << 9) == 2 {'
    control16 log2f16-status-wrong-result exception_status16::log2f16::upward_matches_core_math src/log2f16/status.rs '(log2f16_with::<R>(x), flags(x.to_bits()))' '(log2f16_with::<crate::Nearest>(x), flags(x.to_bits()))'
    control16 log2f16-status-subnormal-power-inexact mpfr16::log2f16::downward_is_correctly_rounded src/log2f16/status.rs 'ix.is_power_of_two()' 'false' 'differ from MPFR'
    control16 log2f16-status-subnormal-all-exact mpfr16::log2f16::toward_zero_is_correctly_rounded src/log2f16/status.rs 'ix.is_power_of_two()' 'true' 'differ from MPFR'
    control16 log2f16-status-table-port tables16::log2f16::matches_the_table_in_toward_zero_mode tests/support/binary16/log2f16_status.txt 'minus-one            0xbc00  I   I   I   I' 'minus-one            0xbc00  I   I   I   X' 'table entries differ from IEEE 754' status_tables16
    control16 log2f16-status-table-c exception_status16::log2f16::core_math_c_raises_the_flags_of_ieee_754_on_the_table tests/support/binary16/log2f16_status.txt 'two                  0x4000  -   -   -   -' 'two                  0x4000  -   -   X   -' 'table entries differ from IEEE 754'
}
