# The controls of hypotf, sourced by check.sh (see tests/core-math/functions32/expf.sh). The C
# computes every operation in the caller's mode; each one is plain here in one control, and the
# oracle must see it (a plain operation that no input shows would have to be proven exact).
#
# Emulated operations that have no control: the sum of the squares `r2`, the square root `r`, the
# test of the float against the exact sum of squares (`cd*cd - x2 - y2`) and the operations of
# the correction (`ir2`, `dr2`, `rs`, `dz`, `dr`, `rh`, `rl`) are each rounded in the mode, as
# the C's are, and each made plain in a copy of the crate still gives every result of the
# oracle's inputs (12.7 million pairs in each mode, CORE-MATH's 7244 worst cases among them,
# surveyed 2026-12-13): the algorithm compensates the rounding of those operations (the
# correction uses the exact residual of `r2`, the test band around the float grid is wider than
# the error of `r2` and `sqrt`), so no input of ours separates them from the plain operation. They
# stay emulated, as the rule of the brief requires; this is a property of the C's design that
# the oracle cannot confirm for every pair, not a proof.
controls_hypotf() {
    control32 hypotf-conversion-plain modes32::hypotf::upward_matches_core_math src/hypotf/mod.rs 'let c = to_f32::<R>(r);' 'let c = r as f32;'
    control32 hypotf-shortcut-fused-plain modes32::hypotf::upward_matches_core_math src/hypotf/mod.rs 'return fma32::<R>(f32::from_bits(0x3900_0000), ay, at);' 'return f32::from_bits(0x3900_0000).mul_add(ay, at);'
    control32 hypotf-shortcut-ratio modes32::hypotf::nearest_matches_core_math src/hypotf/mod.rs '0x3f2f_ffff_e000_0000) {' '0x3f40_0000_0000_0000) {'
    control32 hypotf-test-of-the-float-skipped modes32::hypotf::nearest_matches_core_math src/hypotf/mod.rs 'if round_sum::<R>(round_sum::<R>(cd * cd, -x2), -y2) == 0.0 {' 'if false {'
    control32 hypotf-final-conversion-plain modes32::hypotf::upward_matches_core_math src/hypotf/mod.rs 'to_f32::<R>(f64::from_bits(t))' 'f64::from_bits(t) as f32'
    control32 hypotf-boundary-up modes32::hypotf::nearest_matches_core_math src/hypotf/mod.rs 'if rl > 0.0 {' 'if rl > 1.0 {'
    control32 hypotf-boundary-down modes32::hypotf::nearest_matches_core_math src/hypotf/mod.rs 'if rl < 0.0 {' 'if rl < -1.0 {'
    control32 hypotf-infinity-first modes32::hypotf::nearest_matches_core_math src/hypotf/mod.rs 'if tx == EXPONENT {' 'if tx == EXPONENT + 1 {'
    control32 hypotf-nan-rule modes32::hypotf::nearest_matches_core_math src/hypotf/mod.rs '    quieted_of_two32(x, y)' '    f32::NAN' 'NAN BITS'
    control32 hypotf-nan-signaling-before-infinity modes32::hypotf::nearest_matches_core_math src/hypotf/mod.rs 'let signaling = |bits: u32| bits > EXPONENT && bits & (1 << 22) == 0;' 'let signaling = |bits: u32| bits > EXPONENT && bits & (1 << 22) != 0;'
    control32 hypotf-wrong-function plain32::hypotf tests/oracle32/cases.rs 'port: Port32::Two(hypotf),' 'port: Port32::Two(libm::hypotf),'
    # The exception flags (src/hypotf/status.rs).
    control32 hypotf-status-invalid-dropped exception_status32::hypotf::nearest_matches_core_math src/hypotf/status.rs 'return Status::INVALID;' 'return Status::NONE;'
    control32 hypotf-status-infinity-beside-nan exception_status32::hypotf::nearest_matches_core_math src/hypotf/status.rs 'if tx >= 0x7f80_0000 || ty >= 0x7f80_0000 {' 'if tx > 0x7f80_0000 || ty >= 0x7f80_0000 {'
    control32 hypotf-status-exact-skipped exception_status32::hypotf::upward_matches_core_math src/hypotf/status.rs 'if result.is_finite() && versus(f64::from(result)) == Ordering::Equal {' 'if false {'
    control32 hypotf-status-inexact-dropped exception_status32::hypotf::downward_matches_core_math src/hypotf/status.rs 'let mut status = Status::INEXACT;' 'let mut status = Status::NONE;'
    control32 hypotf-status-tiny-nearest exception_status32::hypotf::nearest_matches_core_math src/hypotf/status.rs 'RoundingMode::Nearest => (TINY_NEAREST,' 'RoundingMode::Nearest => (TINY_UPWARD,'
    control32 hypotf-status-tiny-upward exception_status32::hypotf::upward_matches_core_math src/hypotf/status.rs 'RoundingMode::Upward => (TINY_UPWARD,' 'RoundingMode::Upward => (TINY_NEAREST,'
    control32 hypotf-status-tiny-downward exception_status32::hypotf::downward_matches_core_math src/hypotf/status.rs '(LEAST_NORMAL,' '(TINY_UPWARD,'
    control32 hypotf-status-overflow-nearest exception_status32::hypotf::nearest_matches_core_math src/hypotf/status.rs 'versus(HUGE_NEAREST).is_ge()' 'versus(LARGEST).is_gt()'
    control32 hypotf-status-overflow-upward exception_status32::hypotf::upward_matches_core_math src/hypotf/status.rs 'versus(LARGEST).is_gt())' 'versus(HUGE_NEAREST).is_ge())'
    control32 hypotf-status-overflow-downward exception_status32::hypotf::downward_matches_core_math src/hypotf/status.rs 'versus(TWO_128).is_ge())' 'versus(HUGE_NEAREST).is_ge())'
    control32 hypotf-status-overflow-dropped exception_status32::hypotf::upward_matches_core_math src/hypotf/status.rs 'status |= Status::OVERFLOW;' 'status |= Status::NONE;'
    control32 hypotf-status-underflow-dropped exception_status32::hypotf::toward_zero_matches_core_math src/hypotf/status.rs 'status |= Status::UNDERFLOW;' 'status |= Status::NONE;'
    control32 hypotf-status-wrong-result exception_status32::hypotf::upward_matches_core_math src/hypotf/status.rs 'let result = hypotf_with::<R>(x, y);' 'let result = hypotf_with::<crate::Nearest>(x, y);'
    control32 hypotf-status-table-port tables32::hypotf::matches_the_table_in_upward_mode tests/support/binary32/hypotf_status.txt 'largest-float-one                        0x7f7fffff  0x3f800000  X   OX  X   X' 'largest-float-one                        0x7f7fffff  0x3f800000  X   X   X   X' 'table entries differ from IEEE 754' status_tables32
    control32 hypotf-status-table-c exception_status32::hypotf::core_math_c_raises_the_flags_of_ieee_754_on_the_table tests/support/binary32/hypotf_status.txt 'overflow-all-modes                       0x7f3504f4  0x7f3504f4  OX  OX  OX  OX' 'overflow-all-modes                       0x7f3504f4  0x7f3504f4  OX  OX  OX  X' 'table entries differ from IEEE 754'
    control32 hypotf-status-table-mpfr exception_status32::hypotf::mpfr_raises_the_flags_of_ieee_754_on_the_table tests/support/binary32/hypotf_status.txt 'one-one                                  0x3f800000  0x3f800000  X   X   X   X' 'one-one                                  0x3f800000  0x3f800000  -   X   X   X' 'table entries differ from MPFR'
    # The unit tests of the module.
    unit_control hypotf-unit-flags hypotf::tests::the_flags_are_the_ones_ieee_754_requires src/hypotf/status.rs 'status |= Status::OVERFLOW;' 'status |= Status::NONE;'
    unit_control hypotf-unit-nan hypotf::tests::the_infinities_the_zeros_and_the_nans_follow_the_rules src/hypotf/mod.rs 'if tx == EXPONENT {' 'if tx == EXPONENT + 1 {'
}
