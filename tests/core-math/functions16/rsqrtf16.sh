# Exact-mode products, casts, the three tables, exceptional values and flags.
controls_rsqrtf16() {
    unit_control rsqrtf16-product-nearest rsqrtf16::tests::product_and_cast_each_follow_the_mode src/rsqrtf16/mod.rs 'mul32::<R>(a, b)' 'a * b'
    control16 rsqrtf16-cast-nearest modes16::rsqrtf16::upward_matches_core_math src/rsqrtf16/mod.rs 'to_f16::<R>(mul32::<R>(a, b))' 'to_f16::<Nearest>(mul32::<R>(a, b))'
    control16 rsqrtf16-subnormal-cast modes16::rsqrtf16::downward_matches_core_math src/rsqrtf16/mod.rs 'to_f16::<R>(f32::from_bits(T3[i2]))' 'to_f16::<Nearest>(f32::from_bits(T3[i2]))'
    control16 rsqrtf16-exponent-entry modes16::rsqrtf16::nearest_matches_core_math src/rsqrtf16/tables.rs '0x43000000, 0x42b504f3,' '0x43080000, 0x42b504f3,'
    control16 rsqrtf16-fraction-entry modes16::rsqrtf16::nearest_matches_core_math src/rsqrtf16/tables.rs '0x3f7fe006,' '0x3f77e006,'
    control16 rsqrtf16-subnormal-entry modes16::rsqrtf16::nearest_matches_core_math src/rsqrtf16/tables.rs '0x45800000,' '0x45880000,'
    control16 rsqrtf16-wrong-function modes16::rsqrtf16::nearest_matches_core_math tests/support/functions16.rs 'rsqrtf16: One(rsqrtf16_with), One(rsqrtf16_status);' 'rsqrtf16: One(sqrtf16_with), One(sqrtf16_status);'
    control16 rsqrtf16-wrong-plain-function plain16::rsqrtf16 tests/oracle16/main.rs 'crate::Port16::$mc(core_math_rs::$name)' 'crate::Port16::One(core_math_rs::sqrtf16)'
    control16 rsqrtf16-domain-nan modes16::rsqrtf16::nearest_matches_core_math src/rsqrtf16/mod.rs 'f16::from_bits(DEFAULT_NAN16)' 'f16::from_bits(DEFAULT_NAN16 | 0x8000)' 'NAN BITS'
    control16 rsqrtf16-nan-payload modes16::rsqrtf16::downward_matches_core_math src/rsqrtf16/mod.rs 'quieted16(u)' 'DEFAULT_NAN16' 'NAN BITS'
    control16 rsqrtf16-minus-zero-sign modes16::rsqrtf16::nearest_matches_core_math src/rsqrtf16/mod.rs '0x8000 => f16::NEG_INFINITY' '0x8000 => f16::INFINITY'
    control16 rsqrtf16-infinity modes16::rsqrtf16::toward_zero_matches_core_math src/rsqrtf16/mod.rs '0x7c00 => f16::from_bits(0)' '0x7c00 => f16::from_bits(0x8000)'
    # Reproduce the pin's two flag errors independently. Comparison to the C alone cannot detect these.
    control16 rsqrtf16-negative-zero-no-flag mpfr16::rsqrtf16::nearest_is_correctly_rounded src/rsqrtf16/status.rs 'if u & 0x7fff == 0 {' 'if u == 0x8000 { Status::NONE } else if u == 0 {' 'differ from MPFR'
    control16 rsqrtf16-negative-quiet-invalid mpfr16::rsqrtf16::upward_is_correctly_rounded src/rsqrtf16/status.rs 'if u & 0x0200 == 0 {' 'if u & 0x0200 == 0 || u >> 15 != 0 {' 'differ from MPFR'
    control16 rsqrtf16-status-exact exception_status16::rsqrtf16::downward_matches_core_math src/rsqrtf16/status.rs '== 1.0 {' '== 0.0 {'
    control16 rsqrtf16-status-negative exception_status16::rsqrtf16::nearest_matches_core_math src/rsqrtf16/status.rs 'if u >> 15 != 0 {' 'if u > 0x8400 {'
    control16 rsqrtf16-status-wrong-result exception_status16::rsqrtf16::toward_zero_matches_core_math src/rsqrtf16/status.rs 'let y = rsqrtf16_with::<R>(x);' 'let y = rsqrtf16_with::<crate::Nearest>(x);'
    control16 rsqrtf16-flag-class mpfr16::rsqrtf16::upward_is_correctly_rounded tests/oracle16/compare.rs '0xfe00..=0xffff => (1, 0)' '0xfe01..=0xffff => (1, 0)' 'rsqrtf16 flags x=0xfe00'
    control16 rsqrtf16-status-table-port tables16::rsqrtf16::matches_the_table_in_toward_zero_mode tests/support/binary16/rsqrtf16_status.txt 'minus-one            0xbc00  I   I   I   I' 'minus-one            0xbc00  I   I   I   X' 'table entries differ from IEEE 754' status_tables16
    control16 rsqrtf16-status-table-c exception_status16::rsqrtf16::core_math_c_raises_the_flags_of_ieee_754_on_the_table tests/support/binary16/rsqrtf16_status.txt 'two                  0x4000  X   X   X   X' 'two                  0x4000  X   X   -   X' 'table entries differ from IEEE 754'
}
