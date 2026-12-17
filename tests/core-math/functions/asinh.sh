# The controls of asinh, sourced by check.sh (see tests/core-math/lib.sh for `control` and
# `unit_control`): each makes asinh wrong in one way and requires the tests to fail.
controls_asinh() {
    control asinh-table-ulp asinh_matches_core_math src/asinh/tables.rs b\(0x3feea4b000000000\) b\(0x3feea4b000000001\)
    control asinh-refine-table-ulp asinh_matches_core_math src/asinh/log_tables.rs b\(0x3fc62e42faba0000\) b\(0x3fc62e42faba0001\)
    control asinh-split-fma asinh_matches_core_math src/asinh/mod.rs 'let dx = fma(r, tf, -1.0);' 'let dx = r * tf - 1.0;'
    # The directed modes' own copy of the fast path (src/asinh/fast.rs): one fused multiply-add split.
    control asinh-fast-split-fma modes::asinh::upward_matches_core_math src/asinh/fast.rs 'let dx = fma(r, tf, -1.0);' 'let dx = r * tf - 1.0;'
    unit_control asinh-unit-fast-split-fma asinh::modes::tests::the_shared_fast_path_is_the_plain_functions src/asinh/fast.rs 'let dx = fma(r, tf, -1.0);' 'let dx = r * tf - 1.0;'
    # The rounding modes of asinh: each decision made wrong in one directed mode must be caught by
    # asinh_with in that mode against the C run under fesetround.
    control asinh-test-upper-only modes::asinh::upward_matches_core_math src/asinh/modes.rs 'let lb = round_sum::<R>(h, round_sum::<R>(l, -eps));' 'let lb = round_sum::<R>(h, round_sum::<R>(l, eps));'
    control asinh-test-lower-only modes::asinh::downward_matches_core_math src/asinh/modes.rs 'let ub = round_sum::<R>(h, round_sum::<R>(l, eps));' 'let ub = round_sum::<R>(h, round_sum::<R>(l, -eps));'
    # The decisions on a synthetic fast path with a known answer (the double h = 1.5 within eps of the
    # value or not): the pair test's error taken at 0.15 (the C's eps is conservative, so no argument
    # shows it in the results), its sign kept, and the C's test with one half of its interval.
    unit_control asinh-unit-scaled-error-narrow asinh::modes::tests::the_pair_test_on_a_synthetic_fast_path_toward_zero src/asinh/modes.rs 'round_pair_scaled::<R>(h, l, eps.abs())' 'round_pair_scaled::<R>(h, l, eps.abs() * 0.15)'
    unit_control asinh-unit-scaled-error-narrow-downward asinh::modes::tests::the_pair_test_on_a_synthetic_fast_path_downward src/asinh/modes.rs 'round_pair_scaled::<R>(h, l, eps.abs())' 'round_pair_scaled::<R>(h, l, eps.abs() * 0.15)'
    unit_control asinh-unit-eps-sign asinh::modes::tests::the_pair_test_decides_the_first_branch src/asinh/modes.rs 'round_pair_scaled::<R>(h, l, eps.abs())' 'round_pair_scaled::<R>(h, l, eps)'
    unit_control asinh-unit-c-test-upper-only asinh::modes::tests::the_c_test_on_a_synthetic_fast_path_upward src/asinh/modes.rs 'let lb = round_sum::<R>(h, round_sum::<R>(l, -eps));' 'let lb = round_sum::<R>(h, round_sum::<R>(l, eps));'
    unit_control asinh-unit-c-test-lower-only asinh::modes::tests::the_c_test_on_a_synthetic_fast_path_downward src/asinh/modes.rs 'let ub = round_sum::<R>(h, round_sum::<R>(l, eps));' 'let ub = round_sum::<R>(h, round_sum::<R>(l, -eps));'
    # The first branch's eps, the C's product computed in the mode, against the exact reference.
    unit_control asinh-unit-first-eps-plain-product asinh::modes::tests::the_first_eps_is_the_rounded_product_upward src/asinh/modes.rs 'round_product::<R>(b(0x3ca7900000000000), x2h * x)' 'b(0x3ca7900000000000) * (x2h * x)'
    unit_control asinh-unit-first-eps-scale asinh::modes::tests::the_first_eps_is_the_rounded_product_downward src/asinh/modes.rs 'round_product::<R>(b(0x3ca7900000000000), x2h * x)' 'round_product::<R>(b(0x3ca7900000000001), x2h * x)'
    unit_control asinh-unit-first-eps-cube asinh::modes::tests::the_first_eps_is_the_rounded_product_toward_zero src/asinh/modes.rs 'round_product::<R>(b(0x3ca7900000000000), x2h * x)' 'round_product::<R>(b(0x3ca7900000000000), x2h * x2h)'
    # The accurate paths' last sums, and the exceptional cases' (the C's `sgn*db[1] + sgn*db[2]`).
    control asinh-zero-final-sum-plain modes::asinh::upward_matches_core_math src/asinh/refine.rs 'round_sum::<R>(y0, y1)' 'y0 + y1'
    control asinh-refine-final-sum-plain modes::asinh::downward_matches_core_math src/asinh/refine.rs 'let res = round_sum::<R>(v0, v1);' 'let res = v0 + v1;'
    control asinh-database-sum-plain modes::asinh::upward_matches_core_math src/asinh/refine.rs 'f = round_sum::<R>(sgn * entry[1], sgn * entry[2]);' 'f = sgn * entry[1] + sgn * entry[2];'
    unit_control asinh-unit-database-sum-plain asinh::modes::tests::the_exceptional_cases_are_rounded_in_each_mode src/asinh/refine.rs 'f = round_sum::<R>(sgn * entry[1], sgn * entry[2]);' 'f = sgn * entry[1] + sgn * entry[2];'
    control asinh-database-low-sign modes::asinh::upward_matches_core_math src/asinh/refine.rs 'f = round_sum::<R>(sgn * entry[1], sgn * entry[2]);' 'f = round_sum::<R>(sgn * entry[1], -sgn * entry[2]);'
    # The index of the accurate path is from |lb| (the C's fabs): half of it is a wrong index, which the table lookup's
    # arithmetic catches (overflow checks are on in the check's builds).
    control asinh-refine-index-scale modes::asinh::toward_zero_matches_core_math src/asinh/fast.rs 'round_product::<R>(INV_LOG2, lb.abs())' 'round_product::<R>(INV_LOG2, lb.abs() * 0.5)' 'attempt to subtract with overflow'
    # The tiny range (the C's fma(-2^-60, x, x) in the mode, decided exactly): the helper's plain
    # operation, the wrong sign of the scale, the sign of zero.
    control asinh-tiny-plain-fma modes::asinh::downward_matches_core_math src/asinh/modes.rs 'return round_fma::<R>(-TINY_SCALE, x, x);' 'return crate::fma::fma(-TINY_SCALE, x, x);'
    control asinh-tiny-wrong-scale-sign modes::asinh::upward_matches_core_math src/asinh/modes.rs 'return round_fma::<R>(-TINY_SCALE, x, x);' 'return round_fma::<R>(TINY_SCALE, x, x);'
    unit_control asinh-unit-tiny-as-nearest asinh::modes::tests::the_tiny_range_toward_zero_is_the_closed_form src/asinh/modes.rs 'return round_fma::<R>(-TINY_SCALE, x, x);' 'return round_fma::<crate::Nearest>(-TINY_SCALE, x, x);'
    control asinh-tiny-minus-zero modes::asinh::downward_matches_core_math src/asinh/modes.rs 'return x; // +-0' 'return 0.0; // +-0'
    # The special cases of every mode; the NaN rule (src/nan.rs): a NaN argument returned unquieted.
    control asinh-nan-not-quieted modes::asinh::downward_matches_core_math src/asinh/modes.rs 'Approx::NonFinite => return quieted(x), // +-inf or nan' 'Approx::NonFinite => return x, // +-inf or nan' 'NAN BITS'
    control asinh-infinity-lost-sign modes::asinh::upward_matches_core_math src/asinh/modes.rs 'Approx::NonFinite => return quieted(x), // +-inf or nan' 'Approx::NonFinite => return x.abs(), // +-inf or nan'
    # The exception flags: each decision made wrong in one mode must be caught by the comparison with
    # the flags the C raises: the zeros taken as inexact, the infinities taken as inexact, underflow
    # dropped, its threshold moved, 2^-1022 as tiny in every mode or in the wrong modes, invalid
    # dropped for a signaling NaN, a spurious overflow, and a result that is not asinh_with's.
    control asinh-status-zero-inexact exception_status::asinh::nearest_matches_core_math src/asinh/status.rs 'if magnitude == 0 || magnitude == 0x7ff0_0000_0000_0000 {' 'if magnitude == 0x7ff0_0000_0000_0000 {'
    control asinh-status-infinity-inexact exception_status::asinh::toward_zero_matches_core_math src/asinh/status.rs 'if magnitude == 0 || magnitude == 0x7ff0_0000_0000_0000 {' 'if magnitude == 0 {'
    control asinh-status-underflow-dropped exception_status::asinh::nearest_matches_core_math src/asinh/status.rs 'return Status::INEXACT | Status::UNDERFLOW;' 'return Status::INEXACT;'
    control asinh-status-underflow-threshold exception_status::asinh::upward_matches_core_math src/asinh/status.rs 'if magnitude < 0x0010_0000_0000_0000 ||' 'if magnitude < 0x0020_0000_0000_0000 ||'
    control asinh-status-least-normal-always-tiny exception_status::asinh::nearest_matches_core_math src/asinh/status.rs '(magnitude == 0x0010_0000_0000_0000 && toward_zero)' '(magnitude == 0x0010_0000_0000_0000)'
    control asinh-status-least-normal-sign exception_status::asinh::upward_matches_core_math src/asinh/status.rs 'RoundingMode::Upward => negative,' 'RoundingMode::Upward => !negative,'
    control asinh-status-least-normal-downward exception_status::asinh::downward_matches_core_math src/asinh/status.rs 'RoundingMode::Downward => !negative,' 'RoundingMode::Downward => negative,'
    control asinh-status-least-normal-toward-zero exception_status::asinh::toward_zero_matches_core_math src/asinh/status.rs 'RoundingMode::TowardZero => true,' 'RoundingMode::TowardZero => false,'
    control asinh-status-invalid-dropped exception_status::asinh::nearest_matches_core_math src/asinh/status.rs 'if bits & (1 << 51) == 0 {' 'if bits & (1 << 51) == 2 {'
    control asinh-status-inexact-dropped exception_status::asinh::downward_matches_core_math src/asinh/status.rs '    Status::INEXACT' '    Status::NONE'
    control asinh-status-spurious-overflow exception_status::asinh::upward_matches_core_math src/asinh/status.rs '    Status::INEXACT' '    Status::INEXACT | Status::OVERFLOW'
    control asinh-status-wrong-result exception_status::asinh::upward_matches_core_math src/asinh/status.rs 'let result = asinh_with::<R>(x);' 'let result = asinh_with::<crate::Nearest>(x);'
    # The table of flags written from IEEE 754 (tests/support/asinh_status.txt), wrong in one row: both
    # the port's test and the C's comparison with the table must fail.
    control asinh-status-table-port asinh::matches_the_table_in_upward_mode tests/support/asinh_status.txt 'minus-least-normal   0x8010000000000000  X   UX  X   UX' 'minus-least-normal   0x8010000000000000  X   X   X   UX' "table entries differ from IEEE 754" status_tables
    control asinh-status-table-c exception_status::asinh::core_math_c_raises_the_flags_of_ieee_754_on_the_table tests/support/asinh_status.txt 'least-normal         0x0010000000000000  X   X   UX  UX' 'least-normal         0x0010000000000000  X   UX  UX  UX' "table entries differ from IEEE 754"
    # The accurate paths in the mode, every operation as the C's (src/asinh/exact.rs and refine.rs): the helpers against
    # the same formulas evaluated with the integer reference at each step (unit controls), and operations of the bodies, which
    # an input must be within about 2^-100 of a double to tell from round-to-nearest ones.
    unit_control asinh-helper-adddd-plain-sum asinh::modes::tests::the_helpers_round_each_operation_upward src/asinh/exact.rs '(s, add::<R>(low, add::<R>(xl, cl)))' '(s, low + add::<R>(xl, cl))'
    unit_control asinh-helper-mulddd-plain-sum asinh::modes::tests::the_helpers_round_each_operation_downward src/asinh/exact.rs 'let ahhl = add::<R>(round_fma::<R>(ch, xh, -ahhh), ahlh);' 'let ahhl = round_fma::<R>(ch, xh, -ahhh) + ahlh;'
    unit_control asinh-helper-horner-plain-sum asinh::modes::tests::the_helpers_round_each_operation_toward_zero src/asinh/exact.rs 'p = add::<R>(ci, mul::<R>(x, p));' 'p = ci + mul::<R>(x, p);'
    control asinh-refine-product-plain modes::asinh::upward_matches_core_math src/asinh/refine.rs 'let th = mul::<R>(t12, t34);' 'let th = t12 * t34;'
    control asinh-inputs-sqrt-plain modes::asinh::upward_matches_core_math src/asinh/exact.rs 'let ah = sqrt::<R>(th).0;' 'let ah = th.sqrt();'
    unit_control asinh-helper-muldd-acc-plain-product asinh::modes::tests::the_helpers_round_each_operation_upward src/asinh/exact.rs 'let alhh = mul::<R>(cl, xh);' 'let alhh = cl * xh;'
    unit_control asinh-helper-polydd-plain-sum asinh::modes::tests::the_polynomial_rounds_each_operation_upward src/asinh/exact.rs 'let th = add::<R>(ch, c[i][0]);' 'let th = ch + c[i][0];'
}
