# The controls of powf, sourced by check.sh (see tests/core-math/functions32/atan2pif.sh for the
# generated ones, named `...-plain-up` and `...-plain-dn`, and for the rule that a mutation is
# a survivor only when both of them find no difference).
# Survivors of the survey (51 mutations, each run on the oracle's inputs and finding no difference):
#   powf-accurate-182-1-plain powf-accurate-183-1-plain powf-accurate-184-1-plain
#   powf-accurate-185-1-plain powf-accurate-185-2-plain powf-accurate-190-1-plain
#   powf-accurate-191-1-plain powf-accurate-192-1-plain powf-accurate-192-2-plain
#   powf-accurate-192-3-plain powf-accurate-194-1-plain powf-mod-265-1-plain powf-mod-266-1-plain
#   powf-mod-267-1-plain powf-mod-268-1-plain powf-mod-268-2-plain powf-mod-269-1-plain
#   powf-mod-269-2-plain powf-mod-270-1-plain powf-mod-270-2-plain powf-mod-271-1-plain
#   powf-mod-271-2-plain powf-mod-272-1-plain powf-mod-272-2-plain powf-mod-273-1-plain
#   powf-mod-273-2-plain powf-mod-274-1-plain powf-mod-274-2-plain powf-mod-275-1-plain
#   powf-mod-275-2-plain powf-mod-278-1-plain powf-mod-278-2-plain powf-mod-279-1-plain
#   powf-mod-279-2-plain powf-mod-297-1-plain powf-mod-297-2-plain powf-mod-303-1-plain
#   powf-mod-304-1-plain powf-mod-304-2-plain powf-mod-305-1-plain powf-mod-305-2-plain
#   powf-mod-306-1-plain powf-mod-306-2-plain powf-mod-307-1-plain powf-mod-307-2-plain
#   powf-mod-307-3-plain powf-mod-307-4-plain powf-mod-308-1-plain powf-mod-309-1-plain
#   powf-mod-309-2-plain powf-tiny-threshold
# Each is a mutation that the oracle does not see, on the pairs it holds (12.7 million pairs and CORE-MATH's worst cases):
# # the plain ones make one emulated operation of the fast or accurate path plain in both directed modes (the C's
# # polynomial and its test band are accurate to far more than one double rounding, and the accurate path compensates
# # its own), and powf-tiny-threshold moves the |z| < 2^-26 shortcut to 2^-25, where the shortcut and the main path give
# # the same float. They stay emulated, as the rule of the brief requires (the emulation is the C's operation under
# # fesetround): a property of the C's design that the oracle cannot confirm for every pair, not a proof. Lines of the C
# # repeated in the same file (so that no control can name them alone) have no plain control.

