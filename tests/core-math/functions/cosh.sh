# The controls of cosh, sourced by check.sh (see tests/core-math/lib.sh for `control` and
# `unit_control`): each makes cosh wrong in one way and requires the tests to fail.
controls_cosh() {
    control cosh-table-ulp cosh_matches_core_math src/cosh/tables.rs b\(0x3ff02c9a3e778061\) b\(0x3ff02c9a3e778062\)
    control cosh-split-fma cosh_matches_core_math src/cosh/mod.rs 'let mut tl = t0h * t1l + t1h * t0l + fma(t0h, t1h, -th);' 'let mut tl = t0h * t1l + t1h * t0l + (t0h * t1h - th);'
    # The exceptional cases of the accurate path: one value one ulp off.
    control cosh-database-ulp-upward modes::cosh::upward_matches_core_math src/cosh/accurate_tables.rs 'b(0x3ff01492f72f984b),' 'b(0x3ff01492f72f984c),'
    # The NaN rule (src/nan.rs): a NaN argument gives its quieted self, not the default NaN, in the plain
    # function and in the directed modes (one body); cosh(-inf) is +inf.
    control cosh-nan-payload-dropped cosh_matches_core_math src/cosh/mod.rs 'return quieted(x); // nan' 'return f64::NAN; // nan' 'NAN BITS'
    control cosh-nan-payload-dropped-directed modes::cosh::downward_matches_core_math src/cosh/mod.rs 'return quieted(x); // nan' 'return f64::NAN; // nan' 'NAN BITS'
    control cosh-infinity-signed modes::cosh::upward_matches_core_math src/cosh/mod.rs 'return x.abs(); // inf' 'return x; // inf'
    # The rounding modes of cosh (src/cosh/mod.rs): each mode-dependent operation of the C, made wrong in
    # one directed mode, must be caught by cosh_with in that mode against the C run under fesetround.
    # Overflow giving infinity in the modes that give the largest finite double.
    control cosh-overflow-downward-infinity modes::cosh::downward_matches_core_math src/cosh/mod.rs 'return overflow::<R>(false);' 'return f64::INFINITY;'
    control cosh-overflow-toward-zero-infinity modes::cosh::toward_zero_matches_core_math src/cosh/mod.rs 'return overflow::<R>(false);' 'return f64::INFINITY;'
    # The tiny range: the C's fma(|x|, 2^-55, 1) as the plain operation (upward gives the double after 1).
    control cosh-tiny-upward-plain-fma modes::cosh::upward_matches_core_math src/cosh/mod.rs 'return round_fma::<R>(ax, b(0x3c80000000000000), 1.0);' 'return fma(ax, b(0x3c80000000000000), 1.0);'
    control cosh-tiny-sign-kept modes::cosh::upward_matches_core_math src/cosh/mod.rs 'return round_fma::<R>(ax, b(0x3c80000000000000), 1.0);' 'return round_fma::<R>(x, b(0x3c80000000000000), 1.0);'
    unit_control cosh-unit-tiny-plain-fma cosh::tests::the_tiny_range_is_one_or_the_double_after_it src/cosh/mod.rs 'return round_fma::<R>(ax, b(0x3c80000000000000), 1.0);' 'return fma(ax, b(0x3c80000000000000), 1.0);'
    # Each of the four rounding tests of the fast paths (the C's `lb == ub`), made the round-to-nearest
    # one in a directed mode: it then returns the nearest double where the mode asks for a neighbor.
    control cosh-test-zero-nearest-upward modes::cosh::upward_matches_core_math src/cosh/mod.rs 'rounding_test::<R>(1.0, p, e)' 'rounding_test::<Nearest>(1.0, p, e)'
    control cosh-test-small-nearest-downward modes::cosh::downward_matches_core_math src/cosh/mod.rs 'let test_small = rounding_test::<R>(rh, rl, e);' 'let test_small = rounding_test::<Nearest>(rh, rl, e);'
    control cosh-test-middle-nearest-toward-zero modes::cosh::toward_zero_matches_core_math src/cosh/mod.rs 'let test_middle = rounding_test::<R>(rh, rl, e);' 'let test_middle = rounding_test::<Nearest>(rh, rl, e);'
    control cosh-test-large-nearest-upward modes::cosh::upward_matches_core_math src/cosh/mod.rs 'let test_large = rounding_test::<R>(rh, rl, e);' 'let test_large = rounding_test::<Nearest>(rh, rl, e);'
    # The shared rounding test (src/hyperbolic.rs): the fast test it tries first widened the wrong way
    # (it then accepts what the C's test declines), in each directed mode.
    unit_control cosh-unit-test-narrow-upward hyperbolic::tests::the_rounding_test_is_the_c_test_upward src/hyperbolic.rs 'round_pair_scaled::<R>(fh, fl, eps.abs())' 'round_pair_scaled::<R>(fh, fl, eps.abs() * 0.0009765625)'
    unit_control cosh-unit-test-narrow-downward hyperbolic::tests::the_rounding_test_is_the_c_test_downward src/hyperbolic.rs 'round_pair_scaled::<R>(fh, fl, eps.abs())' 'round_pair_scaled::<R>(fh, fl, eps.abs() * 0.0009765625)'
    unit_control cosh-unit-test-narrow-toward-zero hyperbolic::tests::the_rounding_test_is_the_c_test_toward_zero src/hyperbolic.rs 'round_pair_scaled::<R>(fh, fl, eps.abs())' 'round_pair_scaled::<R>(fh, fl, eps.abs() * 0.0009765625)'
    # The accurate paths, each last operation rounded as a plain sum or product instead of in the mode.
    control cosh-accurate-final-sum-plain modes::cosh::upward_matches_core_math src/cosh/mod.rs 'rh = round_sum::<R>(rh, rl);' 'rh = rh + rl;'
    control cosh-accurate-large-sum-plain modes::cosh::downward_matches_core_math src/cosh/mod.rs 'th = round_sum::<R>(th, tl);' 'th = th + tl;'
    control cosh-accurate-zero-sum-plain modes::cosh::upward_matches_core_math src/cosh/accurate.rs 'let sum = round_sum::<R>(y0, y1);' 'let sum = y0 + y1;'
    control cosh-database-plain-sum modes::cosh::downward_matches_core_math src/cosh/accurate.rs 'f = round_sum::<R>(entry[1], entry[2]);' 'f = entry[1] + entry[2];'
    # The exception flags of cosh (src/cosh/status.rs): each decision made wrong in one mode must be
    # caught by the comparison with the flags the C raises under fesetround of that mode.
    control cosh-status-inexact-tiny exception_status::cosh::nearest_matches_core_math src/cosh/status.rs 'if aix == 0x7ff0_0000_0000_0000 || aix == 0 {' 'if aix == 0x7ff0_0000_0000_0000 || aix <= 0x3e50_0000_0000_0000 {'
    control cosh-status-infinity-inexact exception_status::cosh::upward_matches_core_math src/cosh/status.rs 'if aix == 0x7ff0_0000_0000_0000 || aix == 0 {' 'if aix == 0 {'
    control cosh-status-overflow-threshold-up exception_status::cosh::downward_matches_core_math src/cosh/status.rs 'if aix >= 0x4086_33ce_8fb9_f87e {' 'if aix >= 0x4086_33ce_8fb9_f87f {'
    control cosh-status-overflow-threshold-down exception_status::cosh::upward_matches_core_math src/cosh/status.rs 'if aix >= 0x4086_33ce_8fb9_f87e {' 'if aix >= 0x4086_33ce_8fb9_f87d {'
    control cosh-status-overflow-dropped exception_status::cosh::toward_zero_matches_core_math src/cosh/status.rs 'status |= Status::OVERFLOW;' 'status |= Status::NONE;'
    control cosh-status-invalid-dropped exception_status::cosh::nearest_matches_core_math src/cosh/status.rs 'if ix & (1 << 51) == 0 {' 'if ix & (1 << 51) == 2 {'
    control cosh-status-wrong-result exception_status::cosh::upward_matches_core_math src/cosh/status.rs '(cosh_with::<R>(x), flags(x))' '(cosh_with::<crate::Nearest>(x), flags(x))'
    # The table of flags written from IEEE 754 (tests/support/cosh_status.txt), wrong in one row: both
    # the port's test and the C's comparison with the table must fail.
    control cosh-status-table-port cosh::matches_the_table_in_upward_mode tests/support/cosh_status.txt 'overflow-threshold   0x408633ce8fb9f87e  OX  OX  OX  OX' 'overflow-threshold   0x408633ce8fb9f87e  OX  X   OX  OX' "table entries differ from IEEE 754" status_tables
    control cosh-status-table-c exception_status::cosh::core_math_c_raises_the_flags_of_ieee_754_on_the_table tests/support/cosh_status.txt 'signaling-nan        0x7ff4000000000000  I   I   I   I' 'signaling-nan        0x7ff4000000000000  I   I   -   I' "table entries differ from IEEE 754"
}
