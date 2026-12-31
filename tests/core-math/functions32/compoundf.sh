# The controls of compoundf, sourced by check.sh (see tests/core-math/functions32/atan2pif.sh for
# the generated ones, named `...-plain-up` and `...-plain-dn`, and for the rule that a mutation is
# a survivor only when both of them find no difference).
# Survivors of the survey (69 mutations, each run on the oracle's inputs and finding no difference):
#   compoundf-accurate-103-1-plain compoundf-accurate-104-1-plain compoundf-accurate-105-1-plain
#   compoundf-accurate-106-1-plain compoundf-accurate-108-1-plain compoundf-accurate-115-1-plain
#   compoundf-accurate-115-2-plain compoundf-accurate-119-1-plain compoundf-accurate-119-2-plain
#   compoundf-accurate-123-1-plain compoundf-accurate-123-2-plain compoundf-accurate-127-1-plain
#   compoundf-accurate-158-1-plain compoundf-accurate-161-1-plain compoundf-accurate-162-1-plain
#   compoundf-accurate-169-1-plain compoundf-accurate-173-1-plain compoundf-accurate-173-2-plain
#   compoundf-accurate-223-1-plain compoundf-accurate-223-2-plain compoundf-accurate-229-1-plain
#   compoundf-accurate-246-2-plain compoundf-accurate-249-2-plain compoundf-accurate-267-2-plain
#   compoundf-accurate-398-1-plain compoundf-accurate-45-1-plain compoundf-accurate-46-1-plain
#   compoundf-accurate-47-1-plain compoundf-accurate-53-1-plain compoundf-accurate-54-1-plain
#   compoundf-accurate-61-1-plain compoundf-accurate-68-1-plain compoundf-accurate-69-1-plain
#   compoundf-accurate-80-1-plain compoundf-accurate-86-1-plain compoundf-accurate-89-1-plain
#   compoundf-accurate-89-2-plain compoundf-accurate-93-1-plain compoundf-accurate-93-2-plain
#   compoundf-exp2-reduction-rounding compoundf-fast-error-bound compoundf-fast-underflow-guard
#   compoundf-mod-204-1-plain compoundf-mod-205-1-plain compoundf-mod-206-1-plain
#   compoundf-mod-207-1-plain compoundf-mod-208-1-plain compoundf-mod-209-1-plain
#   compoundf-mod-210-1-plain compoundf-mod-211-1-plain compoundf-mod-219-1-plain
#   compoundf-mod-227-1-plain compoundf-mod-230-1-plain compoundf-mod-232-1-plain
#   compoundf-mod-232-2-plain compoundf-mod-240-1-plain compoundf-mod-241-1-plain
#   compoundf-mod-242-1-plain compoundf-mod-243-1-plain compoundf-mod-256-1-plain
#   compoundf-mod-261-1-plain compoundf-mod-271-1-plain compoundf-mod-271-2-plain
#   compoundf-mod-297-1-plain compoundf-mod-298-1-plain compoundf-mod-303-1-plain
#   compoundf-overflow-threshold compoundf-status-conversion-dropped compoundf-underflow-threshold
# Each is a mutation that the oracle does not see, or sees only as a panic (compoundf-exp2-reduction-rounding indexes the
# # table out of range, which the controls do not accept as a failure), on the pairs it holds (12.7 million pairs and CORE-MATH's
# # worst cases). The plain ones make one emulated operation plain in both directed modes: the C's polynomials and its rounding
# # test are accurate to far more than one double rounding, and the accurate path compensates its own. The overflow and
# # underflow thresholds (128 and -150 of t) send a result a little inside the range to the fast path, which overflows or underflows
# # by itself; the error bound and the guard against underflow of the fast path matter only where the fast path is wrong or
# # defers to the accurate path, which gives the same float; compoundf-status-conversion-dropped needs a double within 2^-40 of an
# # overflow or underflow threshold. They stay emulated, as the rule of the brief requires (the emulation is the C's operation
# # under fesetround): a property of the C's design that the oracle cannot confirm for every pair, not a proof.

