# The controls of acospi, sourced by check.sh (see tests/core-math/lib.sh for `control` and
# `unit_control`): each makes acospi wrong in one way and requires the tests to fail. The arithmetic of
# its accurate path in a directed mode is that of sinpi (src/sinpi/mod.rs, with the division of
# src/rounding/divide.rs) and the rounding test is the shared `decide` (src/rounding/decide.rs), whose own
# controls (sin's and cos's) cover them; the ones here are those that acospi's inputs reach.
controls_acospi() {
    # A table constant changed: the polynomials of the fast path and of the accurate path, the error bounds,
    # the exceptions.
    control acospi-t2-table acospi_matches_core_math src/acospi/tables_t2_1.rs 'b(0xbf7202a33a27b15f)' 'b(0xbf7202a33a27b160)'
    control acospi-err-table acospi_matches_core_math src/acospi/tables_err.rs 'b(0x3c05500000000000)' 'b(0x3bd5500000000000)'
    control acospi-exception-key modes::acospi::nearest_matches_core_math src/acospi/accurate.rs 'if EXCEPTIONS[c][0] <= x {' 'if EXCEPTIONS[c][0] < x {'
    control acospi-t-table modes::acospi::nearest_matches_core_math src/acospi/tables_t_1.rs 'b(0xbfc557ad73dabcdf)' 'b(0xbfc557ad7bdabcdf)'
    control acospi-index-v-two modes::acospi::upward_matches_core_math src/acospi/mod.rs 'let i = if v == 2.0 {' 'let i = if false {'
    control acospi-index-192 modes::acospi::upward_matches_core_math src/acospi/mod.rs 'if i == 192 {' 'if false {'
    control acospi-negative-pi-lo modes::acospi::nearest_matches_core_math src/acospi/mod.rs 'dv = PI_LO + zl - dv;' 'dv = zl - dv;'
    control acospi-one-over-pi-low acospi_matches_core_math src/acospi/mod.rs 'b(0xbc76b01ec5417056)' 'b(0xbc76b01ec5417057)'
    # A fused multiply-add split into a multiplication and an addition.
    control acospi-split-fma-sqrt modes::acospi::upward_matches_core_math src/acospi/accurate.rs 'let e = -fm::<R>(h, h, -x);' 'let e = -(h * h - x);'
    # The rounding decisions of the directed modes (`decide`, with the error bound narrowed: a result the
    # bound does not settle is then taken as settled).
    control acospi-decide-narrow modes::acospi::upward_matches_core_math src/acospi/mod.rs 'decide::<R>(du, dv, err)' 'decide::<R>(du, dv, err * 0.001)'
    control acospi-decide-narrow-downward modes::acospi::downward_matches_core_math src/acospi/mod.rs 'decide::<R>(du, dv, err)' 'decide::<R>(du, dv, err * 0.0001)'
    control acospi-decide-narrow-toward-zero modes::acospi::toward_zero_matches_core_math src/acospi/mod.rs 'decide::<R>(du, dv, err)' 'decide::<R>(du, dv, err * 0.0001)'
    # The accurate path in a directed mode: a plain last sum and the nearest arithmetic.
    control acospi-accurate-plain-sum modes::acospi::upward_matches_core_math src/acospi/accurate.rs 'accurate_pair::<R>(x, i);' 'accurate_pair::<R>(x, i); return u + v;'
    control acospi-accurate-nearest-arithmetic modes::acospi::downward_matches_core_math src/acospi/accurate.rs 'let (u, v) = accurate_pair::<R>(x, i);' 'let (u, v) = accurate_pair::<crate::rounding::Nearest>(x, i);'
    # The exceptions of the accurate path and its tiny cutoff.
    control acospi-exception-del modes::acospi::upward_matches_core_math src/acospi/accurate.rs 'return round_sum::<R>(hi, hi * b(0x3c90000000000000) * del);' 'return round_sum::<R>(hi, hi * b(0x3c90000000000000) * -del);'
    control acospi-half-exception-sign modes::acospi::upward_matches_core_math src/acospi/accurate.rs 'return round_sum::<R>(b(0x3fba67c4d04a9236), -b(0x391edc5fcb35e5e3));' 'return round_sum::<R>(b(0x3fba67c4d04a9236), b(0x391edc5fcb35e5e3));'
    # The tiny argument: the C's fused multiply-add of a tail far below the gap, in the mode.
    control acospi-tiny-nearest-in-mode modes::acospi::downward_matches_core_math src/acospi/mod.rs 'return round_fma::<R>(-b(0x3c80000000000000), x, 0.5);' 'return fma(-b(0x3c80000000000000), x, 0.5);'
    control acospi-tiny-sign modes::acospi::upward_matches_core_math src/acospi/mod.rs 'return round_fma::<R>(-b(0x3c80000000000000), x, 0.5);' 'return round_fma::<R>(b(0x3c80000000000000), x, 0.5);'
    # Not controlled: the accurate path's own tiny case (`round_fma::<R>(x, -0.125, 0.5)`): the fast path answers every argument below
    # 0x1.921fb p-54 before it, so no input reaches it.
    # The NaN rule.
    unit_control acospi-nan-not-quieted acospi::tests::the_nan_rule src/acospi/mod.rs 'return quieted(x); // case x=nan' 'return x; // case x=nan'
    control acospi-nan-not-quieted-oracle modes::acospi::nearest_matches_core_math src/acospi/mod.rs 'return quieted(x); // case x=nan' 'return x; // case x=nan'
    unit_control acospi-invalid-not-default acospi::tests::the_nan_rule src/acospi/mod.rs 'DEFAULT_NAN // invalid operation' '-DEFAULT_NAN // invalid operation'
    # The exact results: acospi(1) = +0, acospi(-1) = 1.
    control acospi-one modes::acospi::nearest_matches_core_math src/acospi/mod.rs 'return if x > 0.0 { 0.0 } else { 1.0 };' 'return if x > 0.0 { 1.0 } else { 0.0 };'
    # The exception flags of acospi (src/acospi/status.rs).
    control acospi-status-domain-dropped exception_status::acospi::nearest_matches_core_math src/acospi/status.rs 'if aix > 0x3ff0_0000_0000_0000 {' 'if aix > 0x7ff0_0000_0000_0000 {'
    control acospi-status-one-inexact exception_status::acospi::upward_matches_core_math src/acospi/status.rs 'if aix == 0 || aix == 0x3ff0_0000_0000_0000 {' 'if aix == 0 {'
    control acospi-status-zero-inexact exception_status::acospi::downward_matches_core_math src/acospi/status.rs 'if aix == 0 || aix == 0x3ff0_0000_0000_0000 {' 'if aix == 0x3ff0_0000_0000_0000 {'
    control acospi-status-invalid-dropped exception_status::acospi::nearest_matches_core_math src/acospi/status.rs 'if ix & (1 << 51) == 0 {' 'if ix & (1 << 51) == 2 {'
    control acospi-status-wrong-result exception_status::acospi::upward_matches_core_math src/acospi/status.rs 'let result = acospi_with::<R>(x);' 'let result = acospi_with::<crate::Nearest>(x);'
    # The table of flags written from IEEE 754 (tests/support/acospi_status.txt), wrong in one row: the port's
    # test and the C's.
    control acospi-status-table-port acospi::matches_the_table_in_upward_mode tests/support/acospi_status.txt 'above-one            0x3ff0000000000001  I   I   I   I' 'above-one            0x3ff0000000000001  I   -   I   I' "table entries differ from IEEE 754" status_tables
    control acospi-status-table-c exception_status::acospi::core_math_c_raises_the_flags_of_ieee_754_on_the_table tests/support/acospi_status.txt 'signaling-nan        0x7ff4000000000000  I   I   I   I' 'signaling-nan        0x7ff4000000000000  I   I   -   I' "table entries differ from IEEE 754"
}
