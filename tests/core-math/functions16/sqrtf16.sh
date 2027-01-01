# Both roundings are observable. The first one is checked before narrowing.
controls_sqrtf16() {
    unit_control sqrtf16-root-up sqrtf16::tests::float_root_brackets_every_input src/sqrtf16/mod.rs 'square < f64::from(x)' 'square > f64::from(x)'
    unit_control sqrtf16-root-down sqrtf16::tests::float_root_brackets_every_input src/sqrtf16/mod.rs 'square > f64::from(x)' 'square < f64::from(x)'
    control16 sqrtf16-narrow-nearest modes16::sqrtf16::upward_matches_core_math src/sqrtf16/mod.rs 'to_f16::<R>' 'to_f16::<Nearest>'
    control16 sqrtf16-negative-zero modes16::sqrtf16::nearest_matches_core_math src/sqrtf16/mod.rs 'if u > 0x8000 {' 'if u >= 0x8000 {'
    control16 sqrtf16-nan-payload modes16::sqrtf16::downward_matches_core_math src/sqrtf16/mod.rs 'quieted16(u)' 'DEFAULT_NAN16' 'NAN BITS'
    control16 sqrtf16-domain-nan modes16::sqrtf16::nearest_matches_core_math src/sqrtf16/mod.rs 'f16::from_bits(DEFAULT_NAN16)' 'f16::from_bits(DEFAULT_NAN16 | 0x8000)' 'NAN BITS'
    control16 sqrtf16-wrong-plain-function plain16::sqrtf16 tests/oracle16/main.rs 'crate::Port16::$mc(core_math_rs::$name)' 'crate::Port16::One(core_math_rs::expf16)'
    control16 sqrtf16-wrong-function modes16::sqrtf16::nearest_matches_core_math tests/support/functions16.rs 'sqrtf16: One(sqrtf16_with), One(sqrtf16_status);' 'sqrtf16: One(expf16_with), One(expf16_status);'
    control16 sqrtf16-inexact mpfr16::sqrtf16::nearest_is_correctly_rounded src/sqrtf16/status.rs 'Status::INEXACT' 'Status::NONE' 'differ from MPFR'
    control16 sqrtf16-exact-square exception_status16::sqrtf16::downward_matches_core_math src/sqrtf16/status.rs '== x as f32' '!= x as f32'
    control16 sqrtf16-invalid-negative exception_status16::sqrtf16::upward_matches_core_math src/sqrtf16/status.rs 'if u > 0x8000 {' 'if u > 0x8400 {'
    control16 sqrtf16-invalid-snan exception_status16::sqrtf16::toward_zero_matches_core_math src/sqrtf16/status.rs 'u & 0x0200 == 0' 'u & 0x0200 != 0'
    control16 sqrtf16-status-wrong-result exception_status16::sqrtf16::downward_matches_core_math src/sqrtf16/status.rs 'let y = sqrtf16_with::<R>(x);' 'let y = sqrtf16_with::<crate::Nearest>(x);'
    control16 sqrtf16-status-table-port tables16::sqrtf16::matches_the_table_in_toward_zero_mode tests/support/binary16/sqrtf16_status.txt 'minus-one            0xbc00  I   I   I   I' 'minus-one            0xbc00  I   I   I   X' 'table entries differ from IEEE 754' status_tables16
    control16 sqrtf16-status-table-c exception_status16::sqrtf16::core_math_c_raises_the_flags_of_ieee_754_on_the_table tests/support/binary16/sqrtf16_status.txt 'two                  0x4000  X   X   X   X' 'two                  0x4000  X   X   -   X' 'table entries differ from IEEE 754'
}
