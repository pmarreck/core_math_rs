# The controls of cospi, sourced by check.sh (see tests/core-math/lib.sh for `control` and
# `unit_control`): each makes cospi wrong in one way and requires the tests to fail. The code of the
# rounding decisions and of the arithmetic of the accurate paths is shared with sinpi (src/sinpi), so
# its controls here are those that cospi's own inputs reach.
controls_cospi() {
    # A table constant one ulp off, in the tables of the fast path and of the accurate paths.
    control cospi-table-ulp cospi_matches_core_math src/cospi/tables.rs 'b(0x3fa91f6600000000)' 'b(0x3fa91f6600000001)'
    control cospi-sm-table-ulp cospi_matches_core_math src/cospi/tables.rs 'b(0x3f6921f800000000)' 'b(0x3f6921f800000001)'
    control cospi-cm-table-ulp cospi_matches_core_math src/cospi/tables.rs 'b(0x3feffff620000000)' 'b(0x3feffff620000001)'
    control cospi-refine-table-ulp cospi_matches_core_math src/cospi/tables.rs 'b(0x3fb917a6bc29b42c)' 'b(0x3fb917a6bc29b42d)'
    control cospi-zero-table-ulp cospi_matches_core_math src/cospi/refine.rs 'b(0xc013bd3cc9be45de)' 'b(0xc013bd3cc9be45df)'
    control cospi-refine-poly-table-ulp cospi_matches_core_math src/cospi/refine.rs 'b(0xbe94abbce625be53)' 'b(0xbe94abbce625be54)'
    control cospi-split-fma-zero cospi_matches_core_math src/cospi/refine.rs 'let dx2 = fm::<R>(x, x, -x2);' 'let dx2 = x * x - x2;'
    # The rounding decisions (the code is sinpi's, src/sinpi/mod.rs): each made wrong in one directed mode
    # must be caught by cospi_with in that mode.
    control cospi-upward-wrong-side modes::cospi::upward_matches_core_math src/sinpi/mod.rs 'RoundingMode::Upward => i64::from(e_positive) * sign,' 'RoundingMode::Upward => i64::from(!e_positive) * sign,'
    control cospi-downward-wrong-side modes::cospi::downward_matches_core_math src/sinpi/mod.rs 'RoundingMode::Downward => i64::from(!e_positive) * -sign,' 'RoundingMode::Downward => i64::from(e_positive) * -sign,'
    control cospi-toward-zero-wrong-side modes::cospi::toward_zero_matches_core_math src/sinpi/mod.rs 'RoundingMode::TowardZero => -i64::from(s_positive != e_positive),' 'RoundingMode::TowardZero => -i64::from(s_positive == e_positive),'
    control cospi-decide-threshold modes::cospi::downward_matches_core_math src/sinpi/mod.rs 'let decides = e.abs() > eps && s.is_finite();' 'let decides = e.abs() > 0.0 && s.is_finite();'
    # The arithmetic of the accurate paths in the mode (src/sinpi/mod.rs): the inputs where cospi's
    # accurate path decides a result within 2^-100 of a double need each operation rounded as the C's.
    control cospi-plain-add modes::cospi::downward_matches_core_math src/sinpi/mod.rs 'round_sum::<R>(a, b)' 'a + b'
    # The last sum of each path as a plain sum.
    control cospi-large-plain-sum modes::cospi::upward_matches_core_math src/cospi/mod.rs 'return round_sum::<R>(sh, sl);' 'return sh + sl;'
    control cospi-zero-plain-sum modes::cospi::downward_matches_core_math src/cospi/refine.rs 'round_sum::<R>(y0, y1)' 'y0 + y1'
    control cospi-refine-plain-sum modes::cospi::upward_matches_core_math src/sinpi/refine.rs 'return round_sum::<R>(tsh, tsl);' 'return tsh + tsl;'
    # The accurate path's arithmetic in the mode, for the results within 2^-80 of a double (two worst cases
    # of cospi): the last sum there, and the settled test taking those results as settled.
    control cospi-refine-slow-plain-sum modes::cospi::downward_matches_core_math src/sinpi/refine.rs 'add::<R>(tsh, tsl)' 'tsh + tsl'
    control cospi-refine-unsettled-accepted modes::cospi::downward_matches_core_math src/sinpi/refine.rs 'pub(crate) fn settled(th: f64, tl: f64) -> bool {' 'pub(crate) fn settled(th: f64, tl: f64) -> bool {
    if th != 0.0 {
        return true;
    }'
    control cospi-database-plain-sum modes::cospi::upward_matches_core_math src/sinpi/refine.rs 'return add::<R>(sgn * dr, sgn * dd);' 'return sgn * dr + sgn * dd;'
    # The tiny range (cospi rounds to 1 - 2^-55): the sum made as 1.
    control cospi-tiny-as-one modes::cospi::downward_matches_core_math src/cospi/mod.rs 'return round_sum::<R>(1.0, -b(0x3c80000000000000)); // 1 - 2^-55' 'return 1.0;'
    # The exact results: +-1 at the integers, +0 at the half-integers of 2^41 and up, the integers of
    # 2^52 and up, the zero and the infinity.
    control cospi-integer-sign modes::cospi::nearest_matches_core_math src/cospi/mod.rs 'return if t != 0 { -1.0 } else { 1.0 };' 'return if t != 0 { 1.0 } else { -1.0 };'
    control cospi-large-half-integer-not-zero modes::cospi::upward_matches_core_math src/cospi/mod.rs 'if iq & 2047 == 0 {' 'if iq & 2047 == 1 {'
    control cospi-large-integer-bound modes::cospi::downward_matches_core_math src/cospi/mod.rs 'if s > 11 {' 'if s > 10 {'
    control cospi-zero-not-one modes::cospi::downward_matches_core_math src/cospi/mod.rs 'if ax == 0 {' 'if ix == 0 {'
    control cospi-infinity-not-nan modes::cospi::upward_matches_core_math src/cospi/mod.rs 'return DEFAULT_NAN;' 'return x;'
    # The exception flags of cospi (src/cospi/status.rs), as for sinpi: invalid dropped, the zero and the
    # exact results taken as inexact, a result that is not cospi_with's.
    control cospi-status-infinity-not-invalid exception_status::cospi::nearest_matches_core_math src/cospi/status.rs 'if aix == 0x7ff0_0000_0000_0000 {' 'if aix == 0x7ff0_0000_0000_0001 {'
    control cospi-status-invalid-dropped exception_status::cospi::nearest_matches_core_math src/cospi/status.rs 'if ix & (1 << 51) == 0 {' 'if ix & (1 << 51) == 2 {'
    control cospi-status-zero-inexact exception_status::cospi::nearest_matches_core_math src/cospi/status.rs 'if aix == 0 || is_half_multiple(aix) {' 'if is_half_multiple(aix) {'
    control cospi-status-exact-inexact exception_status::cospi::nearest_matches_core_math src/cospi/status.rs 'if aix == 0 || is_half_multiple(aix) {' 'if aix == 0 {'
    control cospi-status-underflow exception_status::cospi::upward_matches_core_math src/cospi/status.rs '    Status::INEXACT' '    Status::INEXACT | Status::UNDERFLOW'
    control cospi-status-wrong-result exception_status::cospi::upward_matches_core_math src/cospi/status.rs 'let result = cospi_with::<R>(x);' 'let result = cospi_with::<crate::Nearest>(x);'
    # The table of flags written from IEEE 754 (tests/support/cospi_status.txt), wrong in one row.
    control cospi-status-table-port cospi::matches_the_table_in_upward_mode tests/support/cospi_status.txt 'three-halves         0x3ff8000000000000  -   -   -   -' 'three-halves         0x3ff8000000000000  -   X   -   -' "table entries differ from IEEE 754" status_tables
    control cospi-status-table-c exception_status::cospi::core_math_c_raises_the_flags_of_ieee_754_on_the_table tests/support/cospi_status.txt 'signaling-nan        0x7ff4000000000000  I   I   I   I' 'signaling-nan        0x7ff4000000000000  I   I   -   I' "table entries differ from IEEE 754"
}
