# The controls of erf, sourced by check.sh (see tests/core-math/lib.sh for `control` and
# `unit_control`): each makes erf wrong in one way and requires the tests to fail.
controls_erf() {
    control erf-table-ulp erf_matches_core_math src/erf/tables_c_2.rs 'b(0xbfc2274b86833f6e)' 'b(0xbfc2274b86833f6f)'
    control erf-accurate-table-ulp erf_matches_core_math src/erf/tables_c2_2.rs 'b(0x3fa5a08e85af27e0)' 'b(0x3fa5a08e85af27e1)'
    control erf-exception-ulp erf_matches_core_math src/erf/tables_exceptions_1.rs 'b(0x3cecb7727228d5e1)' 'b(0x3cecb7727228d5e2)'
    control erf-split-fma erf_matches_core_math src/erf/mod.rs '(hi, fma(a, b, -hi))' '(hi, a * b - hi)'
    # The NaN rule (src/nan.rs): a NaN argument returned as the default NaN (the C's payload-dropping
    # result), in the plain function and in the directed modes; an infinity that loses its sign.
    control erf-nan-payload-dropped erf_matches_core_math src/erf/mod.rs 'return quieted(x); // NaN' 'return crate::nan::DEFAULT_NAN; // NaN' 'NAN BITS'
    control erf-nan-payload-dropped-directed modes::erf::downward_matches_core_math src/erf/modes.rs 'return quieted(x); // NaN' 'return crate::nan::DEFAULT_NAN; // NaN' 'NAN BITS'
    control erf-infinity-sign-lost modes::erf::upward_matches_core_math src/erf/modes.rs 'return os; // +/-Inf' 'return 1.0; // +/-Inf'
    # The rounding modes of erf (src/erf/modes.rs): each decision made wrong in one directed mode must be
    # caught by erf_with in that mode against the C run under fesetround. The decision is the one sin, cos
    # and tan have (src/rounding/decide.rs): the step from the nearest double toward the side of the error,
    # in each mode.
    control erf-upward-wrong-side modes::erf::upward_matches_core_math src/rounding/decide.rs 'RoundingMode::Upward => i64::from(e_positive) * sign,' 'RoundingMode::Upward => i64::from(!e_positive) * sign,'
    control erf-downward-wrong-side modes::erf::downward_matches_core_math src/rounding/decide.rs 'RoundingMode::Downward => i64::from(!e_positive) * -sign,' 'RoundingMode::Downward => i64::from(e_positive) * -sign,'
    control erf-toward-zero-wrong-side modes::erf::toward_zero_matches_core_math src/rounding/decide.rs 'RoundingMode::TowardZero => -i64::from(s_positive != e_positive),' 'RoundingMode::TowardZero => -i64::from(s_positive == e_positive),'
    # The fast rounding test is the shared round_pair_scaled (src/rounding/scaled.rs): the direction of its
    # half gap in a directed mode and toward zero's sign.
    control erf-scaled-downward-wrong-way modes::erf::downward_matches_core_math src/rounding/scaled.rs 'RoundingMode::Downward => f64::from_bits(half_gap | SIGN),' 'RoundingMode::Downward => f64::from_bits(half_gap),'
    control erf-scaled-toward-zero-wrong-sign modes::erf::toward_zero_matches_core_math src/rounding/scaled.rs '_ => f64::from_bits(half_gap | (!bits & SIGN)),' '_ => f64::from_bits(half_gap | SIGN),'
    # A fast path that decides within the bound of a double (the accurate path's cases), one that ignores
    # the bound, and one that is given the bound with the sign of the argument (negative for a negative
    # argument, which every decision then passes).
    control erf-decide-threshold modes::erf::downward_matches_core_math src/rounding/decide.rs 'let decides = e.abs() > eps && s.is_finite();' 'let decides = e.abs() > 0.0 && s.is_finite();'
    control erf-err-ignored modes::erf::upward_matches_core_math src/erf/modes.rs 'decide::<R>(u, v, bound(u, err))' 'decide::<R>(u, v, 0.0)'
    control erf-bound-signed modes::erf::downward_matches_core_math src/erf/modes.rs 'u.abs() * (err * WIDEN)' 'u * (err * WIDEN)'
    unit_control erf-unit-bound-too-small erf::modes::tests::the_bound_covers_the_fast_path_error src/erf/modes.rs 'u.abs() * (err * WIDEN)' 'u.abs() * (err * 0.25)'
    # The accurate path's last operation (src/erf/modes.rs): the sum h + l as a plain sum (nearest, whatever
    # the mode), for each sign of the argument.
    control erf-accurate-plain-sum-upward modes::erf::upward_matches_core_math src/erf/modes.rs 'round_sum::<R>(h, l)' 'h + l'
    control erf-accurate-plain-sum-downward modes::erf::downward_matches_core_math src/erf/modes.rs 'round_sum::<R>(h, l)' 'h + l'
    control erf-accurate-plain-sum-toward-zero modes::erf::toward_zero_matches_core_math src/erf/modes.rs 'round_sum::<R>(h, l)' 'h + l'
    control erf-accurate-plain-sum-negative-upward modes::erf::upward_matches_core_math src/erf/modes.rs 'round_sum::<R>(-h, -l)' '(-h) + (-l)'
    control erf-accurate-plain-sum-negative-downward modes::erf::downward_matches_core_math src/erf/modes.rs 'round_sum::<R>(-h, -l)' '(-h) + (-l)'
    control erf-accurate-plain-sum-negative-toward-zero modes::erf::toward_zero_matches_core_math src/erf/modes.rs 'round_sum::<R>(-h, -l)' '(-h) + (-l)'
    # The tables of exceptions (src/erf/accurate.rs, 5 rows, whose tails are below 2^-104 in the third to
    # fifth: the directed modes reach them): the sign of a tail made wrong in each directed mode, and the
    # same in the table of the tiny range (src/erf/tables_exceptions_1.rs).
    control erf-exception-tail-sign-upward modes::erf::upward_matches_core_math src/erf/accurate.rs 'b(0xb93f86f37645446a),' 'b(0x393f86f37645446a),'
    control erf-exception-tail-sign-downward modes::erf::downward_matches_core_math src/erf/accurate.rs 'b(0xb93f86f37645446a),' 'b(0x393f86f37645446a),'
    control erf-exception-tail-sign-toward-zero modes::erf::toward_zero_matches_core_math src/erf/accurate.rs 'b(0xb906f6f53a83af6b),' 'b(0x3906f6f53a83af6b),'
    control erf-exception-tail-fifth-upward modes::erf::upward_matches_core_math src/erf/accurate.rs 'b(0x39603fa708a553b3),' 'b(0xb9603fa708a553b3),'
    control erf-tiny-exception-tail-sign-upward modes::erf::upward_matches_core_math src/erf/tables_exceptions_1.rs 'b(0x3568f9599a73ba4a),' 'b(0xb568f9599a73ba4a),'
    control erf-tiny-exception-tail-sign-downward modes::erf::downward_matches_core_math src/erf/tables_exceptions_1.rs 'b(0x3568f9599a73ba4a),' 'b(0xb568f9599a73ba4a),'
    unit_control erf-unit-exceptions-tail-sign erf::modes::tests::the_exceptions_are_rounded_in_each_mode src/erf/accurate.rs 'b(0xb93f86f37645446a),' 'b(0x393f86f37645446a),'
    # The saturation to +-1 (|x| above 0x1.7afb48dc96626p+2): the C's `os - 0x1p-54 * os` in the mode, as a
    # plain sum (nearest), with the product's sign changed, and with the threshold lowered to 5.75, where
    # erf(x) is not yet within half a unit of 1 from above.
    control erf-saturation-plain-sum-upward modes::erf::upward_matches_core_math src/erf/modes.rs 'return round_sum::<R>(os, -(b(0x3c90000000000000) * os));' 'return os - b(0x3c90000000000000) * os;'
    control erf-saturation-plain-sum-downward modes::erf::downward_matches_core_math src/erf/modes.rs 'return round_sum::<R>(os, -(b(0x3c90000000000000) * os));' 'return os - b(0x3c90000000000000) * os;'
    control erf-saturation-plain-sum-toward-zero modes::erf::toward_zero_matches_core_math src/erf/modes.rs 'return round_sum::<R>(os, -(b(0x3c90000000000000) * os));' 'return os - b(0x3c90000000000000) * os;'
    control erf-saturation-wrong-sign modes::erf::upward_matches_core_math src/erf/modes.rs 'return round_sum::<R>(os, -(b(0x3c90000000000000) * os));' 'return round_sum::<R>(os, b(0x3c90000000000000) * os);'
    control erf-saturation-threshold modes::erf::downward_matches_core_math src/erf/modes.rs 'if ux > 0x4017afb48dc96626 {' 'if ux > 0x4017000000000000 {'
    unit_control erf-unit-saturation-downward erf::modes::tests::the_saturation_downward_is_rounded src/erf/modes.rs 'return round_sum::<R>(os, -(b(0x3c90000000000000) * os));' 'return os - b(0x3c90000000000000) * os;'
    # The tiny range (|x| < 2^-61, the C's operations in the mode): the last operation rounded as in nearest
    # (without the residual, and with it), the range extended to 2^-20 (where erf(x) is more than a gap
    # below 2 x / sqrt(pi)), and a zero argument that loses its sign. The earlier operations of the C
    # (the tentative result y, the product h and its remainder, the low product, the residual sum) have
    # no control: made round-to-nearest one at a time, the results are the same on every input of the
    # oracle (the residual absorbs what each changes), so each would be an equivalent mutant on those
    # inputs. They stay in the code because the C does them in the mode.
    control erf-tiny-final-nearest-upward modes::erf::upward_matches_core_math src/erf/modes.rs 'round_fma::<R>(l, b(0x3950000000000000), y) // 0x1p-106' 'crate::fma::fma(l, b(0x3950000000000000), y) // 0x1p-106'
    control erf-tiny-final-nearest-downward modes::erf::downward_matches_core_math src/erf/modes.rs 'round_fma::<R>(l, b(0x3950000000000000), y) // 0x1p-106' 'crate::fma::fma(l, b(0x3950000000000000), y) // 0x1p-106'
    control erf-tiny-final-nearest-toward-zero modes::erf::toward_zero_matches_core_math src/erf/modes.rs 'round_fma::<R>(l, b(0x3950000000000000), y) // 0x1p-106' 'crate::fma::fma(l, b(0x3950000000000000), y) // 0x1p-106'
    control erf-tiny-final-without-residual modes::erf::upward_matches_core_math src/erf/modes.rs 'round_fma::<R>(l, b(0x3950000000000000), y) // 0x1p-106' 'y // 0x1p-106'
    control erf-tiny-threshold modes::erf::upward_matches_core_math src/erf/modes.rs 'if z < b(0x3c20000000000000) {' 'if z < b(0x3eb0000000000000) {'
    control erf-tiny-zero-sign modes::erf::downward_matches_core_math src/erf/modes.rs 'return x;' 'return 0.0;'
    unit_control erf-unit-tiny-as-nearest erf::modes::tests::the_tiny_range_upward_is_rounded_from_the_constant src/erf/modes.rs 'round_fma::<R>(l, b(0x3950000000000000), y) // 0x1p-106' 'crate::fma::fma(l, b(0x3950000000000000), y) // 0x1p-106'
    # The exception flags of erf (src/erf/status.rs): each decision made wrong in one mode must be caught
    # by the comparison with the flags the C raises under fesetround of that mode. Invalid dropped for a
    # signaling NaN, an infinity or a zero taken as inexact, underflow dropped, its threshold moved down by
    # one double and up to the least normal, the double at the threshold taken as tiny in the mode that
    # rounds away from zero and as exact in the others, the mode that rounds away chosen with the wrong
    # sign, the saturated results taken as exact, an overflow raised for a huge argument, and a result that
    # is not erf_with's.
    control erf-status-invalid-dropped exception_status::erf::nearest_matches_core_math src/erf/status.rs 'if ix & (1 << 51) == 0 {' 'if ix & (1 << 51) == 2 {'
    control erf-status-infinity-inexact exception_status::erf::nearest_matches_core_math src/erf/status.rs 'if aix == 0x7ff0_0000_0000_0000 || aix == 0 {' 'if aix == 0 {'
    control erf-status-zero-inexact exception_status::erf::nearest_matches_core_math src/erf/status.rs 'if aix == 0x7ff0_0000_0000_0000 || aix == 0 {' 'if aix == 0x7ff0_0000_0000_0000 {'
    control erf-status-underflow-dropped exception_status::erf::upward_matches_core_math src/erf/status.rs 'if aix < LAST_TINY || (aix == LAST_TINY && !away) {' 'if false {'
    control erf-status-underflow-below-threshold exception_status::erf::downward_matches_core_math src/erf/status.rs 'if aix < LAST_TINY || (aix == LAST_TINY && !away) {' 'if aix < LAST_TINY - 1 || (aix == LAST_TINY && !away) {'
    control erf-status-underflow-least-normal exception_status::erf::toward_zero_matches_core_math src/erf/status.rs 'if aix < LAST_TINY || (aix == LAST_TINY && !away) {' 'if aix < 0x0010_0000_0000_0000 {'
    control erf-status-underflow-above-threshold exception_status::erf::nearest_matches_core_math src/erf/status.rs 'if aix < LAST_TINY || (aix == LAST_TINY && !away) {' 'if aix <= LAST_TINY + 1 {'
    control erf-status-underflow-at-threshold-away exception_status::erf::upward_matches_core_math src/erf/status.rs 'if aix < LAST_TINY || (aix == LAST_TINY && !away) {' 'if aix <= LAST_TINY {'
    control erf-status-underflow-at-threshold-not-away exception_status::erf::downward_matches_core_math src/erf/status.rs 'if aix < LAST_TINY || (aix == LAST_TINY && !away) {' 'if aix < LAST_TINY || (aix == LAST_TINY && away) {'
    control erf-status-away-wrong-sign exception_status::erf::upward_matches_core_math src/erf/status.rs 'RoundingMode::Upward => x > 0.0,' 'RoundingMode::Upward => x < 0.0,'
    control erf-status-away-downward-wrong-sign exception_status::erf::downward_matches_core_math src/erf/status.rs 'RoundingMode::Downward => x < 0.0,' 'RoundingMode::Downward => x > 0.0,'
    control erf-status-saturation-exact exception_status::erf::upward_matches_core_math src/erf/status.rs 'let mut status = Status::INEXACT;' 'let mut status = if aix > 0x4017_afb4_8dc9_6626 { Status::NONE } else { Status::INEXACT };'
    control erf-status-overflow-raised exception_status::erf::toward_zero_matches_core_math src/erf/status.rs 'let mut status = Status::INEXACT;' 'let mut status = if aix > 0x7e00_0000_0000_0000 { Status::INEXACT | Status::OVERFLOW } else { Status::INEXACT };'
    control erf-status-wrong-result exception_status::erf::upward_matches_core_math src/erf/status.rs '(erf_with::<R>(x), flags::<R>(x))' '(erf_with::<crate::Nearest>(x), flags::<R>(x))'
    # The table of flags written from IEEE 754 (tests/support/erf_status.txt), wrong in one row: both the
    # port's test and the C's comparison with the table must fail.
    control erf-status-table-port erf::matches_the_table_in_downward_mode tests/support/erf_status.txt 'one                  0x3ff0000000000000  X   X   X   X' 'one                  0x3ff0000000000000  X   X   -   X' "table entries differ from IEEE 754" status_tables
    control erf-status-table-c exception_status::erf::core_math_c_raises_the_flags_of_ieee_754_on_the_table tests/support/erf_status.txt 'signaling-nan        0x7ff4000000000000  I   I   I   I' 'signaling-nan        0x7ff4000000000000  I   I   -   I' "table entries differ from IEEE 754"
    control erf-status-table-port-underflow erf::matches_the_table_in_upward_mode tests/support/erf_status.txt 'x0                   0x000e2dfc48da77b5  UX  X   UX  UX' 'x0                   0x000e2dfc48da77b5  UX  UX  UX  UX' "table entries differ from IEEE 754" status_tables
    control erf-status-table-c-underflow exception_status::erf::core_math_c_raises_the_flags_of_ieee_754_on_the_table tests/support/erf_status.txt 'minus-x0             0x800e2dfc48da77b5  UX  UX  X   UX' 'minus-x0             0x800e2dfc48da77b5  UX  UX  UX  UX' "table entries differ from IEEE 754"
}
