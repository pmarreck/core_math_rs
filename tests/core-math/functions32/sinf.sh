# The controls of sinf, sourced by check.sh (see tests/core-math/functions32/expf.sh).
controls_sinf() {
    control32 sinf-sine-entry modes32::sinf::nearest_matches_core_math src/sinf/tables.rs 'b(0x3ff0000000000000),' 'b(0x3ff0000010000000),'
    control32 sinf-sine-polynomial modes32::sinf::nearest_matches_core_math src/sinf/tables.rs 'b(0xbf54abbce6256a39),' 'b(0xbf64abbce6256a39),'
    control32 sinf-cosine-polynomial modes32::sinf::nearest_matches_core_math src/sinf/tables.rs 'b(0xbf103c1f081b0833),' 'b(0xbf203c1f081b0833),'
    # The reduction of the large arguments: a word of the bits of 2/pi.
    control32 sinf-reduction-word modes32::sinf::nearest_matches_core_math src/sinf/tables.rs '0xdb6295993c439041,' '0xdc6295993c439041,'
    control32 sinf-reduction-sign modes32::sinf::upward_matches_core_math src/sinf/big.rs 'let sgn = (u as i32) >> 31;' 'let sgn = 0;'
    control32 sinf-reduction-rounding modes32::sinf::nearest_matches_core_math src/sinf/big.rs 'let i = i.wrapping_sub(sm as i32);' 'let i = i;'
    # The hard cases of the C's table: each result wrong, the table skipped.
    # The double arithmetic of the evaluation, in the mode (the exhaustive campaign found
    # arguments where only the directed final sum says on which side of a float the result is).
    control32 sinf-main-final-sum-plain modes32::sinf::upward_matches_core_math src/sinf/mod.rs 'let r = round_sum::<R>(sum, -round_product::<R>(bb, round_product::<R>(z2, s0)));' 'let r = sum - bb * (z2 * s0);'
    control32 sinf-big-final-sum-plain modes32::sinf::downward_matches_core_math src/sinf/big.rs 'to_f32::<R>(round_sum::<R>(s0, round_product::<R>(z, inner)))' 'to_f32::<R>(s0 + z * inner)'
    unit_control sinf-unit-main-final-sum-plain sinf::tests::the_arguments_near_a_float_have_the_directed_results_of_the_c src/sinf/mod.rs 'let r = round_sum::<R>(sum, -round_product::<R>(bb, round_product::<R>(z2, s0)));' 'let r = sum - bb * (z2 * s0);'
    unit_control sinf-unit-big-final-sum-plain sinf::tests::the_arguments_near_a_float_have_the_directed_results_of_the_c src/sinf/big.rs 'to_f32::<R>(round_sum::<R>(s0, round_product::<R>(z, inner)))' 'to_f32::<R>(s0 + z * inner)'
    unit_control sinf-unit-least-normal-flags sinf::tests::the_flags_are_the_ones_ieee_754_requires src/sinf/status.rs '< 0x0080_0000 {' '< 0x0080_0001 {'
    control32 sinf-database-high-part modes32::sinf::upward_matches_core_math src/sinf/mod.rs 'f32::from_bits(0x3f2ab445),' 'f32::from_bits(0x3f2ab446),'
    control32 sinf-database-skipped modes32::sinf::nearest_matches_core_math src/sinf/mod.rs 'if ax == 0x8c333330 {' 'if ax == 0x8c333331 {'
    control32 sinf-database-sign modes32::sinf::downward_matches_core_math src/sinf/mod.rs 'let sgn = 1.0f32.copysign(x);' 'let sgn = 1.0f32;'
    control32 sinf-wrong-function plain32::sinf tests/oracle32/cases.rs 'port: Port32::One(sinf),' 'port: Port32::One(libm::sinf),'
    # The small arguments in float: the fused multiply-add of the tiny branch and the products and
    # sum of the other one, as plain operations of round-to-nearest.
    control32 sinf-tiny-fused modes32::sinf::upward_matches_core_math src/sinf/mod.rs 'return fma32::<R>(-x, x.abs(), x);' 'return -x * x.abs() + x;'
    control32 sinf-small-products modes32::sinf::downward_matches_core_math src/sinf/mod.rs 'return add32::<R>(mul32::<R>(a, mul32::<R>(x, x)), x);' 'return (a * (x * x)) + x;'
    control32 sinf-zero-argument modes32::sinf::nearest_matches_core_math src/sinf/mod.rs '                if ax == 0 {' '                if ax == 1 {'
    control32 sinf-quotient-offset modes32::sinf::nearest_matches_core_math src/sinf/mod.rs 'let c0 = TB[(ia.wrapping_add(8) & 31) as usize];' 'let c0 = TB[(ia.wrapping_add(7) & 31) as usize];'
    control32 rounding-to-f32-toward-zero-wrong-sign modes32::sinf::toward_zero_matches_core_math src/rounding/single.rs 'RoundingMode::TowardZero => d < 0.0 && m < d,' 'RoundingMode::TowardZero => d < 0.0 && m > d,'
    control32 sinf-nan-argument modes32::sinf::nearest_matches_core_math src/sinf/big.rs 'return quieted32(x); // nan' 'return f32::NAN; // nan' 'NAN BITS'
    control32 sinf-infinity-valid modes32::sinf::nearest_matches_core_math src/sinf/big.rs 'return DEFAULT_NAN32; // an infinity: invalid' 'return f32::INFINITY; // an infinity: invalid'
    # The exception flags of sinf (src/sinf/status.rs).
    control32 sinf-status-inexact-zero exception_status32::sinf::nearest_matches_core_math src/sinf/status.rs '    if aix == 0 {' '    if aix == 1 {'
    control32 sinf-status-infinity-valid exception_status32::sinf::upward_matches_core_math src/sinf/status.rs '    if aix == 0x7f80_0000 {' '    if aix == 0x7f80_0001 {'
    control32 sinf-status-underflow-threshold exception_status32::sinf::downward_matches_core_math src/sinf/status.rs '< 0x0080_0000 {' '< 0x0100_0000 {'
    control32 sinf-status-underflow-dropped exception_status32::sinf::toward_zero_matches_core_math src/sinf/status.rs 'status |= Status::UNDERFLOW;' 'status |= Status::NONE;'
    control32 sinf-status-invalid-dropped exception_status32::sinf::nearest_matches_core_math src/sinf/status.rs 'if ix & (1 << 22) == 0 {' 'if ix & (1 << 22) == 2 {'
    control32 sinf-status-wrong-result exception_status32::sinf::upward_matches_core_math src/sinf/status.rs 'let result = sinf_with::<R>(x);' 'let result = sinf_with::<crate::Nearest>(x);'
    control32 sinf-status-table-port tables32::sinf::matches_the_table_in_downward_mode tests/support/binary32/sinf_status.txt 'least-normal         0x00800000  X   X   UX  UX' 'least-normal         0x00800000  X   X   X   UX' 'table entries differ from IEEE 754' status_tables32
    control32 sinf-status-table-c exception_status32::sinf::core_math_c_raises_the_flags_of_ieee_754_on_the_table tests/support/binary32/sinf_status.txt 'minus-least-normal   0x80800000  X   UX  X   UX' 'minus-least-normal   0x80800000  X   X   X   UX' 'table entries differ from IEEE 754'
}
