# The controls of pow, sourced by check.sh (see tests/core-math/lib.sh for `control` and
# `unit_control`): each makes pow wrong in one way and requires the tests to fail.
controls_pow() {
    control pow-table-ulp pow_matches_core_math src/pow/tables.rs 'b(0x3ff02c9a3e778061)' 'b(0x3ff02c9a3e778062)'
    control pow-log-table-ulp pow_matches_core_math src/pow/log_tables.rs 'b(0xbfcc2968558c2000)' 'b(0xbfcc2968558c2001)'
    control pow-accurate-t1-ulp pow_matches_core_math src/pow/dint_tables.rs 'd(0x8164d1f3bc030773, 0x7be56527bd14def5, 0, 0x0)' 'd(0x8164d1f3bc030774, 0x7be56527bd14def5, 0, 0x0)'
    control pow-accurate-log-ulp pow_matches_core_math src/pow/dint_log_tables.rs 'd(0x914a0fde7bcb2d12, 0x1429ed3aea197a5d, -2, 0x1)' 'd(0x914a0fde7bcb2d13, 0x1429ed3aea197a5d, -2, 0x1)'
    control pow-accurate-inverse-ulp pow_matches_core_math src/pow/dint_inverse_tables.rs 'd(0xaa00000000000000, 0x0, 0, 0x0)' 'd(0xaa00000000000001, 0x0, 0, 0x0)'
    control pow-last-log2-ulp pow_matches_core_math src/pow/qint_tables.rs '0xc9e3b39803f2f6af,' '0xc9e3b39813f2f6af,'
    control pow-last-q3-ulp pow_matches_core_math src/pow/qint_tables.rs 'q(0x8000000000000000, 0x0, 0x0, 0x262ce809, 0, 0x0)' 'q(0x8000000000000000, 0x1000000000, 0x0, 0x262ce809, 0, 0x0)'
    control pow-last-inverse-ulp pow_matches_core_math src/pow/qint_inverse_1.rs 'q(0xaf00000000000000, 0x0, 0x0, 0x0, 0, 0x0)' 'q(0xaf00000000000000, 0x10000000, 0x0, 0x0, 0, 0x0)'
    control pow-last-log-inv-ulp pow_matches_core_math src/pow/qint_log_inv_1_1.rs '        0xd5b6506cc17a01f1,' '        0xd5b6506cd17a01f1,'
    control pow-last-t1-ulp pow_matches_core_math src/pow/qint_t1_1.rs '        0x7be56527bd14def4,' '        0x7be56527cd14def4,'
    control pow-exact-low pow_matches_core_math src/pow/exact.rs 'if g_f <= -1075.0 {' 'if g_f <= -1074.0 {'
    control pow-exact-value pow_matches_core_math src/pow/exact.rs 'let r = to_double::<R, F>(k * s, flags);' 'let r = to_double::<R, F>(k * s + 1, flags);'
    control pow-split-fma pow_matches_core_math src/pow/pow_h.rs '(hi, round_fma::<M>(a, b, -hi))' '(hi, a * b - hi)'
    control pow-split-fma-exp pow_matches_core_math src/pow/fast.rs 'let zh = fma(LOG2H, -k, rh);' 'let zh = LOG2H * -k + rh;'
    control pow-split-fma-log pow_matches_core_math src/pow/fast.rs 'let z = fma(r, t, -1.0); // exact' 'let z = r * t - 1.0;'
    # The give-up of pow, which no known input reaches: a unit test.
    unit_control pow-unproven-unreported pow::tests::the_give_up_returns_the_closest_result src/pow/mod.rs 'Err(qint_tod::<R, F>(&qz, flags))' 'Ok(qint_tod::<R, F>(&qz, flags))'
    unit_control pow-unproven-approximation pow::tests::the_give_up_returns_the_closest_result src/pow/mod.rs 'Err(qint_tod::<R, F>(&qz, flags))' 'Err(-qint_tod::<R, F>(&qz, flags))'
    unit_control pow-unproven-unreported-directed pow::tests::the_give_up_is_the_same_in_every_mode src/pow/mod.rs 'Err(qint_tod::<R, F>(&qz, flags))' 'Ok(qint_tod::<R, F>(&qz, flags))'
    unit_control pow-unproven-tiny-directed pow::tests::decided_results_are_rounded_in_each_mode src/pow/mod.rs 'return Ok(round_sum::<R>(1.0, if qr.sgn == 0 { tiny } else { -tiny }));' 'return Ok(1.0);'

    # The rounding modes of pow (pow_with, src/pow/generic.rs and its helpers): each mode-dependent
    # decision of the C, made wrong in one directed mode, must be caught against the C run under
    # fesetround of that mode.
    # The rounding test of the first phase for a negative result: the mirrored mode taken as the mode.
    control pow-modes-negative-mirror modes::pow::upward_matches_core_math src/pow/status.rs 'RoundingMode::Upward => test_positive::<Downward>(eh, el, err),' 'RoundingMode::Upward => test_positive::<Upward>(eh, el, err),'
    # The C's own test where the shortcut gives up, made to accept every interval.
    control pow-modes-test-accepts modes::pow::upward_matches_core_math src/pow/status.rs 'let lo = round_sum::<R>(eh, round_fma::<R>(err, -eh, el));' 'let lo = round_sum::<R>(eh, round_fma::<R>(err, eh, el));'
    # The sum of the significand and its rounding term, plain instead of in the mode.
    control pow-modes-conversion-plain-sum modes::pow::downward_matches_core_math src/pow/convert.rs 'round_sum::<R>(f64::from_bits(r | u64::from(negative) << 63), rd)' 'f64::from_bits(r | u64::from(negative) << 63) + rd'
    # A subnormal result rounded away from zero whatever its sign, upward and downward.
    control pow-modes-subnormal-upward modes::pow::upward_matches_core_math src/pow/convert.rs 'hi += u64::from(!negative) & (sb | rb);' 'hi += sb | rb;'
    control pow-modes-subnormal-downward modes::pow::downward_matches_core_math src/pow/convert.rs 'hi += a.sgn & (sb | rb);' 'hi += sb | rb;'
    # The overflow and the underflow of the first phase, in the wrong mode.
    control pow-modes-overflow-downward-infinity modes::pow::downward_matches_core_math src/pow/generic.rs 'return Ok(overflow::<R>(s < 0.0));' 'return Ok(f64::INFINITY * s);'
    control pow-modes-underflow-upward-zero modes::pow::upward_matches_core_math src/pow/generic.rs 'return Ok(underflow::<R>(s < 0.0));' 'return Ok(0.0 * s);'
    # The sign of the result for an odd integer y (the generic body's copy of the special cases).
    control pow-modes-odd-integer-sign modes::pow::downward_matches_core_math src/pow/special.rs 's = CS[y_parity];' 's = CS[0];'
    # The exact cases: a power of two below the least subnormal, an integer of 54 bits converted to nearest
    # (3^34 is half way between two doubles), the square and the square root, in the mode.
    control pow-modes-exact-underflow modes::pow::upward_matches_core_math src/pow/exact.rs 'return Some(underflow::<R>(z.sgn != 0));' 'return Some(0.0);'
    # The old C's wrong result for (-2^-1024)^-1 in a directed mode (the overflow of the exact cases
    # took its sign after the sum, until b438e5e4), reproduced: the C at the pin and MPFR agree on the
    # correctly rounded result, so the port's is unconfirmed.
    control pow-modes-exact-negative-overflow modes::pow::upward_matches_core_math src/pow/exact.rs 'return Some(overflow::<R>(z.sgn != 0));' 'return Some(s as f64 * overflow::<R>(false));' 'UNCONFIRMED pow'
    control pow-modes-exact-midpoint modes::pow::upward_matches_core_math src/pow/exact.rs 'let (r, status) = int_to_f64::<R>(v);' 'let (r, status) = (v as f64, Status::NONE);'
    control pow-modes-square modes::pow::upward_matches_core_math src/pow/generic.rs 'let (z, status) = square::<R>(x);' 'let (z, status) = (x * x, Status::NONE);'
    control pow-modes-square-root modes::pow::downward_matches_core_math src/pow/generic.rs 'let (z, status) = sqrt::<R>(x);' 'let (z, status) = (x.sqrt(), Status::NONE);'

    # Of two NaN arguments (src/nan.rs: a signaling one before a quiet one, else the first): x taken
    # whatever y is, as the C's x + x and the port before 2026-12-13 do, in the nearest form (mod.rs)
    # and in a directed one (special.rs); and the second taken. Only the NaN rule sees them, on the
    # special inputs' pairs of NaNs.
    control pow-nan-x-before-signaling-y pow_matches_core_math src/pow/mod.rs 'return Ok(quieted_of_two(x, y));' 'return Ok(quieted(x));' 'NAN BITS'
    control pow-nan-x-before-signaling-y-directed modes::pow::downward_matches_core_math src/pow/special.rs 'return Special::Done(quieted_of_two(x, y));' 'return Special::Done(quieted(x));' 'NAN BITS'
    control pow-nan-second pow_matches_core_math src/pow/mod.rs 'return Ok(quieted_of_two(x, y));' 'return Ok(quieted_of_two(y, x));' 'NAN BITS'

    # The exception flags of pow (pow_status, src/pow/status.rs and the places of the C where they are
    # raised): each decision made wrong in one mode must be caught by the comparison with the flags the
    # C raises under fesetround of that mode.
    # An invalid flag dropped where a signaling y meets a NaN x (the C raises it by its comparison with
    # zero), and where x is a signaling NaN or a negative number with a y that is not an integer.
    control pow-status-invalid-y-signaling-of-nan exception_status::pow::nearest_matches_core_math src/pow/special.rs 'flags.raise(Status::INVALID); // y a signaling NaN, x a NaN' 'flags.raise(Status::NONE); // y a signaling NaN, x a NaN'
    control pow-status-invalid-x-signaling exception_status::pow::upward_matches_core_math src/pow/special.rs 'flags.raise(Status::INVALID); // x a signaling NaN' 'flags.raise(Status::NONE); // x a signaling NaN'
    control pow-status-invalid-y-signaling exception_status::pow::downward_matches_core_math src/pow/special.rs 'flags.raise(Status::INVALID); // y a signaling NaN, x not' 'flags.raise(Status::NONE); // y a signaling NaN, x not'
    control pow-status-invalid-negative-fraction exception_status::pow::toward_zero_matches_core_math src/pow/special.rs 'flags.raise(Status::INVALID); // x < 0, y not an integer' 'flags.raise(Status::NONE); // x < 0, y not an integer'
    # Division by zero dropped, for each of the four cases of a zero x (an odd negative y or not, either sign).
    control pow-status-divide-by-zero-plus-zero-odd exception_status::pow::nearest_matches_core_math src/pow/special.rs 'flags.raise(Status::DIVIDE_BY_ZERO); // x = +0, y a negative odd integer' 'flags.raise(Status::NONE); // x = +0, y a negative odd integer'
    control pow-status-divide-by-zero-plus-zero-even exception_status::pow::upward_matches_core_math src/pow/special.rs 'flags.raise(Status::DIVIDE_BY_ZERO); // x = +0, y < 0 not an odd integer' 'flags.raise(Status::NONE); // x = +0, y < 0 not an odd integer'
    control pow-status-divide-by-zero-minus-zero-odd exception_status::pow::downward_matches_core_math src/pow/special.rs 'flags.raise(Status::DIVIDE_BY_ZERO); // x = -0, y a negative odd integer' 'flags.raise(Status::NONE); // x = -0, y a negative odd integer'
    control pow-status-divide-by-zero-minus-zero-even exception_status::pow::toward_zero_matches_core_math src/pow/special.rs 'flags.raise(Status::DIVIDE_BY_ZERO); // x = -0, y < 0 not an odd integer' 'flags.raise(Status::NONE); // x = -0, y < 0 not an odd integer'
    # An exact result that raises inexact, where the first phase settles the result (nearest and the
    # directed modes have a path of their own).
    control pow-status-exact-raises-inexact exception_status::pow::nearest_matches_core_math src/pow/generic.rs 'let settled = !F::ON || !is_exact(x, y); // nearest' 'let settled = true; // nearest'
    # The overflow and the underflow of the first phase, without their flag.
    control pow-status-overflow-dropped exception_status::pow::upward_matches_core_math src/pow/status.rs 'Range::Overflow => Status::OVERFLOW | Status::INEXACT,' 'Range::Overflow => Status::INEXACT,'
    control pow-status-underflow-dropped exception_status::pow::downward_matches_core_math src/pow/status.rs 'Range::Underflow => Status::UNDERFLOW | Status::INEXACT,' 'Range::Underflow => Status::INEXACT,'
    # The inexact flag of the conversions of the second and last phases, dropped.
    control pow-status-inexact-dropped-second-phase exception_status::pow::toward_zero_matches_core_math src/pow/convert.rs 'flags.raise(Status::INEXACT); // dint_tod' 'flags.raise(Status::NONE); // dint_tod'
    control pow-status-inexact-dropped-last-phase exception_status::pow::nearest_matches_core_math src/pow/convert.rs 'flags.raise(Status::INEXACT); // qint_tod' 'flags.raise(Status::NONE); // qint_tod'
    # The underflow of the exact power of two below the least subnormal.
    control pow-status-exact-underflow exception_status::pow::upward_matches_core_math src/pow/exact.rs 'raise(flags, Status::UNDERFLOW | Status::INEXACT);' 'raise(flags, Status::INEXACT);'
    # A subnormal result that is not flagged tiny by the conversion of the second phase.
    control pow-status-subnormal-underflow exception_status::pow::nearest_matches_core_math src/pow/convert.rs 'if F::ON && underflow {' 'if F::ON && false {'
    # A result that is not pow_with's.
    control pow-status-wrong-result exception_status::pow::upward_matches_core_math src/pow/status.rs 'match pow_in::<R, Status>(x, y, &mut flags) {' 'match pow_in::<Nearest, Status>(x, y, &mut flags) {'
    # The adjudication of the differences from the C by MPFR (tests/oracle/adjudicate.rs). A port that is
    # wrong where MPFR agrees with the C is not accepted (the mutation of the first table's value is
    # the one of pow-table-ulp, which is caught by the comparison with the C and, here, named as
    # unconfirmed); a count of the C's deviations that is not the recorded one fails, for the results
    # and for the flags; a judgment that accepts a port MPFR does not agree with fails its own test.
    control pow-adjudicate-unconfirmed pow_matches_core_math src/pow/tables.rs 'b(0x3ff02c9a3e778061)' 'b(0x3ff02c9a3e778062)' 'UNCONFIRMED pow'
    control pow-adjudicate-count-results modes::pow::downward_matches_core_math tests/oracle/deviations.txt 'pow rounding downward' 'pow rounding downward c_wrong_result=1' 'tests/oracle/deviations.txt records'
    control pow-adjudicate-count-flags exception_status::pow::toward_zero_matches_core_math tests/oracle/deviations.txt 'pow status towardzero' 'pow status towardzero c_wrong_flags=1' 'tests/oracle/deviations.txt records'
    control pow-adjudicate-count-class exception_status::pow::nearest_matches_core_math tests/oracle/deviations.txt 'pow status nearest' 'pow status nearest c_missing_overflow=1' 'tests/oracle/deviations.txt records'
    control pow-adjudicate-port-disagrees adjudicate::tests::a_port_that_disagrees_with_mpfr_is_never_accepted tests/oracle/adjudicate.rs '    if !super::run::same(port.0, correct.0) || port.1 != correct.1 {' '    if false {' 'assertion'
    control pow-adjudicate-c-agrees adjudicate::tests::an_input_where_all_three_agree_is_not_a_deviation tests/oracle/adjudicate.rs '    if result || flags {' '    if true {' 'assertion'
    # The rows of IEEE 754's table in which the C differs (`#! c_differs`, none at the pin) must be
    # exact: a row listed as differing where the C agrees fails.
    control pow-adjudicate-table-c-differs exception_status::pow::core_math_c_raises_the_flags_of_ieee_754_on_the_table tests/support/pow_status.txt '#! min_rows 150' '#! min_rows 150
#! c_differs two-pow-minus-one-thousand-twenty-two-point-five nearest' "no longer does"
    # The table of flags written from IEEE 754 (tests/support/pow_status.txt), wrong in one row: both the
    # port's test and the C's comparison with the table must fail.
    control pow-status-table-port pow::matches_the_table_in_upward_mode tests/support/pow_status.txt '0x4024000000000000  0x4079000000000000  OX  OX  OX  OX' '0x4024000000000000  0x4079000000000000  OX  X   OX  OX' "table entries differ from IEEE 754" status_tables
    control pow-status-table-c exception_status::pow::core_math_c_raises_the_flags_of_ieee_754_on_the_table tests/support/pow_status.txt '0x0000000000000000  0xbff0000000000000  Z   Z   Z   Z' '0x0000000000000000  0xbff0000000000000  Z   Z   -   Z' "table entries differ from IEEE 754"
}
