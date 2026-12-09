# The controls of sin, sourced by check.sh (see tests/core-math/lib.sh for `control` and
# `unit_control`): each makes sin wrong in one way and requires the tests to fail.
controls_sin() {
    control sin-table-ulp sin_matches_core_math src/sin/tables_u1_2.rs 'b(0x3feed740e7684963)' 'b(0x3feed740e7684964)'
    control sin-u2-table-ulp sin_matches_core_math src/sin/tables_u2_2.rs 'b(0x3f8d738ffeab52ec)' 'b(0x3f8d738ffeab52ed)'
    control sin-accurate-table-ulp sin_matches_core_math src/sin/accurate_tables.rs '0x0c8fb2f886ec09f3_76a17954b2b7c517' '0x0c8fb2f886ec09f3_76a17954b2c7c517'
    control sin-reduction-table-ulp sin_matches_core_math src/sin/tables.rs '0x6dc91b8e909374b8' '0x6dc91b8e909374b9'
    control sin-split-fma sin_matches_core_math src/sin/mod.rs '(xh * cl + xl * ch) + fma(xh, ch, -ahhh)' '(xh * cl + xl * ch) + (xh * ch - ahhh)'
    control sin-split-fma-reduction sin_matches_core_math src/sin/mod.rs 'let rh = fma(k, PIH, ax);' 'let rh = k * PIH + ax;'
    control sin-split-fma-small sin_matches_core_math src/sin/accurate.rs 'let x2l = fma(x, x, -x2h);' 'let x2l = x * x - x2h;'
}
