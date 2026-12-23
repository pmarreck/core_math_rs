# The controls of cos, sourced by check.sh (see tests/core-math/lib.sh for `control` and
# `unit_control`): each makes cos wrong in one way and requires the tests to fail.
controls_cos() {
    # cos(-inf) as its argument with the quiet bit set (the port's earlier NaN, negative), not the
    # default NaN of an invalid operation (src/nan.rs): only the NaN rule sees it.
    control cos-infinity-nan-signed cos_matches_core_math src/cos/mod.rs 'return DEFAULT_NAN; // +Inf or -Inf' 'return f64::from_bits(x.to_bits() | (1 << 51)); // +Inf or -Inf' 'NAN BITS'
    control cos-table-ulp cos_matches_core_math src/cos/tables_u1_2.rs 'b(0x3feed740e7684963)' 'b(0x3feed740e7684964)'
    control cos-u2-table-ulp cos_matches_core_math src/cos/tables_u2_2.rs 'b(0x3f8d738ffeab52ec)' 'b(0x3f8d738ffeab52ed)'
    control cos-accurate-table-ulp cos_matches_core_math src/cos/accurate_tables.rs '0xfffffb10b0d19f76_491a703231e0a12e' '0xfffffb10b0d19f76_491a703331e0a12e'
    control cos-reduction-table-ulp cos_matches_core_math src/cos/tables.rs '0x6dc91b8e909374b8' '0x6dc91b8e909374b9'
    control cos-split-fma cos_matches_core_math src/cos/mod.rs '(xh * cl + xl * ch) + fma(xh, ch, -ahhh)' '(xh * cl + xl * ch) + (xh * ch - ahhh)'
    control cos-split-fma-reduction cos_matches_core_math src/cos/mod.rs 'let rh = fma(k, PIH, x);' 'let rh = k * PIH + x;'
    # A unit test of the table of exceptions, which the fast path reaches only on their few arguments.
    unit_control cos-exception-ulp cos::accurate::tests::exceptions_are_rounded_correctly src/cos/accurate.rs 'round_sum::<R>(b(0x3fefffffffffff70), b(0x370b56666666666c))' 'round_sum::<R>(b(0x3fefffffffffff71), b(0x370b56666666666c))'
    # The rounding modes of cos (src/cos/modes.rs): each decision made wrong in one directed mode must
    # be caught by cos_with in that mode against the C run under fesetround. The decision is the one
    # sin has (src/rounding/decide.rs): the step from the nearest double toward the side of the error,
    # in each mode.
    control cos-upward-wrong-side modes::cos::upward_matches_core_math src/rounding/decide.rs 'RoundingMode::Upward => i64::from(e_positive) * sign,' 'RoundingMode::Upward => i64::from(!e_positive) * sign,'
    control cos-downward-wrong-side modes::cos::downward_matches_core_math src/rounding/decide.rs 'RoundingMode::Downward => i64::from(!e_positive) * -sign,' 'RoundingMode::Downward => i64::from(e_positive) * -sign,'
    control cos-toward-zero-wrong-side modes::cos::toward_zero_matches_core_math src/rounding/decide.rs 'RoundingMode::TowardZero => -i64::from(s_positive != e_positive),' 'RoundingMode::TowardZero => -i64::from(s_positive == e_positive),'
    # The fast rounding test is the shared round_pair_scaled (src/rounding/scaled.rs): the direction of its
    # half gap in a directed mode and toward zero's sign.
    control cos-scaled-downward-wrong-way modes::cos::downward_matches_core_math src/rounding/scaled.rs 'RoundingMode::Downward => f64::from_bits(half_gap | SIGN),' 'RoundingMode::Downward => f64::from_bits(half_gap),'
    control cos-scaled-toward-zero-wrong-sign modes::cos::toward_zero_matches_core_math src/rounding/scaled.rs '_ => f64::from_bits(half_gap | (!bits & SIGN)),' '_ => f64::from_bits(half_gap | SIGN),'
    # A fast path that decides within eps of a double (the accurate path's cases).
    control cos-decide-threshold modes::cos::downward_matches_core_math src/rounding/decide.rs 'let decides = e.abs() > eps && s.is_finite();' 'let decides = e.abs() > 0.0 && s.is_finite();'
    # The directed fast paths' own approximations (src/cos/approx.rs): the sine's polynomial of each path
    # with a sign changed.
    control cos-approx-moderate-polynomial modes::cos::upward_matches_core_math src/cos/approx.rs 'let sh = r * (1.0 - b(0x3fc55555553068f0) * r2);' 'let sh = r * (1.0 + b(0x3fc55555553068f0) * r2);'
    control cos-approx-large-polynomial modes::cos::downward_matches_core_math src/cos/approx.rs 'let sh = r * (b(0x401921fb54442d18) - b(0x4044abbcdb6b26d1) * r2);' 'let sh = r * (b(0x401921fb54442d18) + b(0x4044abbcdb6b26d1) * r2);'
    # The last addition of the accurate path as a plain sum, and the sums of its table of exceptions
    # (reached in a directed mode only: a unit test of the four arguments).
    control cos-accurate-plain-sum modes::cos::upward_matches_core_math src/cos/accurate.rs 'round_sum::<R>(a, bb)' 'a + bb'
    control cos-accurate-plain-sum-toward-zero modes::cos::toward_zero_matches_core_math src/cos/accurate.rs 'round_sum::<R>(a, bb)' 'a + bb'
    unit_control cos-exceptions-plain-sum cos::accurate::tests::exceptions_are_rounded_in_each_directed_mode src/cos/accurate.rs 'round_sum::<R>(b(0x3feffffffffff700), b(0x37cb5666666666c4))' 'b(0x3feffffffffff700) + b(0x37cb5666666666c4)'
    unit_control cos-exceptions-never-consulted cos::accurate::tests::exceptions_are_rounded_in_each_directed_mode src/cos/accurate.rs 'if d <= 3 {' 'if d <= 3 && d > 3 {'
    # The unit tests of the directed paths: the shared decision against the integer accurate path, and
    # the closed form of the tiny range.
    unit_control cos-unit-decide-nan-tail rounding::decide::tests::a_tail_that_is_not_a_number_is_declined src/rounding/decide.rs 'let decides = e.abs() > eps && s.is_finite();' 'let decides = e.abs() > eps;'
    # The vectors of the lemma of decide_exact (tests/proofs/vectors/decide_exact.txt) against the code: the tail taken from the
    # operands in the given order (exact only when the larger comes first), the finite test of the sum dropped, and the second copy
    # (sinpi) held to the first.
    unit_control decide-vectors-unordered proof_vectors::decide::the_decide_exact_vectors_are_what_the_code_computes src/rounding/decide.rs 'let e = small - (s - big);' 'let e = fl - (s - fh);'
    unit_control decide-vectors-finite-test proof_vectors::decide::the_decide_exact_vectors_are_what_the_code_computes src/rounding/decide.rs 'let decides = e.abs() > eps && s.is_finite();' 'let decides = e.abs() > eps;'
    unit_control decide-vectors-sinpi-copy proof_vectors::decide::the_decide_exact_vectors_are_what_the_code_computes src/sinpi/mod.rs 'let decides = e.abs() > eps && s.is_finite();' 'let decides = e.abs() > eps;'
    unit_control cos-unit-decide-upward cos::modes::tests::the_fast_path_agrees_with_the_accurate_path_upward src/rounding/decide.rs 'RoundingMode::Upward => i64::from(e_positive) * sign,' 'RoundingMode::Upward => i64::from(!e_positive) * sign,'
    unit_control cos-unit-tiny-as-nearest cos::modes::tests::the_tiny_range_toward_zero_is_the_closed_form src/cos/modes.rs 'return round_fma::<R>(x, -x, 1.0);' 'return round_fma::<crate::Nearest>(x, -x, 1.0);'
    # The tiny range (|x| < 2^-27, the C's fma(x, -x, 1.0) in the mode): rounded in another mode, the
    # product's sign changed (1 + x^2 goes above 1), the range extended to 2^-26.
    control cos-tiny-downward-as-upward modes::cos::downward_matches_core_math src/cos/modes.rs 'return round_fma::<R>(x, -x, 1.0);' 'return round_fma::<Upward>(x, -x, 1.0);'
    control cos-tiny-upward-as-downward modes::cos::upward_matches_core_math src/cos/modes.rs 'return round_fma::<R>(x, -x, 1.0);' 'return round_fma::<Downward>(x, -x, 1.0);'
    control cos-tiny-toward-zero-as-nearest modes::cos::toward_zero_matches_core_math src/cos/modes.rs 'return round_fma::<R>(x, -x, 1.0);' 'return round_fma::<crate::Nearest>(x, -x, 1.0);'
    control cos-tiny-plus-square modes::cos::upward_matches_core_math src/cos/modes.rs 'return round_fma::<R>(x, -x, 1.0);' 'return round_fma::<R>(x, x, 1.0);'
    control cos-tiny-threshold modes::cos::downward_matches_core_math src/cos/modes.rs 'if e < 0x3ff - 27 {' 'if e < 0x3ff - 26 {'
    # The special values: an infinity returned as itself instead of a NaN.
    control cos-infinity-not-nan modes::cos::upward_matches_core_math src/cos/modes.rs 'return DEFAULT_NAN; // +Inf or -Inf' 'return x; // +Inf or -Inf'
    # A NaN argument returned as the default NaN, as the C does (src/nan.rs keeps its payload), in the
    # plain function and in the directed modes: only the NaN rule sees it.
    control cos-nan-payload-dropped cos_matches_core_math src/cos/mod.rs 'return quieted(x); // NaN' 'return DEFAULT_NAN; // NaN' 'NAN BITS'
    control cos-nan-payload-dropped-directed modes::cos::downward_matches_core_math src/cos/modes.rs 'return quieted(x); // NaN' 'return DEFAULT_NAN; // NaN' 'NAN BITS'
    # The exception flags of cos (src/cos/status.rs): each decision made wrong in one mode must be caught
    # by the comparison with the flags the C raises under fesetround of that mode. Invalid dropped for an
    # infinity and for a signaling NaN, the zero taken as inexact, the subnormal arguments taken as exact,
    # the tiny range taken as exact, an underflow raised for a subnormal argument, and a result that is
    # not cos_with's.
    control cos-status-infinity-not-invalid exception_status::cos::nearest_matches_core_math src/cos/status.rs 'if aix == 0x7ff0_0000_0000_0000 {' 'if aix == 0x7ff0_0000_0000_0001 {'
    control cos-status-invalid-dropped exception_status::cos::nearest_matches_core_math src/cos/status.rs 'if ix & (1 << 51) == 0 {' 'if ix & (1 << 51) == 2 {'
    control cos-status-zero-inexact exception_status::cos::nearest_matches_core_math src/cos/status.rs 'if aix == 0 {' 'if aix == 1 {'
    control cos-status-inexact-subnormal exception_status::cos::nearest_matches_core_math src/cos/status.rs 'if aix == 0 {' 'if aix < 0x0010_0000_0000_0000 {'
    control cos-status-inexact-tiny exception_status::cos::downward_matches_core_math src/cos/status.rs 'if aix == 0 {' 'if aix < 0x3e40_0000_0000_0000 {'
    control cos-status-underflow-subnormal exception_status::cos::upward_matches_core_math src/cos/status.rs '    Status::INEXACT' '    if aix < 0x0010_0000_0000_0000 { Status::INEXACT | Status::UNDERFLOW } else { Status::INEXACT }'
    control cos-status-wrong-result exception_status::cos::upward_matches_core_math src/cos/status.rs '(cos_with::<R>(x), flags(x))' '(cos_with::<crate::Nearest>(x), flags(x))'
    # The table of flags written from IEEE 754 (tests/support/cos_status.txt), wrong in one row: both the
    # port's test and the C's comparison with the table must fail.
    control cos-status-table-port cos::matches_the_table_in_downward_mode tests/support/cos_status.txt 'one                  0x3ff0000000000000  X   X   X   X' 'one                  0x3ff0000000000000  X   X   -   X' "table entries differ from IEEE 754" status_tables
    control cos-status-table-c exception_status::cos::core_math_c_raises_the_flags_of_ieee_754_on_the_table tests/support/cos_status.txt 'signaling-nan        0x7ff4000000000000  I   I   I   I' 'signaling-nan        0x7ff4000000000000  I   I   -   I' "table entries differ from IEEE 754"
}
