# The controls of tanh, sourced by check.sh (see tests/core-math/lib.sh for `control` and
# `unit_control`): each makes tanh wrong in one way and requires the tests to fail.
controls_tanh() {
    control tanh-table-ulp tanh_matches_core_math src/tanh/tables.rs b\(0x3ff02c9a3e778061\) b\(0x3ff02c9a3e778062\)
    control tanh-split-fma tanh_matches_core_math src/tanh/accurate.rs 'fma(xh, ch, -phh)' '(xh * ch - phh)'
    # The exceptional cases of the accurate path: one value one ulp off.
    control tanh-database-ulp-upward modes::tanh::upward_matches_core_math src/tanh/accurate_tables.rs 'b(0x3fd39877ed028641),' 'b(0x3fd39877ed028642),'
    # The NaN rule (src/nan.rs): a NaN argument gives its quieted self, not the default NaN, in the plain
    # function and in the directed modes (one body); tanh(-inf) is -1.
    control tanh-nan-payload-dropped tanh_matches_core_math src/tanh/mod.rs 'return quieted(x); // nan' 'return f64::NAN; // nan' 'NAN BITS'
    control tanh-nan-payload-dropped-directed modes::tanh::downward_matches_core_math src/tanh/mod.rs 'return quieted(x); // nan' 'return f64::NAN; // nan' 'NAN BITS'
    control tanh-infinity-unsigned modes::tanh::upward_matches_core_math src/tanh/mod.rs 'return f;' 'return 1.0;'
    # The rounding modes of tanh (src/tanh/mod.rs): each mode-dependent operation of the C, made wrong in
    # one directed mode, must be caught by tanh_with in that mode against the C run under fesetround.
    # The saturated range (the C's `f - df`, 1 - 2^-55): as the plain difference (the double below 1
    # is lost in the modes that round toward zero), and with the wrong sign (upward gives the double after 1).
    control tanh-saturated-plain-difference-downward modes::tanh::downward_matches_core_math src/tanh/mod.rs 'return round_sum::<R>(f, -df);' 'return f - df;'
    control tanh-saturated-plain-difference-toward-zero modes::tanh::toward_zero_matches_core_math src/tanh/mod.rs 'return round_sum::<R>(f, -df);' 'return f - df;'
    control tanh-saturated-wrong-sign-upward modes::tanh::upward_matches_core_math src/tanh/mod.rs 'return round_sum::<R>(f, -df);' 'return round_sum::<R>(f, df);'
    unit_control tanh-unit-saturated-plain-difference tanh::tests::the_saturated_range_is_one_or_the_double_below_it src/tanh/mod.rs 'return round_sum::<R>(f, -df);' 'return f - df;'
    # The tiny range: the C's fma(x, -2^-55, x) as the plain operation (the modes that round toward zero
    # give the double before x).
    control tanh-tiny-downward-plain-fma modes::tanh::downward_matches_core_math src/tanh/mod.rs 'return round_fma::<R>(x, -b(0x3c80000000000000), x);' 'return fma(x, -b(0x3c80000000000000), x);'
    control tanh-tiny-toward-zero-plain-fma modes::tanh::toward_zero_matches_core_math src/tanh/mod.rs 'return round_fma::<R>(x, -b(0x3c80000000000000), x);' 'return fma(x, -b(0x3c80000000000000), x);'
    unit_control tanh-unit-tiny-plain-fma tanh::tests::the_tiny_range_is_x_or_the_double_toward_zero src/tanh/mod.rs 'return round_fma::<R>(x, -b(0x3c80000000000000), x);' 'return fma(x, -b(0x3c80000000000000), x);'
    # The exact case tanh(+-0) = +-0: the sign of a zero argument kept.
    control tanh-zero-sign tanh_matches_core_math src/tanh/mod.rs '                    return x;' '                    return 0.0;'
    # Each of the three rounding tests of the fast paths (the C's `lb == ub`), made the round-to-nearest
    # one in a directed mode: it then returns the nearest double where the mode asks for a neighbor; and
    # the third's two nested sums (`one - (rh + e)`, `one - (rh - e)`) as plain operations.
    control tanh-test-zero-nearest-upward modes::tanh::upward_matches_core_math src/tanh/mod.rs 'if let Some(r) = rounding_test::<R>(rh, rl, e) {' 'if let Some(r) = rounding_test::<Nearest>(rh, rl, e) {'
    control tanh-test-middle-nearest-downward modes::tanh::downward_matches_core_math src/tanh/mod.rs 'let test_middle = rounding_test::<R>(rh, rl, e);' 'let test_middle = rounding_test::<Nearest>(rh, rl, e);'
    control tanh-test-large-plain-ub-upward modes::tanh::upward_matches_core_math src/tanh/mod.rs 'let ub = round_sum::<R>(one, -round_sum::<R>(rh, -e));' 'let ub = one - (rh - e);'
    control tanh-test-large-plain-ub-toward-zero modes::tanh::toward_zero_matches_core_math src/tanh/mod.rs 'let ub = round_sum::<R>(one, -round_sum::<R>(rh, -e));' 'let ub = one - (rh - e);'
    control tanh-test-large-plain-lb-downward modes::tanh::downward_matches_core_math src/tanh/mod.rs 'let lb = round_sum::<R>(one, -round_sum::<R>(rh, e));' 'let lb = one - (rh + e);'
    # The accurate paths, each last operation rounded as a plain sum instead of in the mode.
    control tanh-accurate-final-sum-plain modes::tanh::upward_matches_core_math src/tanh/mod.rs 'let res = round_sum::<R>(2.0f64.copysign(x) * rh, 2.0f64.copysign(x) * rl);' 'let res = 2.0f64.copysign(x) * rh + 2.0f64.copysign(x) * rl;'
    control tanh-accurate-zero-sum-plain modes::tanh::downward_matches_core_math src/tanh/accurate.rs 'let sum = round_sum::<R>(y0, y1);' 'let sum = y0 + y1;'
    control tanh-database-plain-sum modes::tanh::upward_matches_core_math src/tanh/accurate.rs 'f = round_sum::<R>(1.0f64.copysign(x) * entry[1], 1.0f64.copysign(x) * entry[2]);' 'f = 1.0f64.copysign(x) * entry[1] + 1.0f64.copysign(x) * entry[2];'
    # Force the shared division to nearest or reflect its rounding direction.
    # The reciprocal test uses independent integer arithmetic in [1, 2).
    unit_control tanh-unit-quotient-nearest-only tanh::tests::the_quotient_helper_rounds_as_integer_division_does src/rounding/divide.rs 'divide_exactly::<R>(a, b)' 'q'
    unit_control tanh-unit-quotient-wrong-sign tanh::tests::the_quotient_helper_rounds_as_integer_division_does src/rounding/divide.rs 'divide_exactly::<R>(a, b)' '-divide_exactly::<R>(-a, b)'
    # The exception flags of tanh (src/tanh/status.rs): each decision made wrong in one mode must be
    # caught by the comparison with the flags the C raises under fesetround of that mode.
    control tanh-status-inexact-tiny exception_status::tanh::nearest_matches_core_math src/tanh/status.rs 'if aix == 0x7ff0_0000_0000_0000 || aix == 0 {' 'if aix == 0x7ff0_0000_0000_0000 || aix <= 0x3e50_0000_0000_0000 {'
    control tanh-status-infinity-inexact exception_status::tanh::upward_matches_core_math src/tanh/status.rs 'if aix == 0x7ff0_0000_0000_0000 || aix == 0 {' 'if aix == 0 {'
    control tanh-status-underflow-dropped exception_status::tanh::nearest_matches_core_math src/tanh/status.rs 'status |= Status::UNDERFLOW;' 'status |= Status::NONE;'
    control tanh-status-underflow-threshold exception_status::tanh::upward_matches_core_math src/tanh/status.rs '< 0x0010_0000_0000_0000 {' '< 0x0020_0000_0000_0000 {'
    control tanh-status-underflow-zero-result exception_status::tanh::toward_zero_matches_core_math src/tanh/status.rs 'if result.to_bits() & (!0u64 >> 1) < 0x0010_0000_0000_0000 {' 'if (1..0x0010_0000_0000_0000).contains(&(result.to_bits() & (!0u64 >> 1))) {'
    control tanh-status-underflow-by-argument exception_status::tanh::downward_matches_core_math src/tanh/status.rs 'if result.to_bits() & (!0u64 >> 1) < 0x0010_0000_0000_0000 {' 'if aix < 0x0010_0000_0000_0000 {'
    control tanh-status-invalid-dropped exception_status::tanh::nearest_matches_core_math src/tanh/status.rs 'if ix & (1 << 51) == 0 {' 'if ix & (1 << 51) == 2 {'
    control tanh-status-wrong-result exception_status::tanh::upward_matches_core_math src/tanh/status.rs 'let result = tanh_with::<R>(x);' 'let result = tanh_with::<crate::Nearest>(x);'
    # The table of flags written from IEEE 754 (tests/support/tanh_status.txt), wrong in one row: both
    # the port's test and the C's comparison with the table must fail.
    control tanh-status-table-port tanh::matches_the_table_in_downward_mode tests/support/tanh_status.txt 'least-normal         0x0010000000000000  X   X   UX  UX' 'least-normal         0x0010000000000000  X   X   X   UX' "table entries differ from IEEE 754" status_tables
    control tanh-status-table-c exception_status::tanh::core_math_c_raises_the_flags_of_ieee_754_on_the_table tests/support/tanh_status.txt 'signaling-nan        0x7ff4000000000000  I   I   I   I' 'signaling-nan        0x7ff4000000000000  I   I   -   I' "table entries differ from IEEE 754"
}
