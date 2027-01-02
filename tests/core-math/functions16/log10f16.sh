# The controls of log10f16, sourced by check.sh (see tests/core-math/functions16/expf16.sh).
controls_log10f16() {
    control16 log10f16-exponent-entry modes16::log10f16::nearest_matches_core_math src/log10f16/tables.rs '0xc086dc87,' '0xc096dc87,'
    control16 log10f16-fraction-entry modes16::log10f16::nearest_matches_core_math src/log10f16/tables.rs '0x39de4012,' '0x3a5e4012,'
    control16 log10f16-subnormal-entry modes16::log10f16::nearest_matches_core_math src/log10f16/tables.rs '0xc0d7ec54,' '0xc0c7ec54,'
    control16 log10f16-exponent-index modes16::log10f16::nearest_matches_core_math src/log10f16/mod.rs 'let i1 = usize::from(u >> 10);' 'let i1 = usize::from((u >> 10) ^ 1);'
    control16 log10f16-fraction-index modes16::log10f16::nearest_matches_core_math src/log10f16/mod.rs 'let i2 = usize::from(u & 0x3ff);' 'let i2 = usize::from(u & 0x3fe);'
    control16 log10f16-wrong-function modes16::log10f16::nearest_matches_core_math tests/support/functions16.rs 'log10f16: One(log10f16_with), One(log10f16_status);' 'log10f16: One(expf16_with), One(expf16_status);'
    control16 log10f16-wrong-plain-function plain16::log10f16 tests/oracle16/main.rs 'crate::Port16::$mc(core_math_rs::$name)' 'crate::Port16::One(core_math_rs::expf16)'
    # The subnormal arguments have a table of their own, and +0 is its first entry.
    control16 log10f16-subnormal-table-skipped modes16::log10f16::nearest_matches_core_math src/log10f16/mod.rs '    if i1 == 0 {' '    if i1 == 0 && i2 == 0 {'
    # The conversion to binary16 in the mode, and the float sum before it in the mode.
    control16 log10f16-conversion-plain modes16::log10f16::downward_matches_core_math src/log10f16/mod.rs 'to_f16::<R>(add32::<R>(t1, t2))' 'to_f16::<Nearest>(add32::<R>(t1, t2))'
    control16 log10f16-subnormal-conversion-plain modes16::log10f16::upward_matches_core_math src/log10f16/mod.rs 'return to_f16::<R>(f32::from_bits(T3[i2]));' 'return to_f16::<Nearest>(f32::from_bits(T3[i2]));'
    unit_control log10f16-sum-plain log10f16::tests::the_float_sum_and_the_conversion_are_each_rounded_in_the_mode src/log10f16/mod.rs 'to_f16::<R>(add32::<R>(t1, t2))' 'to_f16::<R>(t1 + t2)'
    # The special arguments: the NaN rule, and the signs and infinities.
    control16 log10f16-nan-argument modes16::log10f16::nearest_matches_core_math src/log10f16/mod.rs 'return f16::from_bits(quieted16(u));' 'return f16::from_bits(0x7e00);' 'NAN BITS'
    control16 log10f16-negative-nan-default modes16::log10f16::nearest_matches_core_math src/log10f16/mod.rs '    f16::from_bits(DEFAULT_NAN16)' '    f16::from_bits(DEFAULT_NAN16 | 0x8000)' 'NAN BITS'
    control16 log10f16-negative-zero-sign modes16::log10f16::nearest_matches_core_math src/log10f16/mod.rs 'return f16::from_bits(MINUS_INFINITY);' 'return f16::from_bits(0x7c00);'
    control16 log10f16-negative-nan-as-number modes16::log10f16::nearest_matches_core_math src/log10f16/mod.rs 'if u & 0x7fff > 0x7c00 || u == 0x7c00 {' 'if u & 0x7fff > 0x7c00 && u >> 15 == 0 || u == 0x7c00 {' 'NAN BITS'
    unit_control log10f16-unit-negative-nan-sign log10f16::status::tests::the_zeros_the_infinities_and_the_nans_follow_the_rule src/log10f16/mod.rs '    f16::from_bits(DEFAULT_NAN16)' '    f16::from_bits(DEFAULT_NAN16 | 0x8000)'
    # The exception flags of log10f16 (src/log10f16/status.rs).
    control16 log10f16-status-divide-by-zero-dropped mpfr16::log10f16::nearest_is_correctly_rounded src/log10f16/status.rs 'return Status::DIVIDE_BY_ZERO;' 'return Status::NONE;' 'differ from MPFR'
    control16 log10f16-status-normal-power-inexact exception_status16::log10f16::upward_matches_core_math src/log10f16/status.rs ' | 0x4900 |' ' |'
    control16 log10f16-status-negative-valid exception_status16::log10f16::downward_matches_core_math src/log10f16/status.rs '    if ix >> 15 != 0 {' '    if ix >> 15 != 0 && aix > 0x0400 {'
    control16 log10f16-status-invalid-dropped exception_status16::log10f16::toward_zero_matches_core_math src/log10f16/status.rs 'if ix & (1 << 9) == 0 {' 'if ix & (1 << 9) == 2 {'
    control16 log10f16-status-wrong-result exception_status16::log10f16::upward_matches_core_math src/log10f16/status.rs '(log10f16_with::<R>(x), flags(x.to_bits()))' '(log10f16_with::<crate::Nearest>(x), flags(x.to_bits()))'
    control16 log10f16-status-extra-exact mpfr16::log10f16::downward_is_correctly_rounded src/log10f16/status.rs ' | 0x70e2' ' | 0x70e2 | 0x70e3' 'differ from MPFR'
    control16 log10f16-status-subnormal-exact mpfr16::log10f16::toward_zero_is_correctly_rounded src/log10f16/status.rs '_ => Status::INEXACT,' '1..=0x03ff => Status::NONE, _ => Status::INEXACT,' 'differ from MPFR'
    control16 log10f16-status-table-port tables16::log10f16::matches_the_table_in_toward_zero_mode tests/support/binary16/log10f16_status.txt 'minus-one            0xbc00  I   I   I   I' 'minus-one            0xbc00  I   I   I   X' 'table entries differ from IEEE 754' status_tables16
    control16 log10f16-status-table-c exception_status16::log10f16::core_math_c_raises_the_flags_of_ieee_754_on_the_table tests/support/binary16/log10f16_status.txt 'ten                  0x4900  -   -   -   -' 'ten                  0x4900  -   -   X   -' 'table entries differ from IEEE 754'
}
