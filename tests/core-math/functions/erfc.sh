# The controls of erfc, sourced by check.sh (see tests/core-math/lib.sh for `control` and
# `unit_control`): each makes erfc wrong in one way and requires the tests to fail.
controls_erfc() {
    control erfc-table-ulp erfc_matches_core_math src/erfc/tables_c_2.rs 'b(0x3fefc67bcf2d7b8f' 'b(0x3fefc67bcf2d7b90'
    control erfc-accurate-table-ulp erfc_matches_core_math src/erfc/tables_c2_3.rs 'b(0x3fefffff9d446ccc' 'b(0x3fefffff9d446ccd'
    control erfc-exp-table-ulp erfc_matches_core_math src/erfc/tables_t1.rs 'b(0x3ff0e3ec32d3d1a2' 'b(0x3ff0e3ec32d3d1a3'
    control erfc-exp2-table-ulp erfc_matches_core_math src/erfc/tables_t2.rs 'b(0x3ff003779a95f959' 'b(0x3ff003779a95f95a'
    control erfc-asympt-table-ulp erfc_matches_core_math src/erfc/tables_t.rs 'b(0x3fe20dd75041e3fc' 'b(0x3fe20dd75041e3fd'
    control erfc-asympt-accurate-table-ulp erfc_matches_core_math src/erfc/tables_tacc.rs 'b(0x3fe20dd7503e730d' 'b(0x3fe20dd7503e730e'
    control erfc-exception-positive-ulp erfc_matches_core_math src/erfc/tables_exceptions_positive.rs 'b(0x3fefffffffffffef' 'b(0x3feffffffffffff0'
    control erfc-exception-negative-ulp erfc_matches_core_math src/erfc/tables_exceptions_negative.rs 'b(0x3ff000000000000b' 'b(0x3ff000000000000c'
    control erfc-exception-asympt-ulp erfc_matches_core_math src/erfc/tables_exceptions_asympt.rs 'b(0x22f5c4d8d179be8c' 'b(0x22f5c4d8d179be8d'
    control erfc-split-fma erfc_matches_core_math src/erfc/erf.rs '(hi, fma(a, b, -hi))' '(hi, a * b - hi)'
    control erfc-split-fma-exp-accurate erfc_matches_core_math src/erfc/exp_accurate.rs 'let mut yh = round_fma::<R>(-k as f64, LOG2HACC, xh);' 'let mut yh = -k as f64 * LOG2HACC + xh;'
    # The NaN rule (src/nan.rs) and the infinities: a NaN routed as an infinity, a NaN argument returned as
    # the default NaN (the C's payload-dropping result) in the directed modes, an infinity with the other
    # infinity's result.
    control erfc-negative-nan-routed-as-infinity erfc_matches_core_math src/erfc/mod.rs 'if t == 0xfff0000000000000 {' 'if t >= 0xfff0000000000000 {'
    control erfc-positive-nan-routed-as-infinity erfc_matches_core_math src/erfc/mod.rs 'if at == 0x7ff0000000000000 {' 'if at >= 0x7ff0000000000000 {'
    control erfc-nan-payload-dropped-negative-directed modes::erfc::downward_matches_core_math src/erfc/modes.rs 'return quieted(x); // -NaN' 'return crate::nan::DEFAULT_NAN; // -NaN' 'NAN BITS'
    control erfc-nan-payload-dropped-positive-directed modes::erfc::upward_matches_core_math src/erfc/modes.rs 'return quieted(x); // +NaN' 'return crate::nan::DEFAULT_NAN; // +NaN' 'NAN BITS'
    control erfc-minus-infinity-directed modes::erfc::toward_zero_matches_core_math src/erfc/modes.rs 'return 2.0; // -Inf' 'return 1.0; // -Inf'
    control erfc-plus-infinity-directed modes::erfc::upward_matches_core_math src/erfc/modes.rs 'return 0.0; // +Inf' 'return 1.0; // +Inf'
    # The rounding modes of erfc (src/erfc/modes.rs): each decision made wrong in one directed mode must be
    # caught by erfc_with in that mode against the C run under fesetround. The decision is the one sin, cos,
    # tan and erf have (src/rounding/decide.rs): the step from the nearest double toward the side of the
    # error, in each mode.
    control erfc-upward-wrong-side modes::erfc::upward_matches_core_math src/rounding/decide.rs 'RoundingMode::Upward => i64::from(e_positive) * sign,' 'RoundingMode::Upward => i64::from(!e_positive) * sign,'
    control erfc-downward-wrong-side modes::erfc::downward_matches_core_math src/rounding/decide.rs 'RoundingMode::Downward => i64::from(!e_positive) * -sign,' 'RoundingMode::Downward => i64::from(e_positive) * -sign,'
    control erfc-toward-zero-wrong-side modes::erfc::toward_zero_matches_core_math src/rounding/decide.rs 'RoundingMode::TowardZero => -i64::from(s_positive != e_positive),' 'RoundingMode::TowardZero => -i64::from(s_positive == e_positive),'
    control erfc-scaled-downward-wrong-way modes::erfc::downward_matches_core_math src/rounding/scaled.rs 'RoundingMode::Downward => f64::from_bits(half_gap | SIGN),' 'RoundingMode::Downward => f64::from_bits(half_gap),'
    # A fast path that decides within the bound of a double (the accurate path's cases), one that ignores
    # the bound, and one that is given it with the wrong sign (which every decision then passes).
    control erfc-decide-threshold modes::erfc::downward_matches_core_math src/rounding/decide.rs 'let decides = e.abs() > eps && s.is_finite();' 'let decides = e.abs() > 0.0 && s.is_finite();'
    control erfc-err-ignored modes::erfc::upward_matches_core_math src/erfc/modes.rs 'decide::<R>(h, l, err)' 'decide::<R>(h, l, 0.0)'
    control erfc-err-negated modes::erfc::downward_matches_core_math src/erfc/modes.rs 'decide::<R>(h, l, err)' 'decide::<R>(h, l, -err)'
    # The ranges the C decides before its fast path, as the C's operations in the mode: a plain operation
    # (nearest, whatever the mode), the sum's sign changed, and each threshold moved to where the value is
    # no longer within a gap of 1, 2 or 0 (the narrower ranges are not controlled: the fast path gives the
    # same results there).
    control erfc-near-two-plain-downward modes::erfc::downward_matches_core_math src/erfc/modes.rs 'return round_sum::<R>(2.0, -b(0x3c90000000000000));' 'return 2.0 - b(0x3c90000000000000);'
    control erfc-near-two-plain-toward-zero modes::erfc::toward_zero_matches_core_math src/erfc/modes.rs 'return round_sum::<R>(2.0, -b(0x3c90000000000000));' 'return 2.0 - b(0x3c90000000000000);'
    control erfc-near-two-wrong-sign modes::erfc::upward_matches_core_math src/erfc/modes.rs 'return round_sum::<R>(2.0, -b(0x3c90000000000000));' 'return round_sum::<R>(2.0, b(0x3c90000000000000));'
    control erfc-near-two-threshold modes::erfc::downward_matches_core_math src/erfc/modes.rs 'if t >= 0xc017744f8f74e94b {' 'if t >= 0xc010000000000000 {'
    control erfc-underflow-cutoff modes::erfc::upward_matches_core_math src/erfc/modes.rs 'if at >= 0x403b39dc41e48bfd {' 'if at >= 0x403a000000000000 {'
    control erfc-beyond-cutoff-plain-upward modes::erfc::upward_matches_core_math src/erfc/modes.rs 'return round_product::<R>(b(0x0000000000000001), 0.25);' 'return b(0x0000000000000001) * 0.25;'
    control erfc-above-one-plain-upward modes::erfc::upward_matches_core_math src/erfc/modes.rs 'return round_fma::<R>(-x, b(0x3c90000000000000), 1.0); // above 1' 'return crate::fma::fma(-x, b(0x3c90000000000000), 1.0); // above 1'
    control erfc-below-one-plain-downward modes::erfc::downward_matches_core_math src/erfc/modes.rs 'return round_fma::<R>(-x, b(0x3c90000000000000), 1.0); // below 1' 'return crate::fma::fma(-x, b(0x3c90000000000000), 1.0); // below 1'
    control erfc-below-one-plain-toward-zero modes::erfc::toward_zero_matches_core_math src/erfc/modes.rs 'return round_fma::<R>(-x, b(0x3c90000000000000), 1.0); // below 1' 'return crate::fma::fma(-x, b(0x3c90000000000000), 1.0); // below 1'
    control erfc-above-one-threshold modes::erfc::upward_matches_core_math src/erfc/modes.rs 'if b(0xbc9c5bf891b4ef6a) <= x {' 'if b(0xbcc0000000000000) <= x {'
    control erfc-below-one-threshold modes::erfc::downward_matches_core_math src/erfc/modes.rs 'if x <= b(0x3c8c5bf891b4ef6a) {' 'if x <= b(0x3cc0000000000000) {'
    unit_control erfc-unit-near-two-plain erfc::modes::tests::the_decided_ranges_downward src/erfc/modes.rs 'return round_sum::<R>(2.0, -b(0x3c90000000000000));' 'return 2.0 - b(0x3c90000000000000);'
    unit_control erfc-unit-beyond-cutoff-plain erfc::modes::tests::the_decided_ranges_upward src/erfc/modes.rs 'return round_product::<R>(b(0x0000000000000001), 0.25);' 'return b(0x0000000000000001) * 0.25;'
    # The accurate path (src/erfc/accurate.rs, asympt_accurate.rs, exp_accurate.rs, erf.rs) is the C's with
    # each operation in the mode. Its last sums as plain sums, its tables of exceptions with a tail's sign
    # changed or summed plainly (the rows with a tail below 2^-100 reach it in the directed modes), and its
    # arithmetic, in part, done in round-to-nearest, where the value of a hard case then differs from the
    # C's (the first of them, the erf of the positive branch, was found by the oracle). Thirteen mutants
    # that a run of the oracle (on the subset of 20000 random inputs and on every worst case) and of the
    # unit tests did not catch were removed, as equivalent on those inputs: the toward-zero mirror of the
    # scaled test's sign (erfc is positive, so the sign never differs), the difference `t - l` of the
    # branch below 1.7 as a plain one, the downward and the negative-branch erf and the Fast2Sum of the
    # accurate path done to nearest, the correction of the subnormal range (its difference, its sum and its
    # final sum) as plain operations, the asymptotic value, its exponential and the reduction product of
    # the exponential done to nearest, and the unit test of the exceptions' tail sign (which reads the
    # sign from the table it tests). Each of these operations is the C's in the mode in the code all the
    # same, and the one that mattered, the erf of the positive branch, has its control above.
    control erfc-accurate-plain-sum-positive-upward modes::erfc::upward_matches_core_math src/erfc/accurate.rs 'round_sum::<R>(h, l) // erfc(x) = 1 - erf(x)' 'h + l // erfc(x) = 1 - erf(x)'
    control erfc-accurate-plain-sum-negative-upward modes::erfc::upward_matches_core_math src/erfc/accurate.rs 'round_sum::<R>(h, l) // erfc(x) = 1 + erf(-x)' 'h + l // erfc(x) = 1 + erf(-x)'
    control erfc-accurate-erf-in-nearest-arithmetic modes::erfc::upward_matches_core_math src/erfc/accurate.rs 'cr_erf_accurate::<R>(x);' 'cr_erf_accurate::<crate::Nearest>(x);'
    control erfc-exception-positive-plain-sum-upward modes::erfc::upward_matches_core_math src/erfc/accurate.rs 'round_sum::<R>(EXCEPTIONS_POSITIVE[i][1], EXCEPTIONS_POSITIVE[i][2])' 'EXCEPTIONS_POSITIVE[i][1] + EXCEPTIONS_POSITIVE[i][2]'
    control erfc-exception-positive-tail-sign-upward modes::erfc::upward_matches_core_math src/erfc/tables_exceptions_positive.rs 'b(0x395ea7fa18173ab8),' 'b(0xb95ea7fa18173ab8),'
    control erfc-exception-positive-tail-sign-downward modes::erfc::downward_matches_core_math src/erfc/tables_exceptions_positive.rs 'b(0x395ea7fa18173ab8),' 'b(0xb95ea7fa18173ab8),'
    control erfc-exception-asympt-plain-sum-upward modes::erfc::upward_matches_core_math src/erfc/asympt_accurate.rs 'round_sum::<R>(EXCEPTIONS_ASYMPT[i][1], EXCEPTIONS_ASYMPT[i][2])' 'EXCEPTIONS_ASYMPT[i][1] + EXCEPTIONS_ASYMPT[i][2]'
    control erfc-exception-asympt-tail-sign-upward modes::erfc::upward_matches_core_math src/erfc/tables_exceptions_asympt.rs 'b(0x39438836346525ea),' 'b(0xb9438836346525ea),'
    control erfc-exception-asympt-tail-sign-downward modes::erfc::downward_matches_core_math src/erfc/tables_exceptions_asympt.rs 'b(0x39438836346525ea),' 'b(0xb9438836346525ea),'
    control erfc-asympt-special-plain-fma-downward modes::erfc::downward_matches_core_math src/erfc/asympt_accurate.rs 'round_fma::<R>(b(0x0000000000000001), -0.25, b(0x000667bd620fd95b))' 'crate::fma::fma(b(0x0000000000000001), -0.25, b(0x000667bd620fd95b))'
    control erfc-asympt-special-plain-fma-toward-zero modes::erfc::toward_zero_matches_core_math src/erfc/asympt_accurate.rs 'round_fma::<R>(b(0x0000000000000001), -0.25, b(0x000667bd620fd95b))' 'crate::fma::fma(b(0x0000000000000001), -0.25, b(0x000667bd620fd95b))'
    control erfc-asympt-sum-plain-upward modes::erfc::upward_matches_core_math src/erfc/asympt_accurate.rs 'ldexp::<R>(round_sum::<R>(h, l), e)' 'ldexp::<R>(h + l, e)'
    control erfc-asympt-ldexp-plain-upward modes::erfc::upward_matches_core_math src/erfc/asympt_accurate.rs 'scale_pow2::<R>(v, i64::from(e)).0' 'libm::ldexp(v, e)'
    control erfc-asympt-ldexp-plain-downward modes::erfc::downward_matches_core_math src/erfc/asympt_accurate.rs 'scale_pow2::<R>(v, i64::from(e)).0' 'libm::ldexp(v, e)'
    control erfc-asympt-reciprocal-plain modes::erfc::upward_matches_core_math src/erfc/asympt_accurate.rs 'let yh = round_div::<R>(1.0, x);' 'let yh = 1.0 / x;'
    unit_control erfc-unit-ldexp-plain erfc::modes::tests::the_subnormal_rounding_is_exact_upward src/erfc/asympt_accurate.rs 'scale_pow2::<R>(v, i64::from(e)).0' 'libm::ldexp(v, e)'
    unit_control erfc-unit-accurate-erf-in-nearest-arithmetic erfc::modes::tests::the_accurate_path_in_the_arithmetic_of_the_mode_rounds_a_hard_case_as_the_c_does src/erfc/accurate.rs 'cr_erf_accurate::<R>(x);' 'cr_erf_accurate::<crate::Nearest>(x);'
    # The exception flags of erfc (src/erfc/status.rs): each decision made wrong in one mode must be caught
    # by the comparison with the flags the C raises under fesetround of that mode.
    control erfc-status-invalid-dropped exception_status::erfc::nearest_matches_core_math src/erfc/status.rs 'if ix & (1 << 51) == 0 {' 'if ix & (1 << 51) == 2 {'
    control erfc-status-infinity-inexact exception_status::erfc::nearest_matches_core_math src/erfc/status.rs 'if aix == 0x7ff0_0000_0000_0000 || aix == 0 {' 'if aix == 0 {'
    control erfc-status-zero-inexact exception_status::erfc::nearest_matches_core_math src/erfc/status.rs 'if aix == 0x7ff0_0000_0000_0000 || aix == 0 {' 'if aix == 0x7ff0_0000_0000_0000 {'
    control erfc-status-underflow-dropped exception_status::erfc::upward_matches_core_math src/erfc/status.rs 'if (FIRST_TINY..0x8000_0000_0000_0000).contains(&ix) {' 'if false {'
    control erfc-status-underflow-threshold-up exception_status::erfc::downward_matches_core_math src/erfc/status.rs 'if (FIRST_TINY..0x8000_0000_0000_0000).contains(&ix) {' 'if (FIRST_TINY + 1..0x8000_0000_0000_0000).contains(&ix) {'
    control erfc-status-underflow-threshold-down exception_status::erfc::toward_zero_matches_core_math src/erfc/status.rs 'if (FIRST_TINY..0x8000_0000_0000_0000).contains(&ix) {' 'if (FIRST_TINY - 1..0x8000_0000_0000_0000).contains(&ix) {'
    control erfc-status-underflow-negative exception_status::erfc::nearest_matches_core_math src/erfc/status.rs 'if (FIRST_TINY..0x8000_0000_0000_0000).contains(&ix) {' 'if ix >= FIRST_TINY {'
    control erfc-status-underflow-beyond-cutoff-dropped exception_status::erfc::upward_matches_core_math src/erfc/status.rs 'if (FIRST_TINY..0x8000_0000_0000_0000).contains(&ix) {' 'if (FIRST_TINY..0x403b_39dc_41e4_8bfd).contains(&ix) {'
    control erfc-status-near-one-exact exception_status::erfc::downward_matches_core_math src/erfc/status.rs 'let mut status = Status::INEXACT;' 'let mut status = if aix < 0x3c9d_0000_0000_0000 { Status::NONE } else { Status::INEXACT };'
    control erfc-status-near-two-exact exception_status::erfc::upward_matches_core_math src/erfc/status.rs 'let mut status = Status::INEXACT;' 'let mut status = if ix >= 0xc017_744f_8f74_e94b { Status::NONE } else { Status::INEXACT };'
    control erfc-status-overflow-raised exception_status::erfc::toward_zero_matches_core_math src/erfc/status.rs 'let mut status = Status::INEXACT;' 'let mut status = if ix >= 0xc017_744f_8f74_e94b { Status::INEXACT | Status::OVERFLOW } else { Status::INEXACT };'
    control erfc-status-wrong-result exception_status::erfc::upward_matches_core_math src/erfc/status.rs '(erfc_with::<R>(x), flags(x))' '(erfc_with::<crate::Nearest>(x), flags(x))'
    # The table of flags written from IEEE 754 (tests/support/erfc_status.txt), wrong in one row: both the
    # port's test and the C's comparison with the table must fail.
    control erfc-status-table-port erfc::matches_the_table_in_downward_mode tests/support/erfc_status.txt 'one                  0x3ff0000000000000  X   X   X   X' 'one                  0x3ff0000000000000  X   X   -   X' "table entries differ from IEEE 754" status_tables
    control erfc-status-table-c exception_status::erfc::core_math_c_raises_the_flags_of_ieee_754_on_the_table tests/support/erfc_status.txt 'signaling-nan        0x7ff4000000000000  I   I   I   I' 'signaling-nan        0x7ff4000000000000  I   I   -   I' "table entries differ from IEEE 754"
    control erfc-status-table-port-underflow erfc::matches_the_table_in_upward_mode tests/support/erfc_status.txt 'first-tiny           0x403a8b12fc6e4892  UX  UX  UX  UX' 'first-tiny           0x403a8b12fc6e4892  UX  X   UX  UX' "table entries differ from IEEE 754" status_tables
    control erfc-status-table-c-underflow exception_status::erfc::core_math_c_raises_the_flags_of_ieee_754_on_the_table tests/support/erfc_status.txt 'last-normal          0x403a8b12fc6e4891  X   X   X   X' 'last-normal          0x403a8b12fc6e4891  UX  X   X   X' "table entries differ from IEEE 754"
}
