# The controls of cos, sourced by check.sh (see tests/core-math/lib.sh for `control` and
# `unit_control`): each makes cos wrong in one way and requires the tests to fail.
controls_cos() {
    control cos-table-ulp cos_matches_core_math src/cos/tables_u1_2.rs 'b(0x3feed740e7684963)' 'b(0x3feed740e7684964)'
    control cos-u2-table-ulp cos_matches_core_math src/cos/tables_u2_2.rs 'b(0x3f8d738ffeab52ec)' 'b(0x3f8d738ffeab52ed)'
    control cos-accurate-table-ulp cos_matches_core_math src/cos/accurate_tables.rs '0xfffffb10b0d19f76_491a703231e0a12e' '0xfffffb10b0d19f76_491a703331e0a12e'
    control cos-reduction-table-ulp cos_matches_core_math src/cos/tables.rs '0x6dc91b8e909374b8' '0x6dc91b8e909374b9'
    control cos-split-fma cos_matches_core_math src/cos/mod.rs '(xh * cl + xl * ch) + fma(xh, ch, -ahhh)' '(xh * cl + xl * ch) + (xh * ch - ahhh)'
    control cos-split-fma-reduction cos_matches_core_math src/cos/mod.rs 'let rh = fma(k, PIH, x);' 'let rh = k * PIH + x;'
    # A unit test of the table of exceptions, which the fast path reaches only on their few arguments.
    unit_control cos-exception-ulp cos::accurate::tests::exceptions_are_rounded_correctly src/cos/accurate.rs 'b(0x3fefffffffffff70) + b(0x370b56666666666c)' 'b(0x3fefffffffffff71) + b(0x370b56666666666c)'
}
