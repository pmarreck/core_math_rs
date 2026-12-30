# The controls of sinpi, sourced by check.sh (see tests/core-math/lib.sh for `control` and
# `unit_control`): each makes sinpi wrong in one way and requires the tests to fail.
controls_sinpi() {
    unit_control sinpi-quadrant-fold sinpi::sincosn::every_quadrant_and_table_endpoint src/sinpi/sincosn.rs '2048 - t' '2047 - t'
    # A table constant one ulp off (a high part, which the fast path reads, and the tables of the
    # accurate paths), and each fused multiply-add of the fast paths replaced by a product and a sum.
    control sinpi-table-ulp sinpi_matches_core_math src/sinpi/tables.rs 'b(0x3fa91f6600000000)' 'b(0x3fa91f6600000001)'
    control sinpi-sm-table-ulp sinpi_matches_core_math src/sinpi/tables.rs 'b(0x3f6921f800000000)' 'b(0x3f6921f800000001)'
    control sinpi-cm-table-ulp sinpi_matches_core_math src/sinpi/tables.rs 'b(0x3feffff620000000)' 'b(0x3feffff620000001)'
    control sinpi-refine-table-ulp sinpi_matches_core_math src/sinpi/tables.rs 'b(0x3fb917a6bc29b42c)' 'b(0x3fb917a6bc29b42d)'
    control sinpi-zero-table-ulp sinpi_matches_core_math src/sinpi/refine.rs 'b(0xc014abbce625be53)' 'b(0xc014abbce625be54)'
    control sinpi-refine-poly-table-ulp sinpi_matches_core_math src/sinpi/refine.rs 'b(0xbe94abbce625be53)' 'b(0xbe94abbce625be54)'
    control sinpi-split-fma-small sinpi_matches_core_math src/sinpi/mod.rs 'let mut zl = fma(ph, x, -zh) + pl * x;' 'let mut zl = (ph * x - zh) + pl * x;'
    control sinpi-split-fma-zero sinpi_matches_core_math src/sinpi/refine.rs 'let y0l = fm::<R>(pi0, x, -y0);' 'let y0l = pi0 * x - y0;'
    # The rounding modes of sinpi (src/sinpi/mod.rs): each decision made wrong in one directed mode must
    # be caught by sinpi_with in that mode against the C run under fesetround. The step from the
    # nearest double toward the side of the error, in each mode.
    control sinpi-upward-wrong-side modes::sinpi::upward_matches_core_math src/sinpi/mod.rs 'RoundingMode::Upward => i64::from(e_positive) * sign,' 'RoundingMode::Upward => i64::from(!e_positive) * sign,'
    control sinpi-downward-wrong-side modes::sinpi::downward_matches_core_math src/sinpi/mod.rs 'RoundingMode::Downward => i64::from(!e_positive) * -sign,' 'RoundingMode::Downward => i64::from(e_positive) * -sign,'
    control sinpi-toward-zero-wrong-side modes::sinpi::toward_zero_matches_core_math src/sinpi/mod.rs 'RoundingMode::TowardZero => -i64::from(s_positive != e_positive),' 'RoundingMode::TowardZero => -i64::from(s_positive == e_positive),'
    # The fast rounding test of a directed mode (`scaled_test`, src/sinpi/mod.rs): the direction of its half gap
    # in downward and toward zero, and its check that the result has the exponent and sign of fh and is not a
    # power of two.
    control sinpi-scaled-downward-wrong-way modes::sinpi::downward_matches_core_math src/sinpi/mod.rs 'RoundingMode::Downward => f64::from_bits(half_gap | SIGN),' 'RoundingMode::Downward => f64::from_bits(half_gap),'
    control sinpi-scaled-toward-zero-wrong-sign modes::sinpi::toward_zero_matches_core_math src/sinpi/mod.rs '_ => f64::from_bits(half_gap | (!bits & SIGN)),' '_ => f64::from_bits(half_gap | SIGN),'
    control sinpi-scaled-no-field-check modes::sinpi::upward_matches_core_math src/sinpi/mod.rs 'if ub == lb && field < MANTISSA {' 'if ub == lb {'
    # A fast path that decides within eps of a double (the accurate path's cases).
    control sinpi-decide-threshold modes::sinpi::downward_matches_core_math src/sinpi/mod.rs 'let decides = e.abs() > eps && s.is_finite();' 'let decides = e.abs() > 0.0 && s.is_finite();'
    # The last sum of each path as a plain sum: the large arguments, the small range, the accurate
    # paths, and the arithmetic of the accurate paths (the sums of the mode).
    control sinpi-large-plain-sum modes::sinpi::upward_matches_core_math src/sinpi/mod.rs 'return round_sum::<R>(sh, sl);' 'return sh + sl;'
    control sinpi-small-plain-sum modes::sinpi::downward_matches_core_math src/sinpi/mod.rs 'return round_sum::<R>(zh, zl);' 'return zh + zl;'
    control sinpi-refine-plain-sum modes::sinpi::upward_matches_core_math src/sinpi/refine.rs 'return round_sum::<R>(tsh, tsl);' 'return tsh + tsl;'
    control sinpi-zero-plain-sum modes::sinpi::downward_matches_core_math src/sinpi/refine.rs 'round_sum::<R>(y0, y1)' 'y0 + y1'
    control sinpi-database-plain-sum modes::sinpi::upward_matches_core_math src/sinpi/refine.rs 'return add::<R>(sgn * dr, sgn * dd);' 'return sgn * dr + sgn * dd;'
    # The arithmetic of the accurate paths in the mode (src/sinpi/mod.rs), against exact integer arithmetic
    # in a unit test: each operation as the plain operation of round-to-nearest.
    unit_control sinpi-plain-add sinpi::tests::the_operations_round_in_each_directed_mode src/sinpi/mod.rs 'round_sum::<R>(a, b)' 'a + b'
    unit_control sinpi-plain-sub sinpi::tests::the_operations_round_in_each_directed_mode src/sinpi/mod.rs 'round_sum::<R>(a, -b)' 'a - b'
    unit_control sinpi-plain-mul sinpi::tests::the_operations_round_in_each_directed_mode src/sinpi/mod.rs 'round_product::<R>(a, b)' 'a * b'
    unit_control sinpi-plain-fma sinpi::tests::the_operations_round_in_each_directed_mode src/sinpi/mod.rs 'round_fma::<R>(a, b, c)' 'fma(a, b, c)'
    # scaled_test, the fused form of round_pair_scaled's test (tests/proofs/scaled_test_MODE.smt2): the widening to 2 eps
    # (w = 2) at 1.25 eps, and the check on eps and on fh's exponent field dropped.
    unit_control sinpi-scaled-widening-narrow proof_vectors::scaled::the_scaled_test_vectors_are_what_the_code_computes src/sinpi/mod.rs 'let w = b(0x4000000000000000); // 2' 'let w = b(0x3ff4000000000000); // 1.25'
    unit_control sinpi-scaled-eps-unchecked sinpi::tests::scaled_test_checks_eps_at_four_units src/sinpi/mod.rs '&& eps >= ULPS * f64::from_bits(s.to_bits() & EXPONENT)' ''
    unit_control sinpi-scaled-field-unchecked sinpi::tests::scaled_test_gives_only_the_c_tests_result src/sinpi/mod.rs 'bits & EXPONENT >= MIN_FIELD &&' ''
    # The tiny range (|x| < 2^-960): the sum of the scaled pair, the nearest formula, and the
    # subnormal results in a directed mode (which side the magnitude rounds to, the ceiling
    # and the floor of the pair).
    control sinpi-tiny-plain-sum modes::sinpi::upward_matches_core_math src/sinpi/mod.rs 'return round_sum::<R>(zh, zl) * b(0x3950000000000000);' 'return (zh + zl) * b(0x3950000000000000);'
    control sinpi-tiny-no-correction sinpi_matches_core_math src/sinpi/mod.rs 'return fma((zh - rt) + zl, b(0x3950000000000000), rs);' 'return rs;'
    control sinpi-tiny-upward-wrong-side modes::sinpi::upward_matches_core_math src/sinpi/mod.rs 'RoundingMode::Upward => !negative,' 'RoundingMode::Upward => negative,'
    control sinpi-tiny-downward-wrong-side modes::sinpi::downward_matches_core_math src/sinpi/mod.rs 'RoundingMode::Downward => negative,' 'RoundingMode::Downward => !negative,'
    unit_control sinpi-tiny-ceiling-of-exact sinpi::tests::round_to_grid_is_the_floor_and_the_ceiling src/sinpi/mod.rs 'if fa == 0.0 && bb == 0.0 {' 'if fa == 0.0 && bb == 1.0 {'
    unit_control sinpi-tiny-floor-below sinpi::tests::round_to_grid_is_the_floor_and_the_ceiling src/sinpi/mod.rs 'if bb >= 1.0 - fa { f + 1.0 } else { f }' 'if bb >= 1.0 - fa { f + 1.0 } else { f + 1.0 }'
    unit_control sinpi-tiny-negative-tail-floor sinpi::tests::round_to_grid_is_the_floor_and_the_ceiling src/sinpi/mod.rs '} else if fa >= -bb {' '} else if fa > -bb {'
    # The exact results: the sign of the zero of an integer, the sign of +-1 at a half-integer, the
    # integers of 2^52 and up, the zero and the infinity.
    control sinpi-integer-unsigned-zero modes::sinpi::nearest_matches_core_math src/sinpi/mod.rs 'return 0.0f64.copysign(x); // x is an integer' 'return 0.0; // x is an integer'
    control sinpi-half-integer-sign modes::sinpi::upward_matches_core_math src/sinpi/mod.rs 'return if t == 0 {' 'return if t != 0 {'
    control sinpi-large-integer-bound modes::sinpi::downward_matches_core_math src/sinpi/mod.rs 'if s > 10 {' 'if s > 9 {'
    control sinpi-zero-not-itself modes::sinpi::nearest_matches_core_math src/sinpi/mod.rs 'if ax == 0 {' 'if ix == 0 {'
    control sinpi-infinity-not-nan modes::sinpi::upward_matches_core_math src/sinpi/mod.rs 'return DEFAULT_NAN;' 'return x;'
    # The exception flags of sinpi (src/sinpi/status.rs): each decision made wrong in one mode must be
    # caught by the comparison with the flags the C raises under fesetround of that mode. Invalid
    # dropped for an infinity and for a signaling NaN, the zero taken as inexact, the exact integers
    # and half-integers taken as inexact, the underflow threshold moved up, underflow decided from the
    # argument (a subnormal that is not tiny), and a result that is not sinpi_with's.
    control sinpi-status-infinity-not-invalid exception_status::sinpi::nearest_matches_core_math src/sinpi/status.rs 'if aix == 0x7ff0_0000_0000_0000 {' 'if aix == 0x7ff0_0000_0000_0001 {'
    control sinpi-status-invalid-dropped exception_status::sinpi::nearest_matches_core_math src/sinpi/status.rs 'if ix & (1 << 51) == 0 {' 'if ix & (1 << 51) == 2 {'
    control sinpi-status-zero-inexact exception_status::sinpi::nearest_matches_core_math src/sinpi/status.rs 'if aix == 0 || is_half_multiple(aix) {' 'if is_half_multiple(aix) {'
    control sinpi-status-exact-inexact exception_status::sinpi::nearest_matches_core_math src/sinpi/status.rs 'if aix == 0 || is_half_multiple(aix) {' 'if aix == 0 {'
    control sinpi-status-underflow-threshold exception_status::sinpi::upward_matches_core_math src/sinpi/status.rs '< 0x0010_0000_0000_0000 {' '< 0x0020_0000_0000_0000 {'
    control sinpi-status-underflow-from-argument exception_status::sinpi::downward_matches_core_math src/sinpi/status.rs 'if result.to_bits() & (!0u64 >> 1) < 0x0010_0000_0000_0000 {' 'if aix < 0x0010_0000_0000_0000 {'
    control sinpi-status-wrong-result exception_status::sinpi::upward_matches_core_math src/sinpi/status.rs 'let result = sinpi_with::<R>(x);' 'let result = sinpi_with::<crate::Nearest>(x);'
    # The table of flags written from IEEE 754 (tests/support/sinpi_status.txt), wrong in one row: both the
    # port's test and the C's comparison with the table must fail.
    control sinpi-status-table-port sinpi::matches_the_table_in_downward_mode tests/support/sinpi_status.txt 'last-tiny            0x000517cc1b727220  UX  UX  UX  UX' 'last-tiny            0x000517cc1b727220  UX  UX  X   UX' "table entries differ from IEEE 754" status_tables
    control sinpi-status-table-c exception_status::sinpi::core_math_c_raises_the_flags_of_ieee_754_on_the_table tests/support/sinpi_status.txt 'signaling-nan        0x7ff4000000000000  I   I   I   I' 'signaling-nan        0x7ff4000000000000  I   I   -   I' "table entries differ from IEEE 754"
}