controls_powf() {
    unit_control powf-unit-exact-root powf::tests::exact_roots_distinguish_squares_from_their_neighbors src/powf/accurate.rs '(s * s == m).then_some(s)' 'Some(s)'
    control32 powf-table-coefficient modes32::powf::nearest_matches_core_math src/powf/tables.rs 'b(0x3fee1e1e1e1e0000),' 'b(0x3fee1e1e1e1e0001),'
    control32 powf-accurate-table-coefficient modes32::powf::nearest_matches_core_math src/powf/tables.rs '[b(0xbfcfc00000000000), b(0x3f1f4a37fe0fa46f)],' '[b(0xbfcfc00000000000), b(0x3f2f4a37fe0fa46f)],'
    control32 powf-overflow-threshold modes32::powf::nearest_matches_core_math src/powf/mod.rs 'if z > 2048.0 {' 'if z > 2047.0 {'
    control32 powf-underflow-threshold modes32::powf::nearest_matches_core_math src/powf/mod.rs 'if z < -2400.0 {' 'if z < -2399.0 {'
    control32 powf-test-band modes32::powf::nearest_matches_core_math src/powf/mod.rs 'const OFF: u64 = 468;' 'const OFF: u64 = 0;'
    control32 powf-test-band-skipped modes32::powf::nearest_matches_core_math src/powf/mod.rs 'if (rr.to_bits().wrapping_add(OFF) & 0xfff_ffff) <= 2 * OFF {' 'if false {'
    control32 powf-negative-odd modes32::powf::nearest_matches_core_math src/powf/mod.rs 'let rr = if xsgn && isodd(y0) { -rr } else { rr };' 'let rr = rr;'
    control32 powf-overflow-sign modes32::powf::nearest_matches_core_math src/powf/mod.rs 'return mul32::<R>(if isodd(y0) { big.copysign(x0) } else { big }, big);' 'return mul32::<R>(big, big);'
    control32 powf-underflow-sign modes32::powf::nearest_matches_core_math src/powf/mod.rs 'return mul32::<R>(if isodd(y0) { small.copysign(x0) } else { small }, small);' 'return mul32::<R>(small, small);'
    control32 powf-minus-one-integer modes32::powf::nearest_matches_core_math src/powf/mod.rs 'return Some(if isodd(y0) { x0 } else { -x0 });' 'return Some(x0);'
    control32 powf-one-power-silent modes32::powf::nearest_matches_core_math src/powf/mod.rs 'return Some(1.0);' 'return Some(2.0);'
    control32 powf-wrong-function plain32::powf tests/oracle32/cases.rs 'port: Port32::Two(powf),' 'port: Port32::Two(libm::powf),'
    # The exception flags (the Flags recorded in src/powf/mod.rs and src/powf/accurate.rs, and src/powf/status.rs).
    control32 powf-status-overflow-dropped exception_status32::powf::upward_matches_core_math src/powf/mod.rs 'flags.raise(Status::OVERFLOW | Status::INEXACT);' 'flags.raise(Status::INEXACT);'
    control32 powf-status-underflow-dropped exception_status32::powf::toward_zero_matches_core_math src/powf/mod.rs 'flags.raise(Status::UNDERFLOW | Status::INEXACT);' 'flags.raise(Status::INEXACT);'
    control32 powf-status-conversion-dropped exception_status32::powf::nearest_matches_core_math src/powf/mod.rs 'flags.raise(Status::INEXACT | convert_flags::<R>(rr));' 'flags.raise(Status::INEXACT);'
    control32 powf-status-wrong-result exception_status32::powf::upward_matches_core_math src/powf/status.rs 'let result = powf_in::<R, Status>(x, y, &mut flags);' 'let result = powf_in::<Nearest, Status>(x, y, &mut flags);'
    control32 powf-status-table-port tables32::powf::matches_the_table_in_nearest_mode tests/support/binary32/powf_status.txt 'minus-one-half                           0xbf800000  0x3f000000  I   I   I   I' 'minus-one-half                           0xbf800000  0x3f000000  -   I   I   I' 'table entries differ from IEEE 754' status_tables32
    control32 powf-status-table-c exception_status32::powf::core_math_c_raises_the_flags_of_ieee_754_on_the_table tests/support/binary32/powf_status.txt 'minus-one-half                           0xbf800000  0x3f000000  I   I   I   I' 'minus-one-half                           0xbf800000  0x3f000000  -   I   I   I' 'table entries differ from IEEE 754'
    control32 powf-status-table-mpfr exception_status32::powf::mpfr_raises_the_flags_of_ieee_754_on_the_table tests/support/binary32/powf_status.txt 'minus-one-half                           0xbf800000  0x3f000000  I   I   I   I' 'minus-one-half                           0xbf800000  0x3f000000  -   I   I   I' 'table entries differ from MPFR'
    # The unit tests of the module.
    unit_control powf-unit-results powf::tests::the_results_and_flags_in_each_mode_are_those_of_mpfr src/powf/tests.rs 'powf_status::<Upward>(x, y),' 'powf_status::<Nearest>(x, y),'
    control32 powf-status-tiny-inexact-dropped exception_status32::powf::nearest_matches_core_math src/powf/mod.rs 'return to_f32::<R>(add::<R>(1.0, z));' 'flags.clear(); return to_f32::<R>(add::<R>(1.0, z));'
    unit_control powf-unit-flags powf::tests::the_results_and_flags_in_each_mode_are_those_of_mpfr src/powf/mod.rs 'flags.raise(Status::INEXACT | convert_flags::<R>(rr));' 'flags.raise(Status::INEXACT);'
    # The emulated operations of the fast path and of the accurate path, each made plain.
    control32 powf-mod-294-1-plain-up modes32::powf::upward_matches_core_math src/powf/mod.rs 'return to_f32::<R>(add::<R>(1.0, z));' 'return ((add::<R>(1.0, z)) as f32);'
    control32 powf-mod-294-1-plain-dn modes32::powf::downward_matches_core_math src/powf/mod.rs 'return to_f32::<R>(add::<R>(1.0, z));' 'return ((add::<R>(1.0, z)) as f32);'
    control32 powf-mod-294-2-plain-up modes32::powf::upward_matches_core_math src/powf/mod.rs 'return to_f32::<R>(add::<R>(1.0, z));' 'return to_f32::<R>((1.0 + z));'
    control32 powf-mod-294-2-plain-dn modes32::powf::downward_matches_core_math src/powf/mod.rs 'return to_f32::<R>(add::<R>(1.0, z));' 'return to_f32::<R>((1.0 + z));'
    control32 powf-mod-319-1-plain-up modes32::powf::upward_matches_core_math src/powf/mod.rs 'to_f32::<R>(rr)' '((rr) as f32)'
    control32 powf-mod-319-1-plain-dn modes32::powf::downward_matches_core_math src/powf/mod.rs 'to_f32::<R>(rr)' '((rr) as f32)'
    control32 powf-accurate-220-1-plain-up modes32::powf::upward_matches_core_math src/powf/accurate.rs 'to_f32::<R>(eh)' '((eh) as f32)'
    control32 powf-accurate-220-1-plain-dn modes32::powf::downward_matches_core_math src/powf/accurate.rs 'to_f32::<R>(eh)' '((eh) as f32)'
}
