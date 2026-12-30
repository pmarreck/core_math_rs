# The controls of atan2, sourced by check.sh (see tests/core-math/lib.sh for `control` and
# `unit_control`): each makes atan2 wrong in one way and requires the tests to fail.
controls_atan2() {
    # Of two NaN arguments (src/nan.rs: a signaling one before a quiet one, else the first): the
    # second always taken, and the first always taken, as before 2026-12-13. Only the NaN rule sees
    # them, on the special inputs' pairs of NaNs.
    control atan2-nan-second atan2_matches_core_math src/atan2/mod.rs 'return quieted_of_two(y0, x0);' 'return quieted_of_two(x0, y0);' 'NAN BITS'
    control atan2-nan-first-before-signaling atan2_matches_core_math src/atan2/mod.rs 'return quieted_of_two(y0, x0);' 'return f64::from_bits((if y0.is_nan() { iy } else { ix }) | 1 << 51);' 'NAN BITS'
    control atan2-table-ulp atan2_matches_core_math src/atan2/tables.rs b\(0x3f8fff555bbb7300\) b\(0x3f8fff555bbb7301\)
    control atan2-refine-table-ulp atan2_matches_core_math src/atan2/refine_tables.rs 0xb08498b17b88c39a, 0xb08498b17b88c39b,
    control atan2-split-fma atan2_matches_core_math src/atan2/mod.rs 'let zn = fma(-t0, x, y);' 'let zn = -t0 * x + y;'
    # atan2's exceptional cases (tint.h's exceptions), bypassed: the port gives up on the inputs
    # of atan2.wc that the C answers with y/x, which the harness reports as unproven. (The
    # controls of the give-up path itself are unit controls below: no known input reaches it
    # through the public functions.)
    control atan2-exceptions-bypassed atan2_matches_core_math src/atan2/tint.rs 'return quotient::<R>(y, x);' 'return 0.0;'
    unit_control atan2-exceptions-no-scaling atan2::known::tests::upstreams_exceptional_families_give_mpfrs_result src/atan2/tint.rs 'if y.is_subnormal() {' 'if false {'
    unit_control atan2-exceptions-negative-x atan2::tint::tests::the_exceptional_cases_answer_the_quotient_in_the_mode src/atan2/tint.rs 'if x <= 0.0 {' 'if x == 0.0 {'
    # The exceptional cases' answer one ulp off, against MPFR's correctly rounded results: on the
    # 25 reported pairs, and on upstream's families (every entry, signs and scalings).
    unit_control atan2-exceptions-ulp atan2::known::tests::the_exceptional_cases_give_mpfrs_result src/atan2/tint.rs 'return quotient::<R>(y, x);' 'return f64::from_bits(quotient::<R>(y, x).to_bits() + 1);'
    unit_control atan2-exception-families-ulp atan2::known::tests::upstreams_exceptional_families_give_mpfrs_result src/atan2/tint.rs 'return quotient::<R>(y, x);' 'return f64::from_bits(quotient::<R>(y, x).to_bits() + 1);'

    # The two-argument path of the harness: the arguments swapped.
    control atan2-swapped-arguments atan2_matches_core_math tests/oracle/cases.rs 'port: Port::TryTwo(try_atan2, atan2),' 'port: Port::TryTwo(|y, x| try_atan2(x, y), |y, x| atan2(x, y)),'
    # atan2's give-up path, reached directly with undecided values: it must report them, with the
    # value correctly rounded (in each of the four modes) as the closest result.
    unit_control atan2-unproven-unreported atan2::tint::tests::the_give_up_reports_the_closest_result src/atan2/tint.rs 'if undecided { Err(r) }' 'if undecided { Ok(r) }'
    unit_control atan2-unproven-approximation atan2::tint::tests::the_give_up_reports_the_closest_result src/atan2/tint.rs '{ Err(r) }' '{ Err(-r) }'
    # atan2's table, one ulp off, caught by the comparison with MPFR: a nearest result, and a result
    # of a directed mode.
    unit_control atan2-known-nearest-ulp atan2::known::tests::the_table_matches_mpfr src/atan2/known.rs 'nearest: 0x3d0e000000000026,' 'nearest: 0x3d0e000000000027,'
    unit_control atan2-known-directed-ulp atan2::known::tests::the_table_matches_mpfr src/atan2/known.rs 'downward: 0x3d0e000000000025,' 'downward: 0x3d0e000000000024,'

    # The rounding modes of atan2 (atan2_with, src/atan2/modes.rs and the helpers): each
    # mode-dependent decision of the C, made wrong in one directed mode, must be caught against the C
    # run under fesetround of that mode.
    # The entry point of each mode calling another's body.
    control atan2-modes-entry-upward modes::atan2::upward_matches_core_math src/atan2/modes.rs 'let (Ok(r) | Err(r)) = atan2_upward(y, x);' 'let (Ok(r) | Err(r)) = atan2_downward(y, x);'
    control atan2-modes-entry-toward-zero modes::atan2::toward_zero_matches_core_math src/atan2/modes.rs 'let (Ok(r) | Err(r)) = atan2_toward_zero(y, x);' 'let (Ok(r) | Err(r)) = atan2_upward(y, x);'
    # The rounding test of the fast path: to nearest the C's own, made to accept every interval; in
    # a directed mode `decide`, made the nearest test, made to ignore the error bound of each stage,
    # and (the shared helpers, as tan's controls have them) taken in the wrong direction.
    control atan2-modes-nearest-test-accepts atan2_matches_core_math src/atan2/mod.rs 'let ub = h + (l + eps);' 'let ub = lb;'
    control atan2-modes-directed-nearest-test modes::atan2::upward_matches_core_math src/atan2/mod.rs 'if R::MODE == RoundingMode::Nearest {' 'if true {'
    control atan2-modes-first-eps-ignored modes::atan2::downward_matches_core_math src/atan2/mod.rs 'decide::<R>(h, l, eps)' 'decide::<R>(h, l, 0.0)'
    control atan2-modes-second-eps-zero modes::atan2::upward_matches_core_math src/atan2/mod.rs 'eps = b(0x3cd4000000000000) * (zh.abs() * z2 + b(0x3cc0000000000000));' 'eps = 0.0 * (zh.abs() * z2 + b(0x3cc0000000000000));'
    control atan2-upward-wrong-side modes::atan2::upward_matches_core_math src/rounding/decide.rs 'RoundingMode::Upward => i64::from(e_positive) * sign,' 'RoundingMode::Upward => i64::from(!e_positive) * sign,'
    control atan2-downward-wrong-side modes::atan2::downward_matches_core_math src/rounding/decide.rs 'RoundingMode::Downward => i64::from(!e_positive) * -sign,' 'RoundingMode::Downward => i64::from(e_positive) * -sign,'
    control atan2-toward-zero-wrong-side modes::atan2::toward_zero_matches_core_math src/rounding/decide.rs 'RoundingMode::TowardZero => -i64::from(s_positive != e_positive),' 'RoundingMode::TowardZero => -i64::from(s_positive == e_positive),'
    control atan2-scaled-downward-wrong-way modes::atan2::downward_matches_core_math src/rounding/scaled.rs 'RoundingMode::Downward => f64::from_bits(half_gap | SIGN),' 'RoundingMode::Downward => f64::from_bits(half_gap),'
    control atan2-scaled-toward-zero-wrong-sign modes::atan2::toward_zero_matches_core_math src/rounding/scaled.rs '_ => f64::from_bits(half_gap | (!bits & SIGN)),' '_ => f64::from_bits(half_gap | SIGN),'
    # The multiples of pi, their two parts summed plain instead of in the mode: pi (the zeros with
    # a negative x), -pi, pi/2 (an infinite y, or a zero x), -pi/2, and pi/4 and 3 pi/4 (two
    # infinities). And the sign of pi the accurate path gives for a quotient that underflows.
    control atan2-modes-pi-plain-sum modes::atan2::upward_matches_core_math src/atan2/mod.rs 'round_sum::<R>(PI_H, PI_L)' 'PI_H + PI_L'
    control atan2-modes-minus-pi-plain-sum modes::atan2::downward_matches_core_math src/atan2/mod.rs 'round_sum::<R>(-PI_H, -PI_L)' '-PI_H - PI_L'
    control atan2-modes-half-pi-plain-sum modes::atan2::upward_matches_core_math src/atan2/mod.rs 'round_sum::<R>(PI_OVER2_H, PI_OVER2_L)' 'PI_OVER2_H + PI_OVER2_L'
    control atan2-modes-minus-half-pi-plain-sum modes::atan2::downward_matches_core_math src/atan2/mod.rs 'round_sum::<R>(-PI_OVER2_H, -PI_OVER2_L)' '-PI_OVER2_H - PI_OVER2_L'
    control atan2-modes-quarter-pi-plain-sum modes::atan2::upward_matches_core_math src/atan2/mod.rs 'return round_sum::<R>(high.copysign(y0), low.copysign(y0));' 'return high.copysign(y0) + low.copysign(y0);'
    control atan2-modes-pi-sign-underflowed-quotient modes::atan2::upward_matches_core_math src/atan2/refine.rs 'return Ok(signed_pi::<R>(y <= 0.0));' 'return Ok(signed_pi::<R>(y > 0.0));'
    # The accurate path: the zero a quotient that underflows gives (the least subnormal where the
    # mode rounds away), the tiny exact quotient `t - 2^-54 t` in the mode and with the wrong sign,
    # the conversion's fused multiply-add and final product, its underflow and its overflow.
    control atan2-modes-underflowed-quotient-zero modes::atan2::upward_matches_core_math src/atan2/refine.rs 'let t = quotient::<R>(y, x);' 'let t = y / x;'
    control atan2-modes-tiny-quotient-plain modes::atan2::upward_matches_core_math src/atan2/refine.rs 'round_fma::<R>(t, -b(0x3c90000000000000), t)' 'f64::mul_add(t, -b(0x3c90000000000000), t)'
    control atan2-modes-tiny-quotient-sign modes::atan2::downward_matches_core_math src/atan2/refine.rs 'round_fma::<R>(t, -b(0x3c90000000000000), t)' 'round_fma::<R>(t, b(0x3c90000000000000), t)'
    control atan2-modes-conversion-plain-fma modes::atan2::upward_matches_core_math src/atan2/tint.rs 'h = round_fma::<R>(l, s, s * h);' 'h = f64::mul_add(l, s, s * h);'
    control atan2-modes-conversion-plain-product modes::atan2::toward_zero_matches_core_math src/atan2/tint.rs 'round_product::<R>(h, as_ldexp(1.0, i64::from(ex - 1)))' 'h * as_ldexp(1.0, i64::from(ex - 1))'
    control atan2-modes-conversion-underflow-plain modes::atan2::upward_matches_core_math src/atan2/tint.rs 'return Ok(round_product::<R>(least, 0.5));' 'return Ok(least * 0.5);'
    # (the branch is reached through atan2 only where RN and the mode agree, the quotient being decided first: a unit control)
    unit_control atan2-unit-conversion-underflow-mid-plain atan2::tint::tests::the_conversion_is_exact_rounding_in_every_mode src/atan2/tint.rs 'round_product::<R>(least, if mid { 0.5 } else { 0.75 })' 'least * (if mid { 0.5 } else { 0.75 })'
    control atan2-modes-exceptions-plain-quotient modes::atan2::downward_matches_core_math src/atan2/tint.rs 'return quotient::<R>(y, x);' 'return y / x;'
    unit_control atan2-unit-conversion-plain-fma atan2::tint::tests::the_conversion_is_exact_rounding_in_every_mode src/atan2/tint.rs 'h = round_fma::<R>(l, s, s * h);' 'h = f64::mul_add(l, s, s * h);'
    unit_control atan2-unit-conversion-plain-product atan2::tint::tests::the_conversion_is_exact_rounding_in_every_mode src/atan2/tint.rs 'round_product::<R>(h, as_ldexp(1.0, i64::from(ex - 1)))' 'h * as_ldexp(1.0, i64::from(ex - 1))'
    unit_control atan2-unit-conversion-underflow-plain atan2::tint::tests::the_conversion_is_exact_rounding_in_every_mode src/atan2/tint.rs 'return Ok(round_product::<R>(least, 0.5));' 'return Ok(least * 0.5);'
    unit_control atan2-unit-conversion-overflow atan2::tint::tests::the_conversion_is_exact_rounding_in_every_mode src/atan2/tint.rs 'return Ok(overflow::<R>(a.sgn != 0));' 'return Ok(f64::INFINITY.copysign(if a.sgn != 0 { -1.0 } else { 1.0 }));'
    # The first approximation of 1/a in the accurate path, in the mode: the low bits of the 192-bit
    # result used to be visible through the give-ups. Check the Newton step directly.
    unit_control atan2-unit-inverse-plain-division atan2::tint::tests::inverse_starts_in_the_requested_mode src/atan2/tint.rs 'quotient::<R>(1.0, a)' '1.0 / a'
    # The quotient in the mode (src/atan2/quotient.rs), against exact integer division: the final
    # step to the mode's result, the side of the exact quotient (for a positive and a negative
    # divisor), and the overflow.
    unit_control atan2-unit-quotient-nearest atan2::quotient::tests::quotients_are_rounded_exactly_in_every_mode src/atan2/quotient.rs 'directed::<R>(q, error)' 'q'
    unit_control atan2-unit-quotient-side atan2::quotient::tests::quotients_are_rounded_exactly_in_every_mode src/atan2/quotient.rs 'let exceeds_q = if x > 0.0 { below } else { above };' 'let exceeds_q = if x > 0.0 { above } else { below };'
    unit_control atan2-unit-quotient-overflow atan2::quotient::tests::quotients_are_rounded_exactly_in_every_mode src/atan2/quotient.rs 'return overflow::<R>(q < 0.0);' 'return q;'
    # atan2 in the directed modes against MPFR's correctly rounded results (unit tests): the zero a
    # quotient that underflows gives, and the pi of the zeros.
    unit_control atan2-unit-mpfr-underflowed-quotient atan2::modes::tests::atan2_matches_mpfr_in_every_mode src/atan2/refine.rs 'let t = quotient::<R>(y, x);' 'let t = y / x;'
    unit_control atan2-unit-mpfr-pi atan2::modes::tests::atan2_matches_mpfr_in_every_mode src/atan2/mod.rs 'round_sum::<R>(PI_H, PI_L)' 'PI_H + PI_L'
    # The results of the four modes of a pair must be the doubles around the angle.
    unit_control atan2-unit-bracket atan2::modes::tests::the_four_modes_bracket_the_angle src/atan2/mod.rs 'round_sum::<R>(-PI_H, -PI_L)' '-PI_H - PI_L'
    # The special values, whose results are exact zeros (the sign of the zero) or multiples of pi (the
    # sign, and the mode's rounding): atan2(+-0, +0), atan2(+-0, x > 0), atan2(y, +inf), and each sign
    # decision of the multiples of pi, in a directed mode where the sign decides the direction.
    control atan2-exact-zero-sign-of-zero atan2_matches_core_math src/atan2/mod.rs 'return y0;' 'return 0.0;'
    control atan2-exact-zero-quotient-sign atan2_matches_core_math src/atan2/mod.rs 'return y0 / x0;' 'return 0.0;'
    control atan2-exact-infinite-x-zero-sign atan2_matches_core_math src/atan2/mod.rs 'return 0.0f64.copysign(y0);' 'return 0.0;'
    control atan2-modes-pi-sign-minus-zero modes::atan2::upward_matches_core_math src/atan2/mod.rs 'return signed_pi::<R>(iy != 0);' 'return signed_pi::<R>(iy == 0);'
    control atan2-modes-pi-sign-negative-x modes::atan2::downward_matches_core_math src/atan2/mod.rs 'return signed_pi::<R>(iy >> 63 != 0);' 'return signed_pi::<R>(iy >> 63 == 0);'
    control atan2-modes-pi-sign-infinite-x modes::atan2::upward_matches_core_math src/atan2/mod.rs 'return signed_pi::<R>(y0.is_sign_negative());' 'return signed_pi::<R>(!y0.is_sign_negative());'
    control atan2-modes-half-pi-sign-zero-x modes::atan2::downward_matches_core_math src/atan2/mod.rs 'return signed_half_pi::<R>(y0 <= 0.0);' 'return signed_half_pi::<R>(y0 > 0.0);'
    control atan2-modes-half-pi-sign-infinite-y modes::atan2::upward_matches_core_math src/atan2/mod.rs 'return signed_half_pi::<R>(y0.is_sign_negative());' 'return signed_half_pi::<R>(!y0.is_sign_negative());'
    # The harness: MPFR's result read from the column of the mode (no input of the comparison is one
    # the C gives up on, so a test of the reader itself).
    control atan2-harness-mpfr-column giveup::mpfr_results_are_read_from_the_mode_column tests/oracle/giveup.rs '.nth(2 + 2 * column)' '.nth(2 + column)' 'column' oracle

    # The exception flags of atan2 (atan2_status, src/atan2/status.rs): each decision made wrong in
    # one mode must be caught by the comparison with the flags the C raises under fesetround of that
    # mode.
    # Invalid dropped for a signaling NaN in x, and in y; the zero-or-pi decision reversed, for a zero
    # y and for an infinite x.
    control atan2-status-invalid-x-dropped exception_status::atan2::nearest_matches_core_math src/atan2/status.rs 'let signaling = (aiy > INFINITY && iy & QUIET == 0) || (aix > INFINITY && ix & QUIET == 0);' 'let signaling = aiy > INFINITY && iy & QUIET == 0;'
    control atan2-status-invalid-y-dropped exception_status::atan2::upward_matches_core_math src/atan2/status.rs 'let signaling = (aiy > INFINITY && iy & QUIET == 0) || (aix > INFINITY && ix & QUIET == 0);' 'let signaling = aix > INFINITY && ix & QUIET == 0;'
    control atan2-status-zero-or-pi-reversed exception_status::atan2::downward_matches_core_math src/atan2/status.rs 'if ix >> 63 == 0 {' 'if ix >> 63 != 0 {'
    control atan2-status-zero-y-exact exception_status::atan2::toward_zero_matches_core_math src/atan2/status.rs 'return zero_or_pi(ix); // y is a zero' 'return Status::NONE; // y is a zero'
    control atan2-status-infinite-x-exact exception_status::atan2::nearest_matches_core_math src/atan2/status.rs 'return zero_or_pi(ix); // x is an infinity' 'return Status::NONE; // x is an infinity'
    # Underflow dropped; raised for 2^-1022; and the decision at 2^-1022 made wrong: the comparison made
    # strict where the mode rounds away from zero (the one quotient two doubles can make between
    # 2^-1022 (1 - 2^-53) and 2^-1022 is the lower end itself, so the other thresholds of that decision,
    # that of round-to-nearest, the sign and the mode toward zero, have no mutation that changes a flag:
    # for two doubles |y / x| is never in (2^-1022 (1 - 2^-53), 2^-1022))
    control atan2-status-underflow-dropped exception_status::atan2::upward_matches_core_math src/atan2/status.rs 'let tiny = magnitude < LEAST_NORMAL' 'let tiny = false && magnitude < LEAST_NORMAL'
    control atan2-status-underflow-least-normal exception_status::atan2::nearest_matches_core_math src/atan2/status.rs 'let tiny = magnitude < LEAST_NORMAL' 'let tiny = magnitude <= LEAST_NORMAL'
    control atan2-status-underflow-upward-strict exception_status::atan2::upward_matches_core_math src/atan2/status.rs 'RoundingMode::Upward if !negative => ratio_below(y0, x0, 53, true),' 'RoundingMode::Upward if !negative => ratio_below(y0, x0, 53, false),'
    control atan2-status-underflow-downward-strict exception_status::atan2::downward_matches_core_math src/atan2/status.rs 'RoundingMode::Downward if negative => ratio_below(y0, x0, 53, true),' 'RoundingMode::Downward if negative => ratio_below(y0, x0, 53, false),'
    control atan2-status-comparison-low exception_status::atan2::nearest_matches_core_math src/atan2/status.rs 'if s < k - 5 {' 'if s < k + 1 {'
    control atan2-status-comparison-high exception_status::atan2::upward_matches_core_math src/atan2/status.rs 'if s > k + 5 {' 'if s > k - 1 {'
    control atan2-status-wrong-result exception_status::atan2::upward_matches_core_math src/atan2/status.rs 'atan2_result::<R>(y, x)' 'atan2_result::<crate::Nearest>(y, x)'
    control atan2-status-entry-downward exception_status::atan2::downward_matches_core_math src/atan2/modes.rs 'RoundingMode::Downward => atan2_downward(y, x),' 'RoundingMode::Downward => atan2_upward(y, x),'
    # The table of flags written from IEEE 754 (tests/support/atan2_status.txt), wrong in one row: both
    # the port's test and the C's comparison with the table must fail, and a row of the underflow edge.
    control atan2-status-table-port atan2::matches_the_table_in_downward_mode tests/support/atan2_status.txt 'one-atan2-one                                   0x3ff0000000000000  0x3ff0000000000000  X   X   X   X' 'one-atan2-one                                   0x3ff0000000000000  0x3ff0000000000000  X   X   -   X' "table entries differ from IEEE 754" status_tables
    control atan2-status-table-c exception_status::atan2::core_math_c_raises_the_flags_of_ieee_754_on_the_table tests/support/atan2_status.txt 'signaling-nan-atan2-one                         0x7ff4000000000000  0x3ff0000000000000  I   I   I   I' 'signaling-nan-atan2-one                         0x7ff4000000000000  0x3ff0000000000000  I   I   -   I' "table entries differ from IEEE 754"
    control atan2-status-table-port-edge atan2::matches_the_table_in_upward_mode tests/support/atan2_status.txt 'least-normal-atan2-one                          0x0010000000000000  0x3ff0000000000000  X   X   UX  UX' 'least-normal-atan2-one                          0x0010000000000000  0x3ff0000000000000  X   UX  UX  UX' "table entries differ from IEEE 754" status_tables
    control atan2-status-table-port-unbounded-edge atan2::matches_the_table_in_nearest_mode tests/support/atan2_status.txt 'double-below-least-normal-in-unbounded-range    0x034fffffffffffff  0x4330000000000000  UX  UX  UX  UX' 'double-below-least-normal-in-unbounded-range    0x034fffffffffffff  0x4330000000000000  X   UX  UX  UX' "table entries differ from IEEE 754" status_tables
    # The exception flags, as units: the unbounded rounding at 2^-1022 against exact rational
    # arithmetic, in each mode.
    unit_control atan2-unit-underflow-upward atan2::status::tests::underflow_at_the_least_normal_is_the_exact_rounding_in_every_mode src/atan2/status.rs 'RoundingMode::Upward if !negative => ratio_below(y0, x0, 53, true),' 'RoundingMode::Upward if !negative => ratio_below(y0, x0, 53, false),'
    unit_control atan2-unit-underflow-comparison atan2::status::tests::the_comparison_with_the_thresholds_is_exact src/atan2/status.rs '        left <= right' '        left < right'
}

