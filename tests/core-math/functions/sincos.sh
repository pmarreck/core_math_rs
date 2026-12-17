# The controls of sincos, sourced by check.sh (see tests/core-math/lib.sh for `control` and
# `unit_control`): each makes sincos wrong in one way and requires the tests to fail.
controls_sincos() {
    # A table constant one ulp off, in each table of the fast and of the accurate paths.
    control sincos-table-ulp sincos_matches_core_math src/sincos/tables_u1_2.rs 'b(0x3feed740e7684963)' 'b(0x3feed740e7684964)'
    control sincos-u2-table-ulp sincos_matches_core_math src/sincos/tables_u2_2.rs 'b(0x3f8d738ffeab52ec)' 'b(0x3f8d738ffeab52ed)'
    control sincos-accurate-table-ulp sincos_matches_core_math src/sincos/accurate_tables.rs '0x0c8fb2f886ec09f3_76a17954b2b7c517' '0x0c8fb2f886ec09f3_76a17954b2c7c517'
    control sincos-reduction-table-ulp sincos_matches_core_math src/sincos/tables.rs '0x6dc91b8e909374b8' '0x6dc91b8e909374b9'
    # A fused multiply-add split.
    control sincos-split-fma sincos_matches_core_math src/sincos/mod.rs '(xh * cl + xl * ch) + fma(xh, ch, -ahhh)' '(xh * cl + xl * ch) + (xh * ch - ahhh)'
    control sincos-split-fma-reduction sincos_matches_core_math src/sincos/mod.rs 'let rh = fma(k, PIH, ax);' 'let rh = k * PIH + ax;'
    control sincos-split-fma-small sincos_matches_core_math src/sincos/accurate.rs 'let x2l = fma(x, x, -x2h);' 'let x2l = x * x - x2h;'
    # The sign of the cosine's reduced term and of the sine's.
    control sincos-cos-sign-term modes::sincos::nearest_matches_core_math src/sincos/mod.rs 'fastsum(c12h, c12l, -th, -tl)' 'fastsum(c12h, c12l, th, tl)'
    control sincos-sin-correction sincos_matches_core_math src/sincos/mod.rs 's12l -= s12h * ch - c12h * sh;' 's12l -= s12h * ch + c12h * sh;'
    control sincos-cos-correction sincos_matches_core_math src/sincos/mod.rs 'c12l -= c12h * ch + s12h * sh;' 'c12l -= c12h * ch - s12h * sh;'
    control sincos-cos-sign-bit sincos_matches_core_math src/sincos/mod.rs 'let cbit = ((j >> 14) & 1) as usize;' 'let cbit = ((j >> 13) & 1) as usize;'
    control sincos-large-cos-sign-bit sincos_matches_core_math src/sincos/mod.rs 'let cbit = (j >> 14) as usize;' 'let cbit = ((j >> 13) & 1) as usize;'
    # The accurate path's combination of the cosine and the sign of its result.
    control sincos-accurate-cos-combine sincos_matches_core_math src/sincos/accurate.rs 'if (i1 >= 32) ^ neg {' 'if (i1 >= 32) ^ !neg {'
    control sincos-accurate-cos-sign sincos_matches_core_math src/sincos/accurate.rs 'cbit ^ usize::from(i1 >= 32)' 'cbit'
    control sincos-accurate-sin-sign sincos_matches_core_math src/sincos/accurate.rs '            sbit ^= 1;' '            sbit ^= 0;'
    # The table of exceptions of the cosine, and the unit test of it.
    unit_control sincos-exception-ulp sincos::accurate::tests::exceptions_are_rounded_correctly src/sincos/accurate.rs 'b(0x3fefffffffffff70), b(0x370b56666666666c)' 'b(0x3fefffffffffff71), b(0x370b56666666666c)'
    # The rounding modes: each decision wrong in one directed mode must be caught against the C run
    # under fesetround. The shared fast rounding test (round_pair_scaled): the direction of the half
    # gap in downward mode and toward zero's sign.
    control sincos-scaled-downward-wrong-way modes::sincos::downward_matches_core_math src/rounding/scaled.rs 'RoundingMode::Downward => f64::from_bits(half_gap | SIGN),' 'RoundingMode::Downward => f64::from_bits(half_gap),'
    control sincos-scaled-toward-zero-wrong-sign modes::sincos::toward_zero_matches_core_math src/rounding/scaled.rs '_ => f64::from_bits(half_gap | (!bits & SIGN)),' '_ => f64::from_bits(half_gap | SIGN),'
    # The C's own test after it, and the last addition of the accurate path and of the small one.
    control sincos-c-test-threshold modes::sincos::upward_matches_core_math src/sincos/mod.rs 'c_test::<R>(h, l, eps)' 'c_test::<R>(h, l, 0.0)'
    control sincos-accurate-plain-sum modes::sincos::upward_matches_core_math src/sincos/accurate.rs 'round_sum::<R>(a, bb)' 'a + bb'
    control sincos-small-accurate-plain-sum modes::sincos::downward_matches_core_math src/sincos/accurate.rs 'round_sum::<R>(h, l)' 'h + l'
    control sincos-exceptions-plain-sum modes::sincos::upward_matches_core_math src/sincos/accurate.rs 'return round_sum::<R>(b(0x3fefffffffffff70), b(0x370b56666666666c));' 'return b(0x3fefffffffffff70) + b(0x370b56666666666c);'
    # The tiny range (|x| < 2^-27): the neighbor toward zero on the wrong side, the cosine of the
    # directed modes, and the exact zero given as another value.
    control sincos-tiny-upward-wrong-side modes::sincos::upward_matches_core_math src/sincos/mod.rs 'RoundingMode::Upward => x < 0.0,' 'RoundingMode::Upward => x > 0.0,'
    control sincos-tiny-downward-wrong-side modes::sincos::downward_matches_core_math src/sincos/mod.rs 'RoundingMode::Downward => x > 0.0,' 'RoundingMode::Downward => x < 0.0,'
    control sincos-tiny-neighbor-away modes::sincos::toward_zero_matches_core_math src/sincos/mod.rs 'f64::from_bits(t - 1)' 'f64::from_bits(t + 1)'
    control sincos-tiny-cos-downward modes::sincos::downward_matches_core_math src/sincos/mod.rs 'RoundingMode::Downward | RoundingMode::TowardZero => b(0x3fefffffffffffff),' 'RoundingMode::Downward | RoundingMode::TowardZero => 1.0,'
    control sincos-zero-not-itself modes::sincos::toward_zero_matches_core_math src/sincos/mod.rs 'if t << 1 == 0 {' 'if t == 0 {'
    # The NaN rule (src/nan.rs): a NaN argument returns itself, quieted (sign and payload kept), and an
    # infinity the default NaN; only the comparison of NaN bits sees either.
    control sincos-nan-payload-dropped sincos_matches_core_math src/sincos/mod.rs 'if x.is_nan() { quieted(x) } else { DEFAULT_NAN }' 'DEFAULT_NAN' 'NAN BITS'
    control sincos-infinity-nan-signed sincos_matches_core_math src/sincos/mod.rs 'if x.is_nan() { quieted(x) } else { DEFAULT_NAN }' 'if x.is_nan() { quieted(x) } else { -DEFAULT_NAN }' 'NAN BITS'
    control sincos-nan-not-quiet modes::sincos::nearest_matches_core_math src/sincos/mod.rs 'if x.is_nan() { quieted(x) } else { DEFAULT_NAN }' 'if x.is_nan() { x } else { DEFAULT_NAN }' 'NAN BITS'
    # The exception flags (src/sincos/status.rs): invalid dropped for an infinity and for a signaling
    # NaN, the zero taken as inexact, subnormal arguments taken as exact, the underflow threshold moved,
    # underflow from the argument instead of the result, and a result that is not sincos_with's.
    control sincos-status-infinity-not-invalid exception_status::sincos::nearest_matches_core_math src/sincos/status.rs 'if aix == 0x7ff0_0000_0000_0000 {' 'if aix == 0x7ff0_0000_0000_0001 {'
    control sincos-status-invalid-dropped exception_status::sincos::nearest_matches_core_math src/sincos/status.rs 'if ix & (1 << 51) == 0 {' 'if ix & (1 << 51) == 2 {'
    control sincos-status-zero-inexact exception_status::sincos::nearest_matches_core_math src/sincos/status.rs 'if aix == 0 {' 'if aix == 1 {'
    control sincos-status-underflow-threshold exception_status::sincos::upward_matches_core_math src/sincos/status.rs '< 0x0010_0000_0000_0000 {' '< 0x0020_0000_0000_0000 {'
    control sincos-status-underflow-from-argument exception_status::sincos::downward_matches_core_math src/sincos/status.rs 'if sine.to_bits() & (!0u64 >> 1) < 0x0010_0000_0000_0000 {' 'if aix < 0x0010_0000_0000_0000 {'
    control sincos-status-wrong-result exception_status::sincos::upward_matches_core_math src/sincos/status.rs 'let results = sincos_with::<R>(x);' 'let results = sincos_with::<crate::Nearest>(x);'
    # The table of flags written from IEEE 754 (tests/support/sincos_status.txt), wrong in one row: both
    # the port's test and the C's comparison with the table must fail.
    control sincos-status-table-port sincos::matches_the_table_in_downward_mode tests/support/sincos_status.txt 'least-normal         0x0010000000000000  X   X   UX  UX' 'least-normal         0x0010000000000000  X   X   X   UX' "table entries differ from IEEE 754" status_tables
    control sincos-status-table-c exception_status::sincos::core_math_c_raises_the_flags_of_ieee_754_on_the_table tests/support/sincos_status.txt 'signaling-nan        0x7ff4000000000000  I   I   I   I' 'signaling-nan        0x7ff4000000000000  I   I   -   I' "table entries differ from IEEE 754"
}