controls_compoundf() {
    control32 compoundf-lost-addend tables32::compoundf::matches_the_table_in_downward_mode src/compoundf/accurate.rs 'if x > 0.0 && x < f32::from_bits(0x2580_0000) {' 'if false {' 'table entries differ from IEEE 754' status_tables32
    control32 compoundf-lost-flag-check exception_status32::compoundf::core_math_c_raises_the_flags_of_ieee_754_on_the_table tests/oracle32/compare.rs 'row.values[column] != Some(result)' 'row.values[column] != Some(result ^ 1)' 'expected only missing inexact'
    control32 compoundf-exit-sentinel exception_status32::compoundf::core_math_c_raises_the_flags_of_ieee_754_on_the_table tests/oracle32/compare.rs 'const BAILED: u32 = 0x7fa0_dead;' 'const BAILED: u32 = 0x7fa0_deae;' 'expected a C exit'
    unit_control compoundf-unit-exact-root compoundf::tests::exact_roots_distinguish_squares_from_their_neighbors src/compoundf/accurate.rs '(s * s == m).then_some(s)' 'Some(s)'
    control32 compoundf-old-exactness-bounds tables32::compoundf::matches_the_table_in_nearest_mode src/compoundf/accurate.rs 'if !(-76..30).contains(&e) || x.abs() == f32::from_bits(0x2500_0000) {' 'if !(-76..=30).contains(&e) {' 'table entries differ from IEEE 754' status_tables32
    control32 compoundf-large-power-sign tables32::compoundf::matches_the_table_in_upward_mode src/compoundf/accurate.rs 'let value = power * if y > 0.0' 'let value = power * if y < 0.0' 'table entries differ from IEEE 754' status_tables32
    control32 compoundf-root-rounding tables32::compoundf::matches_the_table_in_upward_mode src/compoundf/accurate.rs 'let above = y > 0.0;' 'let above = y < 0.0;' 'table entries differ from IEEE 754' status_tables32
    control32 compoundf-inv-table modes32::compoundf::nearest_matches_core_math src/compoundf/tables.rs 'b(0x3ff5800000000000),' 'b(0x3ff5800000000001),'
    control32 compoundf-exp2-table modes32::compoundf::nearest_matches_core_math src/compoundf/tables.rs 'b(0x3fe8400000000000),' 'b(0x3fe8400000000001),'
    control32 compoundf-tiny-x-threshold modes32::compoundf::nearest_matches_core_math src/compoundf/mod.rs 'let l = if ax < 0x6200_0000 {' 'let l = if ax < 0x6100_0000 {'
    control32 compoundf-rounds-to-one-threshold modes32::compoundf::nearest_matches_core_math src/compoundf/mod.rs 'if tb << 1 <= 0x7cce_2a8e_d5e1_a9b2 {' 'if tb << 1 <= 0x7ccf_2a8e_d5e1_a9b2 {'
    control32 compoundf-rounds-to-one-sign modes32::compoundf::upward_matches_core_math src/compoundf/mod.rs 'add32::<R>(1.0, -tiny) // 1.0f - 0x1p-26f' 'add32::<R>(1.0, tiny)'
    control32 compoundf-fast-rounding-test modes32::compoundf::nearest_matches_core_math src/compoundf/mod.rs 'if lb != rb {' 'if false {'
    control32 compoundf-exact-flags-kept exception_status32::compoundf::nearest_matches_core_math src/compoundf/mod.rs 'if exact && !midpoint {' 'if false {'
    control32 compoundf-midpoint-ignored exception_status32::compoundf::upward_matches_core_math src/compoundf/mod.rs 'if exact && !midpoint {' 'if exact {'
    control32 compoundf-x-below-minus-one modes32::compoundf::nearest_matches_core_math src/compoundf/mod.rs 'if x < -1.0 {' 'if x < -2.0 {'
    control32 compoundf-wrong-function plain32::compoundf tests/oracle32/cases.rs 'port: Port32::Two(compoundf),' 'port: Port32::Two(libm::powf),'
    # The exception flags (the Flags recorded in src/compoundf/mod.rs and accurate.rs, and src/compoundf/status.rs).
    control32 compoundf-status-overflow-dropped exception_status32::compoundf::upward_matches_core_math src/compoundf/mod.rs 'flags.raise(Status::OVERFLOW | Status::INEXACT);' 'flags.raise(Status::INEXACT);'
    control32 compoundf-status-underflow-dropped exception_status32::compoundf::toward_zero_matches_core_math src/compoundf/mod.rs 'flags.raise(Status::UNDERFLOW | Status::INEXACT);' 'flags.raise(Status::INEXACT);'
    control32 compoundf-status-divide-by-zero-dropped exception_status32::compoundf::nearest_matches_core_math src/compoundf/mod.rs 'flags.raise(Status::DIVIDE_BY_ZERO);' 'flags.raise(Status::NONE);'
    control32 compoundf-status-wrong-result exception_status32::compoundf::upward_matches_core_math src/compoundf/status.rs 'let result = compoundf_in::<R, Status>(x, y, &mut flags);' 'let result = compoundf_in::<Nearest, Status>(x, y, &mut flags);'
    control32 compoundf-status-table-port tables32::compoundf::matches_the_table_in_nearest_mode tests/support/binary32/compoundf_status.txt 'minus-one-minus-three                    0xbf800000  0xc0400000  Z   Z   Z   Z' 'minus-one-minus-three                    0xbf800000  0xc0400000  -   Z   Z   Z' 'table entries differ from IEEE 754' status_tables32
    control32 compoundf-status-table-c exception_status32::compoundf::core_math_c_raises_the_flags_of_ieee_754_on_the_table tests/support/binary32/compoundf_status.txt 'minus-one-minus-three                    0xbf800000  0xc0400000  Z   Z   Z   Z' 'minus-one-minus-three                    0xbf800000  0xc0400000  Z   Z   Z   -' 'table entries differ from IEEE 754'
    control32 compoundf-status-table-mpfr exception_status32::compoundf::mpfr_raises_the_flags_of_ieee_754_on_the_table tests/support/binary32/compoundf_status.txt 'one-half                                 0x3f800000  0x3f000000  X   X   X   X' 'one-half                                 0x3f800000  0x3f000000  -   X   X   X' 'table entries differ from MPFR'
    # The unit tests of the module.
    unit_control compoundf-unit-results compoundf::tests::the_results_and_flags_in_each_mode_are_those_of_mpfr src/compoundf/tests.rs 'compoundf_status::<Upward>(x, y),' 'compoundf_status::<Nearest>(x, y),'
    unit_control compoundf-unit-flags compoundf::tests::the_results_and_flags_in_each_mode_are_those_of_mpfr src/compoundf/tests.rs '(16, Status::INEXACT),' '(16, Status::NONE),'
    control32 compoundf-rounds-to-one-plain modes32::compoundf::upward_matches_core_math src/compoundf/mod.rs 'add32::<R>(1.0, tiny)' '1.0 + tiny'
    control32 compoundf-one-sums-silent modes32::compoundf::nearest_matches_core_math src/compoundf/mod.rs 'return 1.0; // rule (a)' 'return 2.0;'
    control32 compoundf-status-rounds-to-one-inexact exception_status32::compoundf::nearest_matches_core_math src/compoundf/mod.rs 'let tiny = f32::from_bits(0x3280_0000); // 0x1p-26f' 'flags.clear(); let tiny = f32::from_bits(0x3280_0000);'
    # The emulated operations of the fast path and of the accurate path, each made plain.
    control32 compoundf-mod-272-1-plain-dn modes32::compoundf::downward_matches_core_math src/compoundf/mod.rs 'let (lb, rb) = (to_f32::<R>(low), to_f32::<R>(high));' 'let (lb, rb) = (((low) as f32), to_f32::<R>(high));'
    control32 compoundf-mod-272-2-plain-up modes32::compoundf::upward_matches_core_math src/compoundf/mod.rs 'let (lb, rb) = (to_f32::<R>(low), to_f32::<R>(high));' 'let (lb, rb) = (to_f32::<R>(low), ((high) as f32));'
    control32 compoundf-accurate-246-1-plain-up modes32::compoundf::upward_matches_core_math src/compoundf/accurate.rs 'let v = add::<R>(qh, sub::<R>(ql, err))' 'let v = (qh + sub::<R>(ql, err))'
    control32 compoundf-accurate-246-1-plain-dn modes32::compoundf::downward_matches_core_math src/compoundf/accurate.rs 'let v = add::<R>(qh, sub::<R>(ql, err))' 'let v = (qh + sub::<R>(ql, err))'
    control32 compoundf-accurate-249-1-plain-up modes32::compoundf::upward_matches_core_math src/compoundf/accurate.rs 'let wf = add::<R>(qh, add::<R>(ql, err));' 'let wf = (qh + add::<R>(ql, err));'
    control32 compoundf-accurate-263-1-plain-dn modes32::compoundf::downward_matches_core_math src/compoundf/accurate.rs 'return to_f32::<R>(chosen);' 'return ((chosen) as f32);'
    control32 compoundf-accurate-267-1-plain-up modes32::compoundf::upward_matches_core_math src/compoundf/accurate.rs 'let (left, right) = (to_f32::<R>(vf), to_f32::<R>(wf));' 'let (left, right) = (((vf) as f32), to_f32::<R>(wf));'
    control32 compoundf-accurate-267-1-plain-dn modes32::compoundf::downward_matches_core_math src/compoundf/accurate.rs 'let (left, right) = (to_f32::<R>(vf), to_f32::<R>(wf));' 'let (left, right) = (((vf) as f32), to_f32::<R>(wf));'
    control32 compoundf-accurate-274-1-plain-up modes32::compoundf::upward_matches_core_math src/compoundf/accurate.rs 'let mut v = add::<R>(qh, ql).to_bits();' 'let mut v = (qh + ql).to_bits();'
    control32 compoundf-accurate-274-1-plain-dn modes32::compoundf::downward_matches_core_math src/compoundf/accurate.rs 'let mut v = add::<R>(qh, ql).to_bits();' 'let mut v = (qh + ql).to_bits();'
    control32 compoundf-accurate-289-1-plain-up modes32::compoundf::upward_matches_core_math src/compoundf/accurate.rs 'to_f32::<R>(v)' '((v) as f32)'
    control32 compoundf-accurate-289-1-plain-dn modes32::compoundf::downward_matches_core_math src/compoundf/accurate.rs 'to_f32::<R>(v)' '((v) as f32)'
}
