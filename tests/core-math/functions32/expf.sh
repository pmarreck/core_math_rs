# The controls of expf, sourced by check.sh (see tests/core-math/lib.sh for `control` and
# `unit_control`, and tests/core-math/controls32.sh for `control32`): each makes expf wrong in
# one way and requires the tests to fail. A table constant is changed by about 2^-16 or 2^-24 of
# its value, which moves a binary32 result across a rounding boundary on a fraction of the inputs
# that use it: a change of one ulp of the double, or any change below the C's own margin
# (`ub != lb`: 1.45e-10 relative for expf), would not be seen at binary32, where the C is far more
# accurate than its result needs to be. The exhaustive campaign (tools/exhaustive32) is what sees those.
controls_expf() {
    unit_control expf-unit-reduction-nearest expf::tests::reduction_uses_the_requested_mode src/expf/mod.rs 'round_sum::<R>(a, BIG)' '(a + BIG)'
    control32 expf-table-entry modes32::expf::nearest_matches_core_math src/expf/tables.rs '0x3ff02c9a3e778061,' '0x3ff02c9a4e778061,'
    control32 expf-fast-polynomial modes32::expf::nearest_matches_core_math src/expf/tables.rs 'b(0x3fe62e42fef4c4e7),' 'b(0x3fe62e52fef4c4e7),'
    # The accurate path, taken where the fast path's test cannot decide: its polynomial wrong, and never taken.
    control32 expf-accurate-polynomial modes32::expf::nearest_matches_core_math src/expf/tables.rs 'b(0x3fe62e42fefa39ef),' 'b(0x3fe62e52fefa39ef),'
    control32 expf-accurate-path-skipped modes32::expf::upward_matches_core_math src/expf/mod.rs 'if ub != lb {' 'if false {'
    # The harness pointed at a function that is not the port.
    control32 expf-wrong-function plain32::expf tests/oracle32/cases.rs 'port: Port32::One(expf),' 'port: Port32::One(libm::expf),'
    # The conversion to float in the mode: moving the wrong way in the upward mode, the overflow of the
    # directed modes, and the result of the tiny arguments and of the underflow branch as the plain
    # operation of round-to-nearest.
    control32 rounding-to-f32-upward-wrong-way modes32::expf::upward_matches_core_math src/rounding/single.rs 'RoundingMode::Upward => m < d,' 'RoundingMode::Upward => m > d,'
    control32 rounding-to-f32-toward-zero-away modes32::expf::toward_zero_matches_core_math src/rounding/single.rs 'RoundingMode::TowardZero => d > 0.0 && m > d,' 'RoundingMode::TowardZero => d > 0.0 && m < d,'
    control32 expf-overflow-downward-infinity modes32::expf::downward_matches_core_math src/expf/mod.rs 'return mul32::<R>(big, big);' 'return f32::INFINITY;'
    control32 expf-tiny-upward-plain-sum modes32::expf::upward_matches_core_math src/expf/mod.rs 'to_f32::<R>(round_sum::<R>(1.0, round_product::<R>(z, inner)))' 'to_f32::<R>(1.0 + z * inner)'
    control32 expf-underflow-plain-conversion modes32::expf::upward_matches_core_math src/expf/mod.rs '    to_f32::<R>(y)' '    y as f32'
    # The NaN rule: a NaN argument returned as the default NaN instead of quieted.
    control32 expf-nan-argument modes32::expf::nearest_matches_core_math src/expf/mod.rs 'return quieted32(x);' 'return f32::NAN;' 'NAN BITS'
    # The exception flags of expf (src/expf/status.rs): each decision made wrong in one mode must be
    # caught by the comparison with the flags the C raises under fesetround of that mode.
    # The unit tests of src/expf/mod.rs hold the results of MPFR in each mode.
    unit_control expf-unit-overflow-downward expf::tests::the_results_in_each_mode_are_the_correctly_rounded_ones src/expf/mod.rs 'return mul32::<R>(big, big);' 'return f32::INFINITY;'
    unit_control expf-unit-flags-underflow expf::tests::the_flags_are_the_ones_ieee_754_requires src/expf/status.rs 'status |= Status::UNDERFLOW;' 'status |= Status::NONE;'
    control32 expf-status-inexact-tiny exception_status32::expf::nearest_matches_core_math src/expf/status.rs 'if aix == 0x7f80_0000 || aix == 0 {' 'if aix == 0x7f80_0000 || aix <= 0x3300_0000 {'
    control32 expf-status-underflow-threshold exception_status32::expf::upward_matches_core_math src/expf/status.rs '< 0x0080_0000 {' '< 0x0100_0000 {'
    control32 expf-status-underflow-zero-result exception_status32::expf::toward_zero_matches_core_math src/expf/status.rs 'if result.to_bits() & (!0u32 >> 1) < 0x0080_0000 {' 'if (1..0x0080_0000).contains(&(result.to_bits() & (!0u32 >> 1))) {'
    control32 expf-status-overflow-threshold exception_status32::expf::downward_matches_core_math src/expf/status.rs 'if ix > 0x42b1_7217 && ix >> 31 == 0 {' 'if ix > 0x42b1_7218 && ix >> 31 == 0 {'
    control32 expf-status-invalid-dropped exception_status32::expf::nearest_matches_core_math src/expf/status.rs 'if ix & (1 << 22) == 0 {' 'if ix & (1 << 22) == 2 {'
    control32 expf-status-wrong-result exception_status32::expf::upward_matches_core_math src/expf/status.rs 'let result = expf_with::<R>(x);' 'let result = expf_with::<crate::Nearest>(x);'
    # The table of flags written from IEEE 754 (tests/support/binary32/expf_status.txt), wrong in one row: both
    # the port's test and the C's comparison with the table must fail.
    control32 expf-status-table-port tables32::expf::matches_the_table_in_upward_mode tests/support/binary32/expf_status.txt 'one-hundred          0x42c80000  OX  OX  OX  OX' 'one-hundred          0x42c80000  OX  X   OX  OX' 'table entries differ from IEEE 754' status_tables32
    control32 expf-status-table-c exception_status32::expf::core_math_c_raises_the_flags_of_ieee_754_on_the_table tests/support/binary32/expf_status.txt 'signaling-nan        0x7fa00000  I   I   I   I' 'signaling-nan        0x7fa00000  I   I   -   I' 'table entries differ from IEEE 754'
}
