# The controls of expf16, sourced by check.sh (see tests/core-math/lib.sh for `control` and
# `unit_control`, and tests/core-math/controls16.sh for `control16`): each makes expf16 wrong in one
# way and requires the tests to fail. A binary16 function has only 65,536 inputs and the oracle
# compares every one of them, so a table entry changed by 2^-4 of its value (bit 19 of the float)
# is found wherever the entry is used.
controls_expf16() {
    control16 expf16-t1-entry modes16::expf16::nearest_matches_core_math src/expf16/tables.rs '0x3f657a17,' '0x3f6d7a17,'
    control16 expf16-t2-entry modes16::expf16::nearest_matches_core_math src/expf16/tables_t2.rs '0x3f804010, 0x3f804814,' '0x3f804010, 0x3f884814,'
    control16 expf16-high-index modes16::expf16::nearest_matches_core_math src/expf16/mod.rs 'let i1 = usize::from(u >> 5);' 'let i1 = usize::from((u >> 5) ^ 1);'
    control16 expf16-low-index modes16::expf16::nearest_matches_core_math src/expf16/mod.rs 'let i2 = usize::from(((u >> 10) << 5) | (u & 0x1f));' 'let i2 = usize::from(((u >> 10) << 5) | (u & 0x1e));'
    # Only expf16 exists in this layer. Point each harness at the identity function.
    control16 expf16-wrong-function modes16::expf16::nearest_matches_core_math tests/oracle16/main.rs 'crate::Port16::$mc($(core_math_rs::$mf::<R>),+)' 'crate::Port16::One(core::convert::identity)'
    control16 expf16-wrong-plain-function plain16::expf16 tests/oracle16/main.rs 'crate::Port16::$mc(core_math_rs::$name)' 'crate::Port16::One(core::convert::identity)'
    # The conversion to binary16 in the mode, and the float product before it in the mode.
    control16 expf16-conversion-plain modes16::expf16::upward_matches_core_math src/expf16/mod.rs 'to_f16::<R>(mul32::<R>(t1, t2))' 'to_f16::<Nearest>(mul32::<R>(t1, t2))'
    control16 rounding-to-f16-upward-wrong-way modes16::expf16::upward_matches_core_math src/rounding/half.rs 'RoundingMode::Upward => m < d,' 'RoundingMode::Upward => m > d,'
    control16 rounding-to-f16-toward-zero-away modes16::expf16::toward_zero_matches_core_math src/rounding/half.rs 'RoundingMode::TowardZero => d > 0.0 && m > d,' 'RoundingMode::TowardZero => d > 0.0 && m < d,'
    control16 rounding-to-f16-downward-step-dropped modes16::expf16::downward_matches_core_math src/rounding/half.rs '        f16::from_bits(next_down16(n.to_bits()))' '        n'
    unit_control expf16-product-plain expf16::tests::the_float_product_and_the_conversion_are_each_rounded_in_the_mode src/expf16/mod.rs 'to_f16::<R>(mul32::<R>(t1, t2))' 'to_f16::<R>(t1 * t2)'
    # The NaN rule: a NaN argument returned as the default NaN instead of quieted.
    control16 expf16-nan-argument modes16::expf16::nearest_matches_core_math src/expf16/mod.rs 'return f16::from_bits(quieted16(u));' 'return f16::from_bits(0x7e00);' 'NAN BITS'
    control16 expf16-nan-argument-sign modes16::expf16::nearest_matches_core_math src/expf16/mod.rs 'return f16::from_bits(quieted16(u));' 'return f16::from_bits(quieted16(u) & 0x7fff);' 'NAN BITS'
    # The exception flags of expf16 (src/expf16/status.rs): each decision made wrong in one mode must be
    # caught by the comparison with the flags the C raises under fesetround of that mode, and with MPFR's.
    unit_control expf16-unit-flags-underflow expf16::status::tests::the_flags_are_the_ones_ieee_754_requires src/expf16/status.rs 'status |= Status::UNDERFLOW;' 'status |= Status::NONE;'
    control16 expf16-status-inexact-tiny exception_status16::expf16::nearest_matches_core_math src/expf16/status.rs '    if aix == 0x7c00 || aix == 0 {' '    if aix == 0x7c00 || aix <= 0x0400 {'
    control16 expf16-status-underflow-threshold exception_status16::expf16::upward_matches_core_math src/expf16/status.rs 'if result & 0x7fff < 0x0400 {' 'if result & 0x7fff < 0x0200 {'
    control16 expf16-status-underflow-zero-result exception_status16::expf16::toward_zero_matches_core_math src/expf16/status.rs 'if result & 0x7fff < 0x0400 {' 'if (1..0x0400).contains(&(result & 0x7fff)) {'
    control16 expf16-status-overflow-threshold exception_status16::expf16::downward_matches_core_math src/expf16/status.rs 'if ix > OVERFLOW_FROM && ix >> 15 == 0 {' 'if ix > OVERFLOW_FROM + 1 && ix >> 15 == 0 {'
    control16 expf16-status-overflow-below-threshold exception_status16::expf16::nearest_matches_core_math src/expf16/status.rs 'if ix > OVERFLOW_FROM && ix >> 15 == 0 {' 'if ix >= OVERFLOW_FROM && ix >> 15 == 0 {'
    control16 expf16-status-invalid-dropped exception_status16::expf16::nearest_matches_core_math src/expf16/status.rs 'if ix & (1 << 9) == 0 {' 'if ix & (1 << 9) == 2 {'
    control16 expf16-status-wrong-result exception_status16::expf16::upward_matches_core_math src/expf16/status.rs 'let result = expf16_with::<R>(x);' 'let result = expf16_with::<crate::Nearest>(x);'
    control16 expf16-status-mpfr-overflow mpfr16::expf16::nearest_is_correctly_rounded src/expf16/status.rs 'if ix > OVERFLOW_FROM && ix >> 15 == 0 {' 'if ix > OVERFLOW_FROM + 1 && ix >> 15 == 0 {' 'differ from MPFR'
    # The table of flags written from IEEE 754 (tests/support/binary16/expf16_status.txt), wrong in one row: both
    # the port's test and the C's comparison with the table must fail.
    control16 expf16-status-table-port tables16::expf16::matches_the_table_in_upward_mode tests/support/binary16/expf16_status.txt 'twelve               0x4a00  OX  OX  OX  OX' 'twelve               0x4a00  OX  X   OX  OX' 'table entries differ from IEEE 754' status_tables16
    control16 expf16-status-table-c exception_status16::expf16::core_math_c_raises_the_flags_of_ieee_754_on_the_table tests/support/binary16/expf16_status.txt 'signaling-nan        0x7c01  I   I   I   I' 'signaling-nan        0x7c01  I   I   -   I' 'table entries differ from IEEE 754'
}
