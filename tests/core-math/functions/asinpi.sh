# The controls of asinpi, sourced by check.sh (see tests/core-math/lib.sh for `control` and
# `unit_control`): each makes asinpi wrong in one way and requires the tests to fail. Its C computes in
# integers and takes the rounding mode in its last step, so the directed modes' decisions are controls of
# `finish`; the C is built with -DCORE_MATH_CHECK_INEXACT (the `inexact` mark of tests/oracle/functions.txt).
controls_asinpi() {
    # A table constant changed: the sines and cosines of the reduction, the coefficients of the integer
    # polynomials, the table of the accurate path, the doubles of the first estimate, the exceptions.
    control asinpi-sine-table asinpi_matches_core_math src/asinpi/tables.rs '0x03242abef46ccfbf' '0x03242abef56ccfbf'
    control asinpi-cosine-table asinpi_matches_core_math src/asinpi/tables.rs '0x7ff62182133432ec' '0x7ff62182143432ec'
    control asinpi-series-table asinpi_matches_core_math src/asinpi/tables.rs '0x002aaaaaaaaaaaaa' '0x002baaaaaaaaaaaa'
    control asinpi-small-series-table asinpi_matches_core_math src/asinpi/tables.rs '0x0004cccccccccccc' '0x0004cccccccdcccc'
    control asinpi-acc-table asinpi_matches_core_math src/asinpi/acc_tables.rs '0x0648557de8d99f7e_4e29cf6e5fed0679' '0x0648557de8d99f7e_5e29cf6e5fed0679'
    control asinpi-acc-series-table asinpi_matches_core_math src/asinpi/acc_tables.rs '0x5ba2e8ba2e8ad9b7' '0x5ba2f8ba2e8ad9b7'
    # The reduction by 1/pi.
    control asinpi-inverse-pi asinpi_matches_core_math src/asinpi/mod.rs 'pub(crate) const INV_PI_H: u64 = 0x517cc1b727220a94;' 'pub(crate) const INV_PI_H: u64 = 0x517cc1b727221a94;'
    # The rounding decisions of the integer result in each mode: the rounding bit to nearest, the increment of
    # a negative argument downward and of a positive one upward, the test of the two bounds.
    control asinpi-nearest-bit modes::asinpi::nearest_matches_core_math src/asinpi/acc.rs 'RoundingMode::Nearest => (fi_high >> (10 - nz)) & 1,' 'RoundingMode::Nearest => (fi_high >> (11 - nz)) & 1,'
    control asinpi-downward-wrong-side modes::asinpi::downward_matches_core_math src/asinpi/acc.rs 'RoundingMode::Downward => negative,' 'RoundingMode::Downward => negative ^ 1,'
    control asinpi-upward-wrong-side modes::asinpi::upward_matches_core_math src/asinpi/acc.rs 'RoundingMode::Upward => negative ^ 1,' 'RoundingMode::Upward => negative,'
    control asinpi-toward-zero-increment modes::asinpi::toward_zero_matches_core_math src/asinpi/acc.rs 'RoundingMode::TowardZero => 0,' 'RoundingMode::TowardZero => 1,'
    control asinpi-fast-bound-small modes::asinpi::nearest_matches_core_math src/asinpi/mod.rs 'let u = fi.wrapping_add(15u128 << ss);' 'let u = fi;'
    control asinpi-fast-bound-large modes::asinpi::nearest_matches_core_math src/asinpi/mod.rs 'let u = fi.wrapping_add(124u128 << 55);' 'let u = fi;'
    control asinpi-fast-bound-lower modes::asinpi::downward_matches_core_math src/asinpi/mod.rs 'let d = fi.wrapping_sub(124u128 << 55);' 'let d = fi;'
    # The exact results and the domain.
    control asinpi-one-half modes::asinpi::upward_matches_core_math src/asinpi/mod.rs 'return x * 0.5;' 'return x * 0.25;'
    control asinpi-beyond-one modes::asinpi::nearest_matches_core_math src/asinpi/mod.rs 'if e == 0x400 && m != 0 {' 'if e == 0x400 && m != 1 {'
    # The tiny range: the generic exception (the one for the subnormal argument the C gets wrong, and its
    # exact rounding), the four exceptions of the subnormal edge, the generic scaled sum.
    control asinpi-generic-subnormal-guard modes::asinpi::nearest_matches_core_math src/asinpi/small.rs 'if au << 12 == 0x59af9a1194efe000 && au >> 52 != 0 {' 'if au << 12 == 0x59af9a1194efe000 {' 'tests/oracle/deviations.txt records'
    control asinpi-generic-upward modes::asinpi::upward_matches_core_math src/asinpi/small.rs 'RoundingMode::Upward => remainder != 0 && !negative,' 'RoundingMode::Upward => remainder != 0 && negative,'
    control asinpi-generic-downward modes::asinpi::downward_matches_core_math src/asinpi/small.rs 'RoundingMode::Downward => remainder != 0 && negative,' 'RoundingMode::Downward => remainder != 0 && !negative,'
    control asinpi-generic-unit modes::asinpi::nearest_matches_core_math src/asinpi/small.rs 'let unit = q.max(-1074);' 'let unit = q.max(-1073);' 'tests/oracle/deviations.txt records'
    control asinpi-edge-exception modes::asinpi::upward_matches_core_math src/asinpi/small.rs 'if au == 0x0035cba89af1f855 {' 'if au == 0x0035cba89af1f856 {'
    control asinpi-edge-exception-sign modes::asinpi::downward_matches_core_math src/asinpi/small.rs 'return tail_fma::<R>(signed(b(0x00072e0bd768e9ad), negative), negative);' 'return tail_fma::<R>(signed(b(0x00072e0bd768e9ad), negative), !negative);'
    control asinpi-edge-exception-sign-1 modes::asinpi::upward_matches_core_math src/asinpi/small.rs 'return tail_fma::<R>(signed(b(0x001bc03df34e902c), negative), !negative);' 'return tail_fma::<R>(signed(b(0x001bc03df34e902c), negative), negative);'
    control asinpi-edge-exception-sign-2 modes::asinpi::upward_matches_core_math src/asinpi/small.rs 'return tail_fma::<R>(signed(b(0x0006f00f7cd3a40b), negative), !negative);' 'return tail_fma::<R>(signed(b(0x0006f00f7cd3a40b), negative), negative);'
    control asinpi-edge-exception-sign-3 modes::asinpi::downward_matches_core_math src/asinpi/small.rs 'return tail_fma::<R>(signed(b(0x000de01ef9a74816), negative), !negative);' 'return tail_fma::<R>(signed(b(0x000de01ef9a74816), negative), negative);'
    # The generic case: the C's fused multiply-add in the mode where it rounds once (exponent fields of 3 and
    # more), the exact rounding where it rounds twice (1 and 2), the boundary between them, and the shared
    # scaled sum of atanpi (src/atanpi/small.rs) of the arguments that are not exceptions.
    control asinpi-generic-case-nearest modes::asinpi::upward_matches_core_math src/asinpi/small.rs 'round_fma::<R>(l, t, h * t)' 'crate::fma::fma(l, t, h * t)'
    control asinpi-generic-boundary modes::asinpi::nearest_matches_core_math src/asinpi/small.rs 'if e <= 2 {' 'if e <= 1 {' 'tests/oracle/deviations.txt records'
    unit_control asinpi-generic-case-sign asinpi::small::tests::the_exact_rounding_equals_the_c_s_fused_operation_where_it_rounds_once src/asinpi/small.rs 'let t = if negative { -t } else { t };' 'let t = if negative { t } else { -t };'
    control asinpi-pi-scaled-last-nearest modes::asinpi::downward_matches_core_math src/atanpi/small.rs 'round_fma::<R>(corr, b(0x3950000000000000), h)' 'crate::fma::fma(corr, b(0x3950000000000000), h)'
    control asinpi-tiny-zero modes::asinpi::downward_matches_core_math src/asinpi/small.rs '        return x;' '        return 0.0;'
    # The small range, 2^-53 <= |x| < 2^-26: the exceptions of both signs, and the pair in the arithmetic of the mode.
    control asinpi-small-plain-sum modes::asinpi::upward_matches_core_math src/asinpi/small.rs 'let (hh, ll) = small_pair::<R>(x);' 'let (hh, ll) = small_pair::<R>(x); return hh + ll;'
    # The NaN rule: a NaN argument returned quieted, the invalid results the default NaN.
    unit_control asinpi-nan-not-quieted asinpi::tests::the_nan_rule src/asinpi/mod.rs 'return quieted(x); // NaN' 'return x; // NaN'
    control asinpi-nan-not-quieted-oracle modes::asinpi::nearest_matches_core_math src/asinpi/mod.rs 'return quieted(x); // NaN' 'return x; // NaN'
    unit_control asinpi-invalid-not-default asinpi::tests::the_nan_rule src/asinpi/mod.rs 'return DEFAULT_NAN;' 'return -DEFAULT_NAN;'
    # The exception flags of asinpi (src/asinpi/status.rs).
    control asinpi-status-domain-dropped exception_status::asinpi::nearest_matches_core_math src/asinpi/status.rs 'if aix > 0x3ff0_0000_0000_0000 {' 'if aix > 0x7ff0_0000_0000_0000 {'
    control asinpi-status-one-inexact exception_status::asinpi::upward_matches_core_math src/asinpi/status.rs 'if aix == 0 || aix == 0x3ff0_0000_0000_0000 {' 'if aix == 0 {'
    control asinpi-status-zero-inexact exception_status::asinpi::downward_matches_core_math src/asinpi/status.rs 'if aix == 0 || aix == 0x3ff0_0000_0000_0000 {' 'if aix == 0x3ff0_0000_0000_0000 {'
    control asinpi-status-invalid-dropped exception_status::asinpi::nearest_matches_core_math src/asinpi/status.rs 'if ix & (1 << 51) == 0 {' 'if ix & (1 << 51) == 2 {'
    control asinpi-status-wrong-result exception_status::asinpi::upward_matches_core_math src/asinpi/status.rs 'let result = asinpi_with::<R>(x);' 'let result = asinpi_with::<crate::Nearest>(x);'
    # The table of flags written from IEEE 754 (tests/support/asinpi_status.txt), wrong in one row: the port's
    # test and the C's.
    control asinpi-status-table-port asinpi::matches_the_table_in_upward_mode tests/support/asinpi_status.txt 'above-one            0x3ff0000000000001  I   I   I   I' 'above-one            0x3ff0000000000001  I   -   I   I' "table entries differ from IEEE 754" status_tables
    control asinpi-status-table-c exception_status::asinpi::core_math_c_raises_the_flags_of_ieee_754_on_the_table tests/support/asinpi_status.txt 'signaling-nan        0x7ff4000000000000  I   I   I   I' 'signaling-nan        0x7ff4000000000000  I   I   -   I' "table entries differ from IEEE 754"
}
