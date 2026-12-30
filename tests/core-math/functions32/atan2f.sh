# The controls of atan2f, sourced by check.sh (see tests/core-math/functions32/hypotf.sh). The C
# computes every operation in the caller's mode; each one is plain here in one control, and the
# oracle must see it, or the file lists it below as a survivor.
# Survivors of the survey (31 mutations, each run on the oracle's inputs and finding no difference):
#   atan2f-ratio-threshold atan2f-tiny-threshold atan2f-test-band-low atan2f-tiny-skipped
#   atan2f-quotient-plain atan2f-square-plain atan2f-fourth-power-plain atan2f-eighth-power-plain
#   atan2f-polynomial-first-plain atan2f-polynomial-second-plain atan2f-polynomial-third-plain
#   atan2f-polynomial-combine-plain atan2f-polynomial-combine-high-plain
#   atan2f-polynomial-final-plain atan2f-rational-quotient-plain atan2f-offset-sum-plain
#   atan2f-pi-sum-plain atan2f-pi-conversion-plain atan2f-diagonal-constant
#   atan2f-tiny-quotient-plain atan2f-tiny-error-plain atan2f-tiny-cube-plain
#   atan2f-accurate-quotient-plain atan2f-accurate-remainder-plain atan2f-accurate-sum-plain
#   atan2f-accurate-tail-plain atan2f-accurate-boundary-test-plain
#   atan2f-accurate-boundary-skipped atan2f-accurate-product-plain atan2f-accurate-low-bit
#   atan2f-accurate-decrement
# Those that make an operation of the fast path plain, or move the band of its test, are error-tolerant by
# design: the C's rational approximation is accurate to far more than the double rounding of any one
# operation, and its test sends every result near a rounding boundary to the double-double path, so the
# plain operation changes no float result on any pair the oracle holds (as the survey of hypotf found
# for its compensated operations). They stay emulated, as the rule of the brief requires: the emulation is
# the C's operation under fesetround. The thresholds, the skipped tiny branch and the skipped boundary test
# change only pairs on which the fast path is wrong or the two paths agree; no pair separating them is known.
# This is a property of the C's design that the oracle cannot confirm for every pair, not a proof.

