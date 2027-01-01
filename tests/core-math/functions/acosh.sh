# The controls of acosh, sourced by check.sh (see tests/core-math/lib.sh for `control` and
# `unit_control`): each makes acosh wrong in one way and requires the tests to fail.
controls_acosh() {
    control acosh-table-ulp acosh_matches_core_math src/acosh/tables.rs b\(0x3feea4b000000000\) b\(0x3feea4b000000001\)
    control acosh-refine-table-ulp acosh_matches_core_math src/acosh/refine_tables.rs b\(0x3fce7f9c11f08000\) b\(0x3fce7f9c11f08001\)
    control acosh-split-fma acosh_matches_core_math src/acosh/mod.rs 'let dx = fma(r, tf, -1.0);' 'let dx = r * tf - 1.0;'
    # The directed modes' own copy of the fast path (src/acosh/fast.rs): one fused multiply-add split.
    unit_control acosh-fast-root-nearest acosh::modes::tests::fast_bounds_match_c_in_every_mode src/acosh/fast.rs 'first_branch_root::<R>(z)' 'first_branch_root::<crate::Nearest>(z)'
    unit_control acosh-fast-low-nearest acosh::modes::tests::fast_bounds_match_c_in_every_mode src/acosh/fast.rs 'let ll = dx + t3;' 'let ll = f::<R>(dx.v() + t3.v());'
    control acosh-fast-split-fma modes::acosh::upward_matches_core_math src/acosh/fast.rs 'let dx = fm(r, tf, f(-1.0));' 'let dx = r * tf - 1.0;'
    unit_control acosh-unit-fast-split-fma acosh::modes::tests::the_shared_fast_path_is_the_plain_functions src/acosh/fast.rs 'let dx = fm(r, tf, f(-1.0));' 'let dx = r * tf - 1.0;'
    # The rounding modes of acosh: each decision made wrong in one directed mode must be caught by
    # acosh_with in that mode against the C run under fesetround.
    # eps is widened to 2 eps in the test, so the narrowing is to 0.15 (0.3 hid it behind the widening).
    # The first branch's eps of the C, shortened to the 0x1.ffp-51 the C's own comment says fails (rndz).
    control acosh-test-upper-only modes::acosh::upward_matches_core_math src/acosh/modes.rs 'let lb = round_sum::<R>(h, round_sum::<R>(l, -eps));' 'let lb = round_sum::<R>(h, round_sum::<R>(l, eps));'
    control acosh-test-lower-only modes::acosh::downward_matches_core_math src/acosh/modes.rs 'let ub = round_sum::<R>(h, round_sum::<R>(l, eps));' 'let ub = round_sum::<R>(h, round_sum::<R>(l, -eps));'
    # The decisions on a synthetic fast path with a known answer (the double h = 1.5 within eps of the
    # value or not): the pair test's error taken at 0.15 (the C's eps is conservative, so no argument
    # shows it in the results), its sign kept, and the C's test with one half of its interval.
    unit_control acosh-unit-scaled-error-narrow acosh::modes::tests::the_pair_test_on_a_synthetic_fast_path_toward_zero src/acosh/modes.rs 'round_pair_scaled::<R>(h, l, eps.abs())' 'round_pair_scaled::<R>(h, l, eps.abs() * 0.15)'
    unit_control acosh-unit-scaled-error-narrow-upward acosh::modes::tests::the_pair_test_on_a_synthetic_fast_path_upward src/acosh/modes.rs 'round_pair_scaled::<R>(h, l, eps.abs())' 'round_pair_scaled::<R>(h, l, eps.abs() * 0.15)'
    unit_control acosh-unit-eps-sign acosh::modes::tests::the_pair_test_decides_the_first_branch src/acosh/modes.rs 'round_pair_scaled::<R>(h, l, eps.abs())' 'round_pair_scaled::<R>(h, l, eps)'
    unit_control acosh-unit-c-test-upper-only acosh::modes::tests::the_c_test_on_a_synthetic_fast_path_upward src/acosh/modes.rs 'let lb = round_sum::<R>(h, round_sum::<R>(l, -eps));' 'let lb = round_sum::<R>(h, round_sum::<R>(l, eps));'
    unit_control acosh-unit-c-test-lower-only acosh::modes::tests::the_c_test_on_a_synthetic_fast_path_downward src/acosh/modes.rs 'let ub = round_sum::<R>(h, round_sum::<R>(l, eps));' 'let ub = round_sum::<R>(h, round_sum::<R>(l, -eps));'
    # The first branch's eps, the C's difference computed in the mode, against the exact reference.
    unit_control acosh-unit-first-eps-plain-sum acosh::modes::tests::the_first_eps_is_the_rounded_difference_upward src/acosh/fast.rs 'round_sum::<R>(l * b(0x3cd0000000000000), -(b(0x3970000000000000) * h))' 'l * b(0x3cd0000000000000) - (b(0x3970000000000000) * h)'
    unit_control acosh-unit-first-eps-sign acosh::modes::tests::the_first_eps_is_the_rounded_difference_downward src/acosh/fast.rs 'round_sum::<R>(l * b(0x3cd0000000000000), -(b(0x3970000000000000) * h))' 'round_sum::<R>(l * b(0x3cd0000000000000), b(0x3970000000000000) * h)'
    unit_control acosh-unit-first-eps-scale acosh::modes::tests::the_first_eps_is_the_rounded_difference_toward_zero src/acosh/fast.rs 'round_sum::<R>(l * b(0x3cd0000000000000), -(b(0x3970000000000000) * h))' 'round_sum::<R>(l * b(0x3cd0000000000001), -(b(0x3970000000000000) * h))'
    # A row of the exceptional cases, its low part with the other sign: the oracle's worst cases include it.
    control acosh-database-low-sign modes::acosh::upward_matches_core_math src/acosh/refine_tables.rs 'b(0x3c80000000000000),' 'b(0xbc80000000000000),'
    control acosh-one-final-sum-plain modes::acosh::upward_matches_core_math src/acosh/refine.rs 'round_sum::<R>(y0, y1)' 'y0 + y1'
    control acosh-refine-final-sum-plain modes::acosh::downward_matches_core_math src/acosh/refine.rs 'let res = round_sum::<R>(v0, v1);' 'let res = v0 + v1;'
    control acosh-database-sum-plain modes::acosh::upward_matches_core_math src/acosh/refine.rs 'f = round_sum::<R>(entry[1], entry[2]);' 'f = entry[1] + entry[2];'
    unit_control acosh-unit-database-sum-plain acosh::modes::tests::the_exceptional_cases_are_rounded_in_each_mode src/acosh/refine.rs 'f = round_sum::<R>(entry[1], entry[2]);' 'f = entry[1] + entry[2];'
    # The first branch is decided by the pair test: eps taken with its sign sends every argument of the
    # branch to the C's test (right results, a slower path), which only this unit test sees.
    unit_control acosh-unit-accurate-path-downward acosh::modes::tests::the_fast_path_agrees_with_the_accurate_path_downward src/acosh/refine.rs 'let res = round_sum::<R>(v0, v1);' 'let res = v0 + v1;'
    # The special cases of every mode.
    control acosh-one-is-minus-zero modes::acosh::upward_matches_core_math src/acosh/modes.rs 'return 0.0; // x=1, +0 in every mode' 'return -0.0; // x=1, +0 in every mode'
    control acosh-below-one-is-zero modes::acosh::toward_zero_matches_core_math src/acosh/modes.rs 'return DEFAULT_NAN; // 0 <= x < 1' 'return 0.0; // 0 <= x < 1'
    control acosh-negative-is-infinity modes::acosh::downward_matches_core_math src/acosh/modes.rs 'return DEFAULT_NAN; // x < 0, -inf and -0 included' 'return f64::INFINITY; // x < 0, -inf and -0 included'
    # The NaN rule (src/nan.rs): a NaN argument returned unquieted, and an invalid operation returning a
    # NaN of another bit pattern than the default one.
    control acosh-nan-not-quieted modes::acosh::downward_matches_core_math src/acosh/modes.rs 'return quieted(x); // +inf or nan' 'return x; // +inf or nan' 'NAN BITS'
    control acosh-invalid-nan-signed modes::acosh::upward_matches_core_math src/acosh/modes.rs 'return DEFAULT_NAN; // x < 0, -inf and -0 included' 'return f64::from_bits(x.to_bits() | (1 << 51)); // x < 0, -inf and -0 included' 'NAN BITS'
    # The exception flags: each decision made wrong in one mode must be caught by the comparison with
    # the flags the C raises: below 1 taken as exact or as inexact, the argument 1 or +inf inexact,
    # invalid dropped for a signaling NaN, an invalid argument reported as a division by zero, and a
    # result that is not acosh_with's.
    control acosh-status-below-one-inexact exception_status::acosh::upward_matches_core_math src/acosh/status.rs 'if bits >> 63 != 0 || bits < 0x3ff0_0000_0000_0000 {' 'if bits >> 63 != 0 || bits < 0x3fe0_0000_0000_0000 {'
    control acosh-status-negative-inexact exception_status::acosh::downward_matches_core_math src/acosh/status.rs 'if bits >> 63 != 0 || bits < 0x3ff0_0000_0000_0000 {' 'if bits < 0x3ff0_0000_0000_0000 {'
    control acosh-status-one-inexact exception_status::acosh::nearest_matches_core_math src/acosh/status.rs 'if bits == 0x7ff0_0000_0000_0000 || bits == 0x3ff0_0000_0000_0000 {' 'if bits == 0x7ff0_0000_0000_0000 {'
    control acosh-status-infinity-inexact exception_status::acosh::toward_zero_matches_core_math src/acosh/status.rs 'if bits == 0x7ff0_0000_0000_0000 || bits == 0x3ff0_0000_0000_0000 {' 'if bits == 0x3ff0_0000_0000_0000 {'
    control acosh-status-invalid-as-divide-by-zero exception_status::acosh::upward_matches_core_math src/acosh/status.rs 'return Status::INVALID;' 'return Status::DIVIDE_BY_ZERO;'
    control acosh-status-invalid-dropped exception_status::acosh::nearest_matches_core_math src/acosh/status.rs 'if bits & (1 << 51) == 0 {' 'if bits & (1 << 51) == 2 {'
    control acosh-status-inexact-dropped exception_status::acosh::downward_matches_core_math src/acosh/status.rs '    Status::INEXACT' '    Status::NONE'
    control acosh-status-spurious-underflow exception_status::acosh::toward_zero_matches_core_math src/acosh/status.rs '    Status::INEXACT' '    Status::INEXACT | Status::UNDERFLOW'
    control acosh-status-wrong-result exception_status::acosh::upward_matches_core_math src/acosh/status.rs 'let result = acosh_with::<R>(x);' 'let result = acosh_with::<crate::Nearest>(x);'
    # The table of flags written from IEEE 754 (tests/support/acosh_status.txt), wrong in one row: both
    # the port's test and the C's comparison with the table must fail.
    control acosh-status-table-port acosh::matches_the_table_in_upward_mode tests/support/acosh_status.txt 'after-one            0x3ff0000000000001  X   X   X   X' 'after-one            0x3ff0000000000001  X   -   X   X' "table entries differ from IEEE 754" status_tables
    control acosh-status-table-c exception_status::acosh::core_math_c_raises_the_flags_of_ieee_754_on_the_table tests/support/acosh_status.txt 'one                  0x3ff0000000000000  -   -   -   -' 'one                  0x3ff0000000000000  -   -   X   -' "table entries differ from IEEE 754"
    # The accurate paths in the mode, every operation as the C's (src/acosh/exact.rs and refine.rs): the helpers against
    # the same formulas evaluated with the integer reference at each step (unit controls), and operations of the bodies, which
    # an input must be within about 2^-100 of a double to tell from round-to-nearest ones.
    unit_control acosh-helper-adddd-plain-sum acosh::exact::tests::the_helpers_round_each_operation_upward src/acosh/exact.rs '(s, add::<R>(l, add::<R>(xl, cl)))' '(s, l + add::<R>(xl, cl))'
    unit_control acosh-helper-mulddd-plain-sum acosh::exact::tests::the_helpers_round_each_operation_downward src/acosh/exact.rs '(ch, add::<R>(sub::<R>(ahhh, ch), ahhl))' '(ch, (ahhh - ch) + ahhl)'
    unit_control acosh-helper-horner-plain-sum acosh::exact::tests::the_helpers_round_each_operation_toward_zero src/acosh/exact.rs 'p = add::<R>(ci, mul::<R>(x, p));' 'p = ci + mul::<R>(x, p);'
    unit_control acosh-helper-muldd-acc-plain-product acosh::exact::tests::the_helpers_round_each_operation_upward src/acosh/exact.rs 'let alhh = mul::<R>(cl, xh);' 'let alhh = cl * xh;'
    unit_control acosh-helper-polydd-plain-sum acosh::exact::tests::the_polynomial_rounds_each_operation_upward src/acosh/exact.rs 'cl = add::<R>(cl, add::<R>(tl, c[i][1]));' 'cl = cl + add::<R>(tl, c[i][1]);'
}