# verify_atan2: check.sh calls verify_NAME, when it is defined, for each function after its
# comparison lines. atan2's table against MPFR (unit test): all 25 inputs, with y positive and
# negated, in all four rounding modes, without a mismatch; the exceptional cases' answers on them
# against the table, in each mode; the exceptional families against MPFR and the C (the give-ups of
# both, in each mode); the give-up path reached directly; the conversion, the quotient and the
# modes' own checks.
verify_atan2() {
    local mpfr_line exceptions_line families_line giveup_line line
    # The lines are read from the start of the log's lines: run_tests captures each test's output, so they are whole (see run_tests).
    mpfr_line=$(grep -E '^mpfr-compare atan2 inputs=' "$log") || die "no comparison of the atan2 table with MPFR ran with fma=$mode"
    printf '  %s\n' "$mpfr_line"
    [[ $mpfr_line == 'mpfr-compare atan2 inputs=25 negated_inputs=25 modes=4 results=200 mismatches=0' ]] ||
        die "the atan2 table and MPFR disagree, or the comparison is short: $mpfr_line"
    exceptions_line=$(grep -E '^atan2 exceptions: ' "$log") || die "the atan2 exceptions test did not run with fma=$mode"
    printf '  %s\n' "$exceptions_line"
    [[ $exceptions_line == "atan2 exceptions: 50 pairs give MPFR's correctly rounded result in 4 modes" ]] ||
        die "the atan2 exceptions test is short: $exceptions_line"
    families_line=$(grep -E '^atan2 exception families: ' "$log") || die "the atan2 exception families test did not run with fma=$mode"
    printf '  %s\n' "$families_line"
    [[ $families_line == 'atan2 exception families: inputs=87572 subnormal_y=328 modes=4 all_exact_matches' ]] ||
        die "the atan2 exception families test is short, or its give-ups are not the known ones: $families_line"
    giveup_line=$(grep -E '^atan2 give-up: ' "$log") || die "the atan2 give-up test did not run with fma=$mode"
    printf '  %s\n' "$giveup_line"
    [[ $giveup_line == 'atan2 give-up: 8 undecided values report the closest result in each of four modes' ]] ||
        die "the atan2 give-up test is short: $giveup_line"
    line=$(grep -E '^atan2 give-ups against the C: ' "$log") || die "the atan2 give-ups were not compared with the C with fma=$mode"
    printf '  %s\n' "$line"
    [[ $line == 'atan2 give-ups against the C: inputs=87572 gave_up=0,0,0,0' ]] ||
        die "the atan2 give-ups differ from the C's: $line"
    line=$(grep -E '^mpfr-compare atan2 modes ' "$log") || die "atan2 in the four modes was not compared with MPFR with fma=$mode"
    printf '  %s\n' "$line"
    [[ $line =~ ^mpfr-compare\ atan2\ modes\ inputs=([0-9]+)\ modes=4\ results=([0-9]+)\ gave_up=0\ mismatches=0$ ]] && ((BASH_REMATCH[1] >= 1000000)) ||
        die "atan2 and MPFR disagree in some mode, or the comparison is short: $line"
    for pattern in '^atan2 quotient: [0-9]+ quotients rounded exactly in each of four modes$' \
        '^atan2 conversion: 4 x 600000 values rounded as exact integers are, in four modes$' \
        '^atan2 modes bracket: [0-9]+ pairs, four modes$' \
        '^atan2 underflow: the flag is the exact unbounded rounding on 4 x 400000 pairs$'; do
        line=$(grep -E "$pattern" "$log") || die "a unit test of atan2's modes did not run with fma=$mode: $pattern"
        printf '  %s\n' "$line"
    done
}