controls_atan2f() {
    # The tables: a coefficient of the rational approximation and of the double-double polynomial.
    control32 atan2f-numerator-coefficient modes32::atan2f::nearest_matches_core_math src/atan2f/tables.rs 'b(0x40040e0698f94c35),' 'b(0x40041e0698f94c35),'
    control32 atan2f-denominator-coefficient modes32::atan2f::nearest_matches_core_math src/atan2f/tables.rs 'b(0x4006b8b143a3f6da),' 'b(0x4006c8b143a3f6da),'
    control32 atan2f-accurate-coefficient modes32::atan2f::nearest_matches_core_math src/atan2f/tables.rs '[b(0xbfd5555555555555), b(0xbc75555555553c5b)],' '[b(0xbfd5555555555556), b(0xbc75555555553c5b)],'
    # The branches and thresholds of the C.
    control32 atan2f-test-band-skipped modes32::atan2f::nearest_matches_core_math src/atan2f/mod.rs 'if (res.wrapping_add(8) & 0xfff_ffff) <= 16 {' 'if false {'
    # The double operations of the fast path, each plain.
    control32 atan2f-conversion-plain modes32::atan2f::upward_matches_core_math src/atan2f/mod.rs '    to_f32::<R>(r)' '    r as f32'
    # The special values, in the mode.
    control32 atan2f-constant-conversion-plain modes32::atan2f::upward_matches_core_math src/atan2f/mod.rs 'let signed = |value: f64| to_f32::<R>(value * sgn(uy >> 31));' 'let signed = |value: f64| (value * sgn(uy >> 31)) as f32;'
    control32 atan2f-nan-order modes32::atan2f::nearest_matches_core_math src/atan2f/mod.rs 'return quieted_of_two32(y, x);' 'return quieted_of_two32(x, y);' 'NAN BITS'
    control32 atan2f-nan-argument modes32::atan2f::nearest_matches_core_math src/atan2f/mod.rs 'return quieted_of_two32(y, x);' 'return f32::NAN;' 'NAN BITS'
    control32 atan2f-zero-sign modes32::atan2f::downward_matches_core_math src/atan2f/mod.rs 'return if uy >> 31 == 0 { 0.0 } else { -0.0 };' 'return 0.0;'
    control32 atan2f-pi-low-part modes32::atan2f::upward_matches_core_math src/atan2f/mod.rs '2 => 2.0 * PI2L,' '2 => 1.0 * PI2L,'
    control32 atan2f-quadrant-offset modes32::atan2f::nearest_matches_core_math src/atan2f/mod.rs '1 | 3 => PI2,' '1 | 3 => PI,'
    # The tiny branch (y/x tiny).
    control32 atan2f-tiny-boundary-sign modes32::atan2f::nearest_matches_core_math src/atan2f/mod.rs 'if mul::<R>(z, e) > 0.0 {' 'if mul::<R>(z, e) < 0.0 {'
    control32 atan2f-tiny-conversion-plain modes32::atan2f::upward_matches_core_math src/atan2f/mod.rs '    to_f32::<R>(f64::from_bits(t))' '    f64::from_bits(t) as f32'
    # The double-double polynomial (the accurate path).
    control32 atan2f-accurate-renormalize-plain modes32::atan2f::upward_matches_core_math src/atan2f/mod.rs 'let (sh, sl) = fasttwosum::<R>(sh, sl);' 'let (sh, sl) = fasttwosum::<Nearest>(sh, sl);'
    control32 atan2f-wrong-function plain32::atan2f tests/oracle32/cases.rs 'port: Port32::Two(atan2f),' 'port: Port32::Two(libm::atan2f),'
    # The exception flags (src/atan2f/status.rs).
    control32 atan2f-status-invalid-dropped exception_status32::atan2f::nearest_matches_core_math src/atan2f/status.rs 'return Status::INVALID;' 'return Status::NONE;'
    control32 atan2f-status-nan-silent exception_status32::atan2f::nearest_matches_core_math src/atan2f/status.rs 'if ay > 0x7f80_0000 || ax > 0x7f80_0000 {' 'if ay > 0x7f80_0000 {'
    control32 atan2f-status-zero-exact exception_status32::atan2f::upward_matches_core_math src/atan2f/status.rs 'if (ay == 0 && positive_x) || (ay < 0x7f80_0000 && ax == 0x7f80_0000 && positive_x) {' 'if ay == 0 || (ay < 0x7f80_0000 && ax == 0x7f80_0000 && positive_x) {'
    control32 atan2f-status-infinity-exact exception_status32::atan2f::upward_matches_core_math src/atan2f/status.rs 'ax == 0x7f80_0000 && positive_x) {' 'ax == 0x7f80_0000) {'
    control32 atan2f-status-inexact-dropped exception_status32::atan2f::downward_matches_core_math src/atan2f/status.rs 'let mut status = Status::INEXACT;' 'let mut status = Status::NONE;'
    control32 atan2f-status-underflow-dropped exception_status32::atan2f::toward_zero_matches_core_math src/atan2f/status.rs 'status |= Status::UNDERFLOW;' 'status |= Status::NONE;'
    control32 atan2f-status-subnormal-limit exception_status32::atan2f::nearest_matches_core_math src/atan2f/status.rs 'if magnitude < 0x0080_0000 ||' 'if magnitude < 0x0000_0001 ||'
    control32 atan2f-status-least-normal-skipped exception_status32::atan2f::downward_matches_core_math src/atan2f/status.rs '(magnitude == 0x0080_0000 && below_threshold::<R>(y, x))' '(false && below_threshold::<R>(y, x))'
    control32 atan2f-status-threshold-nearest exception_status32::atan2f::nearest_matches_core_math src/atan2f/status.rs '(RoundingMode::Nearest, _) => f64::from_bits(0x380f_ffff_f000_0000), // 0x1.ffffffp-127' '(RoundingMode::Nearest, _) => f64::from_bits(0x3810_0000_0000_0000),'
    control32 atan2f-status-threshold-away exception_status32::atan2f::upward_matches_core_math src/atan2f/status.rs 'f64::from_bits(0x380f_ffff_e000_0000) // 0x1.fffffep-127' 'f64::from_bits(0x3810_0000_0000_0000)'
    control32 atan2f-status-threshold-negative exception_status32::atan2f::downward_matches_core_math src/atan2f/status.rs '(RoundingMode::Upward, false) | (RoundingMode::Downward, true) => {' '(RoundingMode::Upward, true) | (RoundingMode::Downward, false) => {'
    control32 atan2f-status-threshold-equal exception_status32::atan2f::upward_matches_core_math src/atan2f/status.rs 'f64::from(y.abs()) <= threshold * f64::from(x.abs())' 'f64::from(y.abs()) < threshold * f64::from(x.abs())'
    control32 atan2f-status-wrong-result exception_status32::atan2f::upward_matches_core_math src/atan2f/status.rs 'let result = atan2f_with::<R>(y, x);' 'let result = atan2f_with::<crate::Nearest>(y, x);'
    control32 atan2f-status-table-port tables32::atan2f::matches_the_table_in_downward_mode tests/support/binary32/atan2f_status.txt 'least-normal-one                         0x00800000  0x3f800000  X   X   UX  UX' 'least-normal-one                         0x00800000  0x3f800000  X   X   X   UX' 'table entries differ from IEEE 754' status_tables32
    control32 atan2f-status-table-c exception_status32::atan2f::core_math_c_raises_the_flags_of_ieee_754_on_the_table tests/support/binary32/atan2f_status.txt 'minus-least-normal-one                   0x80800000  0x3f800000  X   UX  X   UX' 'minus-least-normal-one                   0x80800000  0x3f800000  X   X   X   UX' 'table entries differ from IEEE 754'
    control32 atan2f-status-table-mpfr exception_status32::atan2f::mpfr_raises_the_flags_of_ieee_754_on_the_table tests/support/binary32/atan2f_status.txt 'one-one                                  0x3f800000  0x3f800000  X   X   X   X' 'one-one                                  0x3f800000  0x3f800000  -   X   X   X' 'table entries differ from MPFR'
    # The unit tests of the module.
    unit_control atan2f-unit-results atan2f::tests::the_results_in_each_mode_are_the_correctly_rounded_ones src/atan2f/mod.rs '(1, 0x3f80_0000, [1, 1, 0, 0]),' '(1, 0x3f80_0000, [1, 1, 1, 0]),'
    unit_control atan2f-unit-flags atan2f::tests::the_flags_are_the_ones_ieee_754_requires src/atan2f/status.rs 'status |= Status::UNDERFLOW;' 'status |= Status::NONE;'
    unit_control atan2f-unit-nan atan2f::tests::the_zeros_the_infinities_and_the_nans_follow_the_rules src/atan2f/mod.rs 'return quieted_of_two32(y, x);' 'return quieted_of_two32(x, y);'
}
