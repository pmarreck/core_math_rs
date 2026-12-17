# The controls of atanh, sourced by check.sh (see tests/core-math/lib.sh for `control` and
# `unit_control`): each makes atanh wrong in one way and requires the tests to fail.
controls_atanh() {
    control atanh-table-ulp atanh_matches_core_math src/atanh/tables.rs b\(0x3feea4b000000000\) b\(0x3feea4b000000001\)
    control atanh-refine-table-ulp atanh_matches_core_math src/atanh/refine_tables.rs b\(0x3fd3687a98aac000\) b\(0x3fd3687a98aac001\)
    control atanh-split-fma atanh_matches_core_math src/atanh/mod.rs 'let dx = fma(r, tf, -0.5);' 'let dx = r * tf - 0.5;'
    # The directed modes' own copy of the fast path (src/atanh/fast.rs): one fused multiply-add split.
    control atanh-fast-split-fma modes::atanh::upward_matches_core_math src/atanh/fast.rs 'let dx = fma(r, tf, -0.5);' 'let dx = r * tf - 0.5;'
    unit_control atanh-unit-fast-split-fma atanh::modes::tests::the_shared_fast_path_is_the_plain_functions src/atanh/fast.rs 'let dx = fma(r, tf, -0.5);' 'let dx = r * tf - 0.5;'
    # The rounding modes of atanh: each decision made wrong in one directed mode must be caught by
    # atanh_with in that mode against the C run under fesetround.
    control atanh-test-upper-only modes::atanh::upward_matches_core_math src/atanh/modes.rs 'let lb = round_sum::<R>(h, round_sum::<R>(l, -eps));' 'let lb = round_sum::<R>(h, round_sum::<R>(l, eps));'
    control atanh-test-lower-only modes::atanh::downward_matches_core_math src/atanh/modes.rs 'let ub = round_sum::<R>(h, round_sum::<R>(l, eps));' 'let ub = round_sum::<R>(h, round_sum::<R>(l, -eps));'
    # The decisions on a synthetic fast path with a known answer (the double h = 1.5 within eps of the
    # value or not): the pair test's error taken at 0.15 (the C's eps is conservative, so no argument
    # shows it in the results), its sign kept, and the C's test with one half of its interval.
    unit_control atanh-unit-scaled-error-narrow atanh::modes::tests::the_pair_test_on_a_synthetic_fast_path_toward_zero src/atanh/modes.rs 'round_pair_scaled::<R>(h, l, eps.abs())' 'round_pair_scaled::<R>(h, l, eps.abs() * 0.15)'
    unit_control atanh-unit-scaled-error-narrow-upward atanh::modes::tests::the_pair_test_on_a_synthetic_fast_path_upward src/atanh/modes.rs 'round_pair_scaled::<R>(h, l, eps.abs())' 'round_pair_scaled::<R>(h, l, eps.abs() * 0.15)'
    unit_control atanh-unit-eps-sign atanh::modes::tests::the_pair_test_on_a_synthetic_fast_path_downward src/atanh/modes.rs 'round_pair_scaled::<R>(h, l, eps.abs())' 'round_pair_scaled::<R>(h, l, eps)'
    unit_control atanh-unit-eps-sign-first-branch atanh::modes::tests::the_pair_test_decides_the_first_branch src/atanh/modes.rs 'round_pair_scaled::<R>(h, l, eps.abs())' 'round_pair_scaled::<R>(h, l, eps)'
    unit_control atanh-unit-c-test-upper-only atanh::modes::tests::the_c_test_on_a_synthetic_fast_path_upward src/atanh/modes.rs 'let lb = round_sum::<R>(h, round_sum::<R>(l, -eps));' 'let lb = round_sum::<R>(h, round_sum::<R>(l, eps));'
    unit_control atanh-unit-c-test-lower-only atanh::modes::tests::the_c_test_on_a_synthetic_fast_path_downward src/atanh/modes.rs 'let ub = round_sum::<R>(h, round_sum::<R>(l, eps));' 'let ub = round_sum::<R>(h, round_sum::<R>(l, -eps));'
    # The C's eps of each branch, computed in the mode, against the exact reference.
    unit_control atanh-unit-first-eps-plain-sum atanh::modes::tests::the_first_eps_is_the_rounded_expression_upward src/atanh/modes.rs 'round_product::<R>(x4, b(0x3cad000000000000)),' 'x4 * b(0x3cad000000000000),'
    unit_control atanh-unit-first-eps-outer-product atanh::modes::tests::the_first_eps_is_the_rounded_expression_downward src/atanh/modes.rs 'round_product::<R>(x, inner)' 'x * inner'
    unit_control atanh-unit-first-eps-scale atanh::modes::tests::the_first_eps_is_the_rounded_expression_toward_zero src/atanh/modes.rs 'b(0x3980000000000000),' 'b(0x3980000000000001),'
    unit_control atanh-unit-second-eps-plain-sum atanh::modes::tests::the_second_eps_is_the_rounded_sum_upward src/atanh/modes.rs 'round_sum::<R>(38e-24, dx2 * b(0x3ce0000000000000))' '38e-24 + dx2 * b(0x3ce0000000000000)'
    unit_control atanh-unit-second-eps-scale atanh::modes::tests::the_second_eps_is_the_rounded_sum_downward src/atanh/modes.rs 'round_sum::<R>(38e-24, dx2 * b(0x3ce0000000000000))' 'round_sum::<R>(38e-24, dx2 * b(0x3ce0000000000001))'
    # The accurate paths' last sums, and the exceptional cases' (the C's `sgn*db[1] + sgn*db[2]`).
    control atanh-zero-final-sum-plain modes::atanh::upward_matches_core_math src/atanh/refine.rs 'round_sum::<R>(y0, y1)' 'y0 + y1'
    control atanh-refine-final-sum-plain modes::atanh::downward_matches_core_math src/atanh/refine.rs 'let res = round_sum::<R>(v0, v1);' 'let res = v0 + v1;'
    control atanh-database-sum-plain modes::atanh::upward_matches_core_math src/atanh/refine.rs 'f = round_sum::<R>(sgn * entry[1], sgn * entry[2]);' 'f = sgn * entry[1] + sgn * entry[2];'
    unit_control atanh-unit-database-sum-plain atanh::modes::tests::the_exceptional_cases_are_rounded_in_each_mode src/atanh/refine.rs 'f = round_sum::<R>(sgn * entry[1], sgn * entry[2]);' 'f = sgn * entry[1] + sgn * entry[2];'
    control atanh-database-low-sign modes::atanh::upward_matches_core_math src/atanh/refine.rs 'f = round_sum::<R>(sgn * entry[1], sgn * entry[2]);' 'f = round_sum::<R>(sgn * entry[1], -sgn * entry[2]);'
    # The index of the accurate path is from |lh + ll| (the C's fabs), the sum in the mode: a negative
    # argument takes it signed, which the table lookup's arithmetic catches (overflow checks are on in
    # the check's builds).
    control atanh-refine-index-sign modes::atanh::toward_zero_matches_core_math src/atanh/fast.rs 'round_sum::<R>(self.h, self.l).abs()' 'round_sum::<R>(self.h, self.l)' 'attempt to subtract with overflow'
    # The tiny range (the C's fma(x, 2^-55, x) in the mode, decided exactly): the helper's plain
    # operation, the wrong sign of the scale, the argument returned as it is.
    control atanh-tiny-plain-fma modes::atanh::upward_matches_core_math src/atanh/modes.rs 'return round_fma::<R>(x, TINY_SCALE, x);' 'return crate::fma::fma(x, TINY_SCALE, x);'
    control atanh-tiny-wrong-scale-sign modes::atanh::downward_matches_core_math src/atanh/modes.rs 'return round_fma::<R>(x, TINY_SCALE, x);' 'return round_fma::<R>(x, -TINY_SCALE, x);'
    control atanh-tiny-returns-x modes::atanh::upward_matches_core_math src/atanh/modes.rs 'return round_fma::<R>(x, TINY_SCALE, x);' 'return x;'
    # The special cases of every mode; the NaN rule (src/nan.rs): a NaN argument returned unquieted, the
    # invalid result a NaN of another bit pattern than the default one.
    control atanh-pole-lost-sign modes::atanh::upward_matches_core_math src/atanh/fast.rs 'return Approx::Done(1.0f64.copysign(x) / 0.0);' 'return Approx::Done(1.0f64 / 0.0);'
    control atanh-above-one-is-zero modes::atanh::toward_zero_matches_core_math src/atanh/fast.rs 'return Approx::Done(DEFAULT_NAN);' 'return Approx::Done(0.0);'
    control atanh-nan-not-quieted modes::atanh::downward_matches_core_math src/atanh/fast.rs 'return Approx::Done(quieted(x)); // nan' 'return Approx::Done(x); // nan' 'NAN BITS'
    control atanh-invalid-nan-signed modes::atanh::upward_matches_core_math src/atanh/fast.rs 'return Approx::Done(DEFAULT_NAN);' 'return Approx::Done(f64::from_bits(x.to_bits() | (1 << 51)));' 'NAN BITS'
    # The exception flags: each decision made wrong in one mode must be caught by the comparison with
    # the flags the C raises: the zeros taken as inexact, the poles as invalid, the arguments beyond 1 as
    # inexact, underflow dropped, its threshold moved, invalid dropped for a signaling NaN, a spurious
    # overflow, and a result that is not atanh_with's.
    control atanh-status-zero-inexact exception_status::atanh::nearest_matches_core_math src/atanh/status.rs 'if magnitude == 0 {' 'if magnitude == 1 {'
    control atanh-status-pole-invalid exception_status::atanh::upward_matches_core_math src/atanh/status.rs 'return Status::DIVIDE_BY_ZERO;' 'return Status::INVALID;'
    control atanh-status-beyond-one-inexact exception_status::atanh::downward_matches_core_math src/atanh/status.rs 'if magnitude > 0x3ff0_0000_0000_0000 {' 'if magnitude > 0x4000_0000_0000_0000 {'
    control atanh-status-infinity-valid exception_status::atanh::toward_zero_matches_core_math src/atanh/status.rs 'if magnitude > 0x3ff0_0000_0000_0000 {' 'if magnitude > 0x3ff0_0000_0000_0000 && magnitude != 0x7ff0_0000_0000_0000 {'
    control atanh-status-underflow-dropped exception_status::atanh::nearest_matches_core_math src/atanh/status.rs 'return Status::INEXACT | Status::UNDERFLOW;' 'return Status::INEXACT;'
    control atanh-status-underflow-threshold exception_status::atanh::upward_matches_core_math src/atanh/status.rs 'if magnitude < 0x0010_0000_0000_0000 {' 'if magnitude < 0x0020_0000_0000_0000 {'
    control atanh-status-underflow-largest-subnormal exception_status::atanh::upward_matches_core_math src/atanh/status.rs 'if magnitude < 0x0010_0000_0000_0000 {' 'if magnitude < 0x000f_ffff_ffff_ffff {'
    control atanh-status-invalid-dropped exception_status::atanh::nearest_matches_core_math src/atanh/status.rs 'if bits & (1 << 51) == 0 {' 'if bits & (1 << 51) == 2 {'
    control atanh-status-inexact-dropped exception_status::atanh::downward_matches_core_math src/atanh/status.rs '    Status::INEXACT' '    Status::NONE'
    control atanh-status-spurious-overflow exception_status::atanh::upward_matches_core_math src/atanh/status.rs '    Status::INEXACT' '    Status::INEXACT | Status::OVERFLOW'
    control atanh-status-wrong-result exception_status::atanh::upward_matches_core_math src/atanh/status.rs 'let result = atanh_with::<R>(x);' 'let result = atanh_with::<crate::Nearest>(x);'
    # The table of flags written from IEEE 754 (tests/support/atanh_status.txt), wrong in one row: both
    # the port's test and the C's comparison with the table must fail.
    control atanh-status-table-port atanh::matches_the_table_in_upward_mode tests/support/atanh_status.txt 'below-least-normal   0x000fffffffffffff  UX  UX  UX  UX' 'below-least-normal   0x000fffffffffffff  UX  X   UX  UX' "table entries differ from IEEE 754" status_tables
    control atanh-status-table-c exception_status::atanh::core_math_c_raises_the_flags_of_ieee_754_on_the_table tests/support/atanh_status.txt 'one                  0x3ff0000000000000  Z   Z   Z   Z' 'one                  0x3ff0000000000000  Z   Z   -   Z' "table entries differ from IEEE 754"
    # The accurate paths in the mode, every operation as the C's (src/atanh/exact.rs and refine.rs): the helpers against
    # the same formulas evaluated with the integer reference at each step (unit controls), and operations of the bodies, which
    # an input must be within about 2^-100 of a double to tell from round-to-nearest ones.
    unit_control atanh-helper-adddd-plain-sum atanh::modes::tests::the_helpers_round_each_operation_upward src/atanh/exact.rs '(s, add::<R>(low, add::<R>(xl, cl)))' '(s, low + add::<R>(xl, cl))'
    unit_control atanh-helper-mulddd-plain-product atanh::modes::tests::the_helpers_round_each_operation_downward src/atanh/exact.rs '(hh, add::<R>(round_fma::<R>(ch, xh, -hh), mul::<R>(xl, ch)))' '(hh, add::<R>(round_fma::<R>(ch, xh, -hh), xl * ch))'
    unit_control atanh-helper-fasttwosub-plain atanh::modes::tests::the_helpers_round_each_operation_upward src/atanh/exact.rs 'let z = sub::<R>(x, s);' 'let z = x - s;'
    unit_control atanh-helper-horner-plain-sum atanh::modes::tests::the_helpers_round_each_operation_toward_zero src/atanh/exact.rs 'p = add::<R>(ci, mul::<R>(x, p));' 'p = ci + mul::<R>(x, p);'
    unit_control atanh-helper-muldd-acc-plain-product atanh::modes::tests::the_helpers_round_each_operation_upward src/atanh/exact.rs 'let alhh = mul::<R>(cl, xh);' 'let alhh = cl * xh;'
    unit_control atanh-helper-polydd-plain-sum atanh::modes::tests::the_polynomial_rounds_each_operation_downward src/atanh/exact.rs 'cl = add::<R>(cl, add::<R>(tl, c[i][1]));' 'cl = cl + add::<R>(tl, c[i][1]);'
}
