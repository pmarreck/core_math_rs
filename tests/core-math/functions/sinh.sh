# The controls of sinh, sourced by check.sh (see tests/core-math/lib.sh for `control` and
# `unit_control`): each makes sinh wrong in one way and requires the tests to fail.
controls_sinh() {
    control sinh-table-ulp sinh_matches_core_math src/sinh/tables.rs b\(0x3ff02c9a3e778061\) b\(0x3ff02c9a3e778062\)
    control sinh-split-fma sinh_matches_core_math src/sinh/mod.rs 'let mut tl = t0h * t1l + t1h * t0l + fma(t0h, t1h, -th);' 'let mut tl = t0h * t1l + t1h * t0l + (t0h * t1h - th);'
    # The exceptional cases of the accurate path: one value one ulp off.
    control sinh-database-ulp-upward modes::sinh::upward_matches_core_math src/sinh/accurate_tables.rs 'b(0x3fd3b07e0c779dda),' 'b(0x3fd3b07e0c779ddb),'
    # The NaN rule (src/nan.rs): a NaN argument gives its quieted self, not the default NaN, in the plain
    # function and in the directed modes (one body).
    control sinh-nan-payload-dropped sinh_matches_core_math src/sinh/mod.rs 'return quieted(x); // nan Inf' 'return f64::NAN; // nan Inf' 'NAN BITS'
    control sinh-nan-payload-dropped-directed modes::sinh::downward_matches_core_math src/sinh/mod.rs 'return quieted(x); // nan Inf' 'return f64::NAN; // nan Inf' 'NAN BITS'
    # The rounding modes of sinh (src/sinh/mod.rs): each mode-dependent operation of the C, made wrong in
    # one directed mode, must be caught by sinh_with in that mode against the C run under fesetround.
    # Overflow: the sign dropped (a negative argument gives +inf), and an infinity in the modes that give
    # the largest finite double of the sign.
    control sinh-overflow-sign modes::sinh::upward_matches_core_math src/sinh/mod.rs 'return overflow::<R>(x < 0.0);' 'return overflow::<R>(false);'
    control sinh-overflow-downward-infinity modes::sinh::downward_matches_core_math src/sinh/mod.rs 'return overflow::<R>(x < 0.0);' 'return f64::INFINITY.copysign(x);'
    control sinh-overflow-toward-zero-infinity modes::sinh::toward_zero_matches_core_math src/sinh/mod.rs 'return overflow::<R>(x < 0.0);' 'return f64::INFINITY.copysign(x);'
    unit_control sinh-unit-overflow-upward-infinity sinh::tests::overflow_is_an_infinity_or_the_largest_double_by_the_mode src/sinh/mod.rs 'return overflow::<R>(x < 0.0);' 'return f64::INFINITY.copysign(x);'
    # The tiny range: the C's fma(x, 2^-55, x) as the plain operation (upward gives the double beyond x).
    control sinh-tiny-upward-plain-fma modes::sinh::upward_matches_core_math src/sinh/mod.rs 'return round_fma::<R>(x, b(0x3c80000000000000), x);' 'return fma(x, b(0x3c80000000000000), x);'
    control sinh-tiny-downward-plain-fma modes::sinh::downward_matches_core_math src/sinh/mod.rs 'return round_fma::<R>(x, b(0x3c80000000000000), x);' 'return fma(x, b(0x3c80000000000000), x);'
    control sinh-tiny-sign-lost modes::sinh::downward_matches_core_math src/sinh/mod.rs 'return round_fma::<R>(x, b(0x3c80000000000000), x);' 'return round_fma::<R>(x.abs(), b(0x3c80000000000000), x.abs());'
    unit_control sinh-unit-tiny-plain-fma sinh::tests::the_tiny_range_is_x_or_the_double_beyond_it src/sinh/mod.rs 'return round_fma::<R>(x, b(0x3c80000000000000), x);' 'return fma(x, b(0x3c80000000000000), x);'
    # Each of the four rounding tests of the fast paths (the C's `lb == ub`), made the round-to-nearest
    # one in a directed mode: it then returns the nearest double where the mode asks for a neighbor.
    control sinh-test-zero-nearest-upward modes::sinh::upward_matches_core_math src/sinh/mod.rs 'rounding_test::<R>(x, p, e)' 'rounding_test::<Nearest>(x, p, e)'
    control sinh-test-small-nearest-downward modes::sinh::downward_matches_core_math src/sinh/mod.rs 'let test_small = rounding_test::<R>(rh, rl, e);' 'let test_small = rounding_test::<Nearest>(rh, rl, e);'
    control sinh-test-middle-nearest-toward-zero modes::sinh::toward_zero_matches_core_math src/sinh/mod.rs 'let test_middle = rounding_test::<R>(rh, rl, e);' 'let test_middle = rounding_test::<Nearest>(rh, rl, e);'
    control sinh-test-large-nearest-upward modes::sinh::upward_matches_core_math src/sinh/mod.rs 'let test_large = rounding_test::<R>(rh, rl, e);' 'let test_large = rounding_test::<Nearest>(rh, rl, e);'
    # The accurate paths, each last operation rounded as a plain sum instead of in the mode.
    control sinh-accurate-final-sum-plain modes::sinh::upward_matches_core_math src/sinh/mod.rs 'rh = round_sum::<R>(rh, rl);' 'rh = rh + rl;'
    control sinh-accurate-large-sum-plain modes::sinh::downward_matches_core_math src/sinh/mod.rs 'th = round_sum::<R>(th, tl);' 'th = th + tl;'
    control sinh-accurate-zero-sum-plain modes::sinh::upward_matches_core_math src/sinh/accurate.rs 'round_sum::<R>(y0, y1)' 'y0 + y1'
    control sinh-database-plain-sum modes::sinh::downward_matches_core_math src/sinh/accurate.rs 'f = round_sum::<R>(1.0f64.copysign(x) * entry[1], 1.0f64.copysign(x) * entry[2]);' 'f = 1.0f64.copysign(x) * entry[1] + 1.0f64.copysign(x) * entry[2];'
    # The exception flags of sinh (src/sinh/status.rs): each decision made wrong in one mode must be
    # caught by the comparison with the flags the C raises under fesetround of that mode.
    control sinh-status-inexact-tiny exception_status::sinh::nearest_matches_core_math src/sinh/status.rs 'if aix == 0x7ff0_0000_0000_0000 || aix == 0 {' 'if aix == 0x7ff0_0000_0000_0000 || aix <= 0x3e50_0000_0000_0000 {'
    control sinh-status-infinity-inexact exception_status::sinh::upward_matches_core_math src/sinh/status.rs 'if aix == 0x7ff0_0000_0000_0000 || aix == 0 {' 'if aix == 0 {'
    control sinh-status-overflow-threshold-up exception_status::sinh::downward_matches_core_math src/sinh/status.rs 'if aix >= 0x4086_33ce_8fb9_f87e {' 'if aix >= 0x4086_33ce_8fb9_f87f {'
    control sinh-status-overflow-threshold-down exception_status::sinh::upward_matches_core_math src/sinh/status.rs 'if aix >= 0x4086_33ce_8fb9_f87e {' 'if aix >= 0x4086_33ce_8fb9_f87d {'
    control sinh-status-overflow-dropped exception_status::sinh::toward_zero_matches_core_math src/sinh/status.rs 'status |= Status::OVERFLOW;' 'status |= Status::NONE;'
    control sinh-status-underflow-dropped exception_status::sinh::nearest_matches_core_math src/sinh/status.rs 'status |= Status::UNDERFLOW;' 'status |= Status::NONE;'
    control sinh-status-underflow-least-normal exception_status::sinh::upward_matches_core_math src/sinh/status.rs 'if aix < 0x0010_0000_0000_0000 {' 'if aix <= 0x0010_0000_0000_0000 {'
    control sinh-status-underflow-largest-subnormal exception_status::sinh::upward_matches_core_math src/sinh/status.rs 'if aix < 0x0010_0000_0000_0000 {' 'if aix < 0x000f_ffff_ffff_ffff {'
    control sinh-status-invalid-dropped exception_status::sinh::nearest_matches_core_math src/sinh/status.rs 'if ix & (1 << 51) == 0 {' 'if ix & (1 << 51) == 2 {'
    control sinh-status-wrong-result exception_status::sinh::upward_matches_core_math src/sinh/status.rs '(sinh_with::<R>(x), flags(x))' '(sinh_with::<crate::Nearest>(x), flags(x))'
    # The table of flags written from IEEE 754 (tests/support/sinh_status.txt), wrong in one row: both
    # the port's test and the C's comparison with the table must fail.
    control sinh-status-table-port sinh::matches_the_table_in_upward_mode tests/support/sinh_status.txt 'largest-subnormal    0x000fffffffffffff  UX  UX  UX  UX' 'largest-subnormal    0x000fffffffffffff  UX  X   UX  UX' "table entries differ from IEEE 754" status_tables
    control sinh-status-table-c exception_status::sinh::core_math_c_raises_the_flags_of_ieee_754_on_the_table tests/support/sinh_status.txt 'signaling-nan        0x7ff4000000000000  I   I   I   I' 'signaling-nan        0x7ff4000000000000  I   I   -   I' "table entries differ from IEEE 754"
}
