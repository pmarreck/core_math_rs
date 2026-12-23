# The controls of sin, sourced by check.sh (see tests/core-math/lib.sh for `control` and
# `unit_control`): each makes sin wrong in one way and requires the tests to fail.
controls_sin() {
    control sin-table-ulp sin_matches_core_math src/sin/tables_u1_2.rs 'b(0x3feed740e7684963)' 'b(0x3feed740e7684964)'
    control sin-u2-table-ulp sin_matches_core_math src/sin/tables_u2_2.rs 'b(0x3f8d738ffeab52ec)' 'b(0x3f8d738ffeab52ed)'
    control sin-accurate-table-ulp sin_matches_core_math src/sin/accurate_tables.rs '0x0c8fb2f886ec09f3_76a17954b2b7c517' '0x0c8fb2f886ec09f3_76a17954b2c7c517'
    control sin-reduction-table-ulp sin_matches_core_math src/sin/tables.rs '0x6dc91b8e909374b8' '0x6dc91b8e909374b9'
    control sin-split-fma sin_matches_core_math src/sin/mod.rs '(xh * cl + xl * ch) + fma(xh, ch, -ahhh)' '(xh * cl + xl * ch) + (xh * ch - ahhh)'
    control sin-split-fma-reduction sin_matches_core_math src/sin/mod.rs 'let rh = fma(k, PIH, ax);' 'let rh = k * PIH + ax;'
    control sin-split-fma-small sin_matches_core_math src/sin/accurate.rs 'let x2l = fma(x, x, -x2h);' 'let x2l = x * x - x2h;'
    # The rounding modes of sin (src/sin/modes.rs): each decision made wrong in one directed mode must
    # be caught by sin_with in that mode against the C run under fesetround. The step from the
    # nearest double toward the side of the error, in each mode (upward on the wrong side, downward
    # on the wrong side, toward zero on the wrong side).
    control sin-upward-wrong-side modes::sin::upward_matches_core_math src/rounding/decide.rs 'RoundingMode::Upward => i64::from(e_positive) * sign,' 'RoundingMode::Upward => i64::from(!e_positive) * sign,'
    control sin-downward-wrong-side modes::sin::downward_matches_core_math src/rounding/decide.rs 'RoundingMode::Downward => i64::from(!e_positive) * -sign,' 'RoundingMode::Downward => i64::from(e_positive) * -sign,'
    control sin-toward-zero-wrong-side modes::sin::toward_zero_matches_core_math src/rounding/decide.rs 'RoundingMode::TowardZero => -i64::from(s_positive != e_positive),' 'RoundingMode::TowardZero => -i64::from(s_positive == e_positive),'
    # The fast rounding test is the shared round_pair_scaled (src/rounding/scaled.rs, also log's):
    # the direction of its half gap in a directed mode and toward zero's sign.
    control sin-scaled-downward-wrong-way modes::sin::downward_matches_core_math src/rounding/scaled.rs 'RoundingMode::Downward => f64::from_bits(half_gap | SIGN),' 'RoundingMode::Downward => f64::from_bits(half_gap),'
    control sin-scaled-toward-zero-wrong-sign modes::sin::toward_zero_matches_core_math src/rounding/scaled.rs '_ => f64::from_bits(half_gap | (!bits & SIGN)),' '_ => f64::from_bits(half_gap | SIGN),'
    # A fast path that decides within eps of a double (the accurate path's cases).
    control sin-decide-threshold modes::sin::downward_matches_core_math src/rounding/decide.rs 'let decides = e.abs() > eps && s.is_finite();' 'let decides = e.abs() > 0.0 && s.is_finite();'
    # The last addition of the accurate path as a plain sum, and the last addition of the small
    # accurate path (2^-26 < |x| < 2^-16) as a plain sum.
    control sin-accurate-plain-sum modes::sin::upward_matches_core_math src/sin/accurate.rs 'round_sum::<R>(a, bb)' 'a + bb'
    control sin-small-accurate-plain-sum modes::sin::downward_matches_core_math src/sin/accurate.rs 'round_sum::<R>(h, l)' 'h + l'
    # The tiny range (|x| < 2^-26): the neighbor toward zero given on the wrong side, as one more in the
    # bits, the argument itself in every mode, and the exact zero given as another value.
    control sin-tiny-upward-wrong-side modes::sin::upward_matches_core_math src/sin/modes.rs 'RoundingMode::Upward => x < 0.0,' 'RoundingMode::Upward => x > 0.0,'
    control sin-tiny-downward-wrong-side modes::sin::downward_matches_core_math src/sin/modes.rs 'RoundingMode::Downward => x > 0.0,' 'RoundingMode::Downward => x < 0.0,'
    control sin-tiny-neighbor-away modes::sin::toward_zero_matches_core_math src/sin/modes.rs 'f64::from_bits(x.to_bits() - 1)' 'f64::from_bits(x.to_bits() + 1)'
    control sin-tiny-plain modes::sin::upward_matches_core_math src/sin/modes.rs 'return tiny::<R>(x);' 'return x;'
    control sin-zero-not-itself modes::sin::toward_zero_matches_core_math src/sin/modes.rs 'if t << 1 == 0 {' 'if t == 0 {'
    # The special values: an infinity returned as itself instead of a NaN.
    control sin-infinity-not-nan modes::sin::upward_matches_core_math src/sin/modes.rs 'return DEFAULT_NAN; // +Inf or -Inf' 'return x; // +Inf or -Inf'
    # A NaN argument returned as the default NaN, as the C does (src/nan.rs keeps its payload), in
    # the plain function and in the directed modes: only the NaN rule sees it.
    control sin-nan-payload-dropped sin_matches_core_math src/sin/mod.rs 'return quieted(x); // NaN' 'return DEFAULT_NAN; // NaN' 'NAN BITS'
    control sin-nan-payload-dropped-directed modes::sin::downward_matches_core_math src/sin/modes.rs 'return quieted(x); // NaN' 'return DEFAULT_NAN; // NaN' 'NAN BITS'
    # The exception flags of sin (src/sin/status.rs): each decision made wrong in one mode must be caught by
    # the comparison with the flags the C raises under fesetround of that mode. Invalid dropped for an
    # infinity and for a signaling NaN, the zero taken as inexact, subnormal arguments taken as exact,
    # the underflow threshold moved up, a zero result taken as not tiny, underflow decided from the
    # argument instead of the result (wrong for 2^-1022 rounded toward zero), and a result that is
    # not sin_with's.
    control sin-status-infinity-not-invalid exception_status::sin::nearest_matches_core_math src/sin/status.rs 'if aix == 0x7ff0_0000_0000_0000 {' 'if aix == 0x7ff0_0000_0000_0001 {'
    control sin-status-invalid-dropped exception_status::sin::nearest_matches_core_math src/sin/status.rs 'if ix & (1 << 51) == 0 {' 'if ix & (1 << 51) == 2 {'
    control sin-status-zero-inexact exception_status::sin::nearest_matches_core_math src/sin/status.rs 'if aix == 0 {' 'if aix == 1 {'
    control sin-status-inexact-subnormal exception_status::sin::nearest_matches_core_math src/sin/status.rs 'if aix == 0 {' 'if aix < 0x0010_0000_0000_0000 {'
    control sin-status-underflow-threshold exception_status::sin::upward_matches_core_math src/sin/status.rs '< 0x0010_0000_0000_0000 {' '< 0x0020_0000_0000_0000 {'
    control sin-status-underflow-zero-result exception_status::sin::toward_zero_matches_core_math src/sin/status.rs 'if result.to_bits() & (!0u64 >> 1) < 0x0010_0000_0000_0000 {' 'if (1..0x0010_0000_0000_0000).contains(&(result.to_bits() & (!0u64 >> 1))) {'
    control sin-status-underflow-from-argument exception_status::sin::downward_matches_core_math src/sin/status.rs 'if result.to_bits() & (!0u64 >> 1) < 0x0010_0000_0000_0000 {' 'if aix < 0x0010_0000_0000_0000 {'
    control sin-status-wrong-result exception_status::sin::upward_matches_core_math src/sin/status.rs 'let result = sin_with::<R>(x);' 'let result = sin_with::<crate::Nearest>(x);'
    # The table of flags written from IEEE 754 (tests/support/sin_status.txt), wrong in one row: both the
    # port's test and the C's comparison with the table must fail.
    control sin-status-table-port sin::matches_the_table_in_downward_mode tests/support/sin_status.txt 'least-normal         0x0010000000000000  X   X   UX  UX' 'least-normal         0x0010000000000000  X   X   X   UX' "table entries differ from IEEE 754" status_tables
    control sin-status-table-c exception_status::sin::core_math_c_raises_the_flags_of_ieee_754_on_the_table tests/support/sin_status.txt 'signaling-nan        0x7ff4000000000000  I   I   I   I' 'signaling-nan        0x7ff4000000000000  I   I   -   I' "table entries differ from IEEE 754"
}
