# The controls of logf, sourced by check.sh (see tests/core-math/functions32/expf.sh).
controls_logf() {
    unit_control logf-unit-exponent-nearest logf::tests::exponent_term_uses_the_requested_mode src/logf/mod.rs 'round_product::<R>(e, LN2)' 'e * LN2'
    control32 logf-reciprocal-entry modes32::logf::nearest_matches_core_math src/logf/tables.rs 'b(0x3fe9ec8e95000000),' 'b(0x3fe9ec9e95000000),'
    control32 logf-log-entry modes32::logf::nearest_matches_core_math src/logf/tables.rs 'b(0x3fa77458f532c948),' 'b(0x3fa77468f532c948),'
    control32 logf-fast-polynomial modes32::logf::nearest_matches_core_math src/logf/tables.rs 'b(0xbfe0001f7fdc3977),' 'b(0xbfe0011f7fdc3977),'
    control32 logf-accurate-polynomial modes32::logf::nearest_matches_core_math src/logf/tables.rs 'b(0xbfe0000000000000),' 'b(0xbfe0100000000000),'
    control32 logf-accurate-path-skipped modes32::logf::upward_matches_core_math src/logf/mod.rs 'if ub != lb {' 'if false {'
    # Near 1 the C returns z + f: without f the result is off by about z/2.
    control32 logf-near-one-branch modes32::logf::nearest_matches_core_math src/logf/mod.rs 'return to_f32::<R>(add(z, f));' 'return to_f32::<R>(z);'
    control32 logf-wrong-function plain32::logf tests/oracle32/cases.rs 'port: Port32::One(logf),' 'port: Port32::One(libm::logf),'
    # The subnormal arguments are normalized by their leading zeros.
    control32 logf-subnormal-shift modes32::logf::nearest_matches_core_math src/logf/mod.rs 'let n = ux.leading_zeros() - 8;' 'let n = ux.leading_zeros() - 9;'
    control32 rounding-to-f32-downward-wrong-way modes32::logf::downward_matches_core_math src/rounding/single.rs 'RoundingMode::Downward => m > d,' 'RoundingMode::Downward => m < d,'
    control32 logf-nan-argument modes32::logf::nearest_matches_core_math src/logf/mod.rs 'return quieted32(x); // nan' 'return f32::NAN; // nan' 'NAN BITS'
    control32 logf-negative-nan-sign modes32::logf::nearest_matches_core_math src/logf/mod.rs '    DEFAULT_NAN32' '    -DEFAULT_NAN32' 'NAN BITS'
    control32 logf-zero-sign modes32::logf::nearest_matches_core_math src/logf/mod.rs 'return f32::NEG_INFINITY;' 'return f32::INFINITY;'
    # The exception flags of logf (src/logf/status.rs).
    unit_control logf-unit-negative-nan-sign logf::tests::the_special_arguments_have_the_nan_rule_and_the_infinities_in_every_mode src/logf/mod.rs '    DEFAULT_NAN32' '    -DEFAULT_NAN32'
    unit_control logf-unit-near-one logf::tests::the_results_in_each_mode_are_the_correctly_rounded_ones src/logf/mod.rs 'return to_f32::<R>(add(z, f));' 'return to_f32::<R>(z);'
    control32 logf-status-divide-by-zero-dropped exception_status32::logf::nearest_matches_core_math src/logf/status.rs 'return Status::DIVIDE_BY_ZERO;' 'return Status::NONE;'
    control32 logf-status-one-inexact exception_status32::logf::upward_matches_core_math src/logf/status.rs 'if ix == 0x7f80_0000 || ix == 0x3f80_0000 {' 'if ix == 0x7f80_0000 {'
    control32 logf-status-negative-valid exception_status32::logf::downward_matches_core_math src/logf/status.rs '    if ix >> 31 != 0 {' '    if ix >> 31 != 0 && aix > 0x0080_0000 {'
    control32 logf-status-invalid-dropped exception_status32::logf::toward_zero_matches_core_math src/logf/status.rs 'if ix & (1 << 22) == 0 {' 'if ix & (1 << 22) == 2 {'
    control32 logf-status-wrong-result exception_status32::logf::upward_matches_core_math src/logf/status.rs '(logf_with::<R>(x), flags(x))' '(logf_with::<crate::Nearest>(x), flags(x))'
    control32 logf-status-table-port tables32::logf::matches_the_table_in_toward_zero_mode tests/support/binary32/logf_status.txt 'minus-one            0xbf800000  I   I   I   I' 'minus-one            0xbf800000  I   I   I   X' 'table entries differ from IEEE 754' status_tables32
    control32 logf-status-table-c exception_status32::logf::core_math_c_raises_the_flags_of_ieee_754_on_the_table tests/support/binary32/logf_status.txt '+zero                0x00000000  Z   Z   Z   Z' '+zero                0x00000000  Z   Z   -   Z' 'table entries differ from IEEE 754'
}
