# The controls of tanpi, sourced by check.sh (see tests/core-math/lib.sh for `control` and
# `unit_control`): each makes tanpi wrong in one way and requires the tests to fail. The code of the
# rounding decisions and of the arithmetic of the accurate paths is shared with sinpi (src/sinpi).
controls_tanpi() {
    # A table constant one ulp off: the table of tangents of the multiples of 1/64, the table of hard
    # cases, and the coefficients of the paths.
    control tanpi-table-ulp tanpi_matches_core_math src/tanpi/tables.rs 'b(0x3fa927278a3b1162)' 'b(0x3fa927278a3b1163)'
    control tanpi-database-table-ulp tanpi_matches_core_math src/tanpi/tables.rs 'b(0x3ca56a4aa740a5a7)' 'b(0x3ca56a4aa740a5a8)'
    control tanpi-sign-table-wrong tanpi_matches_core_math src/tanpi/mod.rs 'const S2: [f64; 2] = [b(0xbff0000000000000), b(0x3ff0000000000000)];' 'const S2: [f64; 2] = [b(0x3ff0000000000000), b(0x3ff0000000000000)];'
    control tanpi-accurate-table-ulp tanpi_matches_core_math src/tanpi/accurate.rs 'b(0x3ed4abbce625be53)' 'b(0x3ed4abbce625be54)'
    control tanpi-small-table-ulp tanpi_matches_core_math src/tanpi/small.rs 'b(0x4024abbce625be53), b(0xbcc05511c68476a8)' 'b(0x4024abbce625be54), b(0xbcc05511c68476a8)'
    control tanpi-split-fma tanpi_matches_core_math src/tanpi/mod.rs 'tl = (fma(ith, th, 1.0) + tl * ith) * ith;' 'tl = ((ith * th + 1.0) + tl * ith) * ith;'
    # The rounding decisions (the code is sinpi's, src/sinpi/mod.rs).
    control tanpi-upward-wrong-side modes::tanpi::upward_matches_core_math src/sinpi/mod.rs 'RoundingMode::Upward => i64::from(e_positive) * sign,' 'RoundingMode::Upward => i64::from(!e_positive) * sign,'
    control tanpi-downward-wrong-side modes::tanpi::downward_matches_core_math src/sinpi/mod.rs 'RoundingMode::Downward => i64::from(!e_positive) * -sign,' 'RoundingMode::Downward => i64::from(e_positive) * -sign,'
    control tanpi-toward-zero-wrong-side modes::tanpi::toward_zero_matches_core_math src/sinpi/mod.rs 'RoundingMode::TowardZero => -i64::from(s_positive != e_positive),' 'RoundingMode::TowardZero => -i64::from(s_positive == e_positive),'
    control tanpi-decide-threshold modes::tanpi::downward_matches_core_math src/sinpi/mod.rs 'let decides = e.abs() > eps && s.is_finite();' 'let decides = e.abs() > 0.0 && s.is_finite();'
    # The arithmetic of the accurate paths in the mode (src/sinpi/mod.rs), and the division in the mode.
    unit_control tanpi-refine-nearest tanpi::accurate::tests::refined_pair_matches_c_in_every_mode src/tanpi/accurate.rs 'let (th, tl) = accurate_pair::<R>(z, iq, ms);' 'let (th, tl) = accurate_pair::<crate::Nearest>(z, iq, ms);'
    control tanpi-plain-add modes::tanpi::upward_matches_core_math src/sinpi/mod.rs 'round_sum::<R>(a, b)' 'a + b'
    unit_control tanpi-division-wrong-side tanpi::tests::division_is_rounded_in_each_directed_mode src/rounding/divide.rs 'divide_exactly::<R>(a, b)' 'if R::MODE == RoundingMode::Upward { -divide_exactly::<R>(-a, b) } else { divide_exactly::<R>(a, b) }'
    unit_control tanpi-division-toward-zero tanpi::tests::division_is_rounded_in_each_directed_mode src/rounding/divide.rs 'divide_exactly::<R>(a, b)' 'if R::MODE == RoundingMode::TowardZero && q < 0.0 { divide_exactly::<crate::Downward>(a, b) } else { divide_exactly::<R>(a, b) }'
    control tanpi-division-plain modes::tanpi::upward_matches_core_math src/rounding/divide.rs 'divide_exactly::<R>(a, b)' 'q'
    # The last sum of each path as a plain sum, and the table of hard cases.
    control tanpi-large-plain-sum modes::tanpi::upward_matches_core_math src/tanpi/mod.rs 'return round_sum::<R>(nh, nl);' 'return nh + nl;'
    control tanpi-database-plain-sum modes::tanpi::upward_matches_core_math src/tanpi/accurate.rs 'return add::<R>(sgn * row[1], sgn * row[2]);' 'return sgn * row[1] + sgn * row[2];'
    control tanpi-database-never modes::tanpi::nearest_matches_core_math src/tanpi/mod.rs 'if er <= 12 || de > 102 {' 'if false {'
    # The tiny ranges: the product of the scaled range in a directed mode (which side the magnitude
    # rounds to) and the unscaled range's pair.
    control tanpi-tiny-plain-sum modes::tanpi::downward_matches_core_math src/tanpi/small.rs 'let v0b = add::<R>(v0b, tl);' 'let v0b = v0b + tl;'
    control tanpi-tiny-pair modes::tanpi::downward_matches_core_math src/tanpi/small.rs 'let (th, tl) = mulddd::<R>(pi0, pi1, x);' 'let (th, tl) = mulddd::<Nearest>(pi0, pi1, x);'
    # The exact results: the sign of the zero and of the infinity of the large arguments (|x| >= 2^46), of
    # the multiples of 1/128, the quarters, the integers of 2^53 and up, the infinity.
    control tanpi-large-infinity-sign modes::tanpi::nearest_matches_core_math src/tanpi/mod.rs 'let jq = (iq >> 5) as i64;' 'let jq = ((iq >> 5) as i64) ^ 2;'
    control tanpi-moderate-zero-sign modes::tanpi::downward_matches_core_math src/tanpi/mod.rs 'let jq = sm >> (s + 6);' 'let jq = (sm >> (s + 6)) ^ 2;'
    control tanpi-quarter-sign modes::tanpi::upward_matches_core_math src/tanpi/mod.rs 'return 1.0f64.copysign(x);' 'return -1.0f64.copysign(x);'
    control tanpi-three-quarters-sign modes::tanpi::downward_matches_core_math src/tanpi/mod.rs 'return -1.0f64.copysign(x);' 'return 1.0f64.copysign(x);'
    control tanpi-large-integer-bound modes::tanpi::toward_zero_matches_core_math src/tanpi/mod.rs 'if s > 6 {' 'if s > 5 {'
    control tanpi-infinity-not-nan modes::tanpi::upward_matches_core_math src/tanpi/mod.rs 'return DEFAULT_NAN; // x = Inf' 'return x; // x = Inf'
    # The exception flags of tanpi (src/tanpi/status.rs): invalid dropped, the zero, the integers, the
    # half-integers (division by zero) and the quarters wrong, the underflow threshold, a result that is
    # not tanpi_with's.
    control tanpi-status-infinity-not-invalid exception_status::tanpi::nearest_matches_core_math src/tanpi/status.rs 'if aix == 0x7ff0_0000_0000_0000 {' 'if aix == 0x7ff0_0000_0000_0001 {'
    control tanpi-status-invalid-dropped exception_status::tanpi::nearest_matches_core_math src/tanpi/status.rs 'if ix & (1 << 51) == 0 {' 'if ix & (1 << 51) == 2 {'
    control tanpi-status-zero-inexact exception_status::tanpi::nearest_matches_core_math src/tanpi/status.rs 'if aix == 0 || is_multiple_of(aix, Exact::Integer) {' 'if is_multiple_of(aix, Exact::Integer) {'
    control tanpi-status-integer-inexact exception_status::tanpi::nearest_matches_core_math src/tanpi/status.rs 'if aix == 0 || is_multiple_of(aix, Exact::Integer) {' 'if aix == 0 {'
    control tanpi-status-half-not-division-by-zero exception_status::tanpi::nearest_matches_core_math src/tanpi/status.rs 'return Status::DIVIDE_BY_ZERO;' 'return Status::INEXACT;'
    control tanpi-status-quarter-inexact exception_status::tanpi::downward_matches_core_math src/tanpi/status.rs 'if is_multiple_of(aix, Exact::OddQuarter) {' 'if false {'
    control tanpi-status-underflow-threshold exception_status::tanpi::upward_matches_core_math src/tanpi/status.rs '< 0x0010_0000_0000_0000 {' '< 0x0020_0000_0000_0000 {'
    control tanpi-status-wrong-result exception_status::tanpi::upward_matches_core_math src/tanpi/status.rs 'let result = tanpi_with::<R>(x);' 'let result = tanpi_with::<crate::Nearest>(x);'
    # The table of flags written from IEEE 754 (tests/support/tanpi_status.txt), wrong in one row.
    control tanpi-status-table-port tanpi::matches_the_table_in_toward_zero_mode tests/support/tanpi_status.txt 'half                 0x3fe0000000000000  Z   Z   Z   Z' 'half                 0x3fe0000000000000  Z   Z   Z   O' "table entries differ from IEEE 754" status_tables
    control tanpi-status-table-c exception_status::tanpi::core_math_c_raises_the_flags_of_ieee_754_on_the_table tests/support/tanpi_status.txt 'five-halves          0x4004000000000000  Z   Z   Z   Z' 'five-halves          0x4004000000000000  Z   Z   -   Z' "table entries differ from IEEE 754"
}
