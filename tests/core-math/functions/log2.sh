# The controls of log2, sourced by check.sh (see tests/core-math/lib.sh for `control` and
# `unit_control`): each makes log2 wrong in one way and requires the tests to fail.
controls_log2() {
    controls_log2_modes
    control log2-table-ulp log2_matches_core_math src/log2/tables.rs b\(0x3f9ffe3800000000\) b\(0x3f9ffe3800000001\)
    control log2-split-fma log2_matches_core_math src/log2/mod.rs 'let dxl = fma(r, tf, -o);' 'let dxl = r * tf - o;'
    control log2-modes-split-fma modes::log2::upward_matches_core_math src/log2/mod.rs 'let dx_low = fma(r, tf, -o);' 'let dx_low = r * tf - o;'
}

# The rounding modes and exception status of log2 (src/log2/modes.rs, src/log2/refine.rs,
# src/log2/status.rs, src/rounding/scaled.rs), as log's: each decision made wrong in one mode must be
# caught by log2_with and log2_status against the C run under fesetround of that mode.
controls_log2_modes() {
    # The rounding test of the fast path (round_pair_scaled): the direction of the half gap in one
    # directed mode, and toward zero's sign.
    control log2-scaled-downward-wrong-way modes::log2::downward_matches_core_math src/rounding/scaled.rs 'RoundingMode::Downward => f64::from_bits(half_gap | SIGN),' 'RoundingMode::Downward => f64::from_bits(half_gap),'
    control log2-scaled-toward-zero-wrong-sign modes::log2::toward_zero_matches_core_math src/rounding/scaled.rs '_ => f64::from_bits(half_gap | (!bits & SIGN)),' '_ => f64::from_bits(half_gap | SIGN),'
    # The error bound of the rounding test used too narrowly, where it is defined (both tests use it).
    control log2-error-bound-narrow modes::log2::toward_zero_matches_core_math src/log2/mod.rs 'const EPS: f64 = 2.64e-22;' 'const EPS: f64 = 2.64e-22 * 0.02;'
    # The C's own test in the mode (the sums rounded in the mode), as plain sums. The lower sum plain
    # changes the test only where the mode rounds it below the plain sum (downward, and toward zero
    # for a positive logarithm), the upper sum where the mode rounds it above (upward): the oracle
    # reaches the cases where the interval holds a double only by hard inputs for the directed modes
    # (its worst cases are for round-to-nearest), so these are unit controls, on an interval built around a double.
    unit_control log2-unit-c-test-lower-plain-downward log2::modes::tests::the_c_test_in_downward_mode_sends_an_interval_around_a_double_to_the_accurate_path src/log2/modes.rs 'let lb = round_sum::<R>(lh, round_sum::<R>(ll, -EPS));' 'let lb = lh + (ll - EPS);'
    unit_control log2-unit-c-test-upper-plain-upward log2::modes::tests::the_c_test_in_upward_mode_sends_an_interval_around_a_double_to_the_accurate_path src/log2/modes.rs 'let ub = round_sum::<R>(lh, round_sum::<R>(ll, EPS));' 'let ub = lh + (ll + EPS);'
    unit_control log2-unit-c-test-lower-plain-toward-zero log2::modes::tests::the_c_test_in_toward_zero_mode_sends_an_interval_around_a_double_to_the_accurate_path src/log2/modes.rs 'let lb = round_sum::<R>(lh, round_sum::<R>(ll, -EPS));' 'let lb = lh + (ll - EPS);'
    unit_control log2-unit-c-test-upper-plain-toward-zero log2::modes::tests::the_c_test_in_toward_zero_mode_sends_an_interval_around_a_double_to_the_accurate_path src/log2/modes.rs 'let ub = round_sum::<R>(lh, round_sum::<R>(ll, EPS));' 'let ub = lh + (ll + EPS);'
    # The accurate path: the table index from `ub` (its two sums in the mode; unit controls, since a
    # result of the accurate path does not depend on which neighboring table cell it takes), and the last sum.
    unit_control log2-unit-refine-index-plain-upward log2::refine::tests::the_index_upward_is_the_one_of_the_rounded_sums src/log2/refine.rs 'let v = round_sum::<R>(round_sum::<R>(a, -ed), b(0x3ff0000800000000)).to_bits();' 'let v = (a - ed + b(0x3ff0000800000000)).to_bits();'
    unit_control log2-unit-refine-index-plain-downward log2::refine::tests::the_index_downward_is_the_one_of_the_rounded_sums src/log2/refine.rs 'let v = round_sum::<R>(round_sum::<R>(a, -ed), b(0x3ff0000800000000)).to_bits();' 'let v = (a - ed + b(0x3ff0000800000000)).to_bits();'
    unit_control log2-unit-refine-index-first-sum-plain-toward-zero log2::refine::tests::the_index_toward_zero_is_the_one_of_the_rounded_sums src/log2/refine.rs 'let v = round_sum::<R>(round_sum::<R>(a, -ed), b(0x3ff0000800000000)).to_bits();' 'let v = round_sum::<R>(a - ed, b(0x3ff0000800000000)).to_bits();'
    control log2-refine-final-sum-plain-upward modes::log2::upward_matches_core_math src/log2/refine.rs 'round_sum::<R>(v1, v0)' 'v1 + v0'
    control log2-refine-final-sum-plain-downward modes::log2::downward_matches_core_math src/log2/refine.rs 'round_sum::<R>(v1, v0)' 'v1 + v0'
    control log2-refine-final-sum-plain-toward-zero modes::log2::toward_zero_matches_core_math src/log2/refine.rs 'round_sum::<R>(v1, v0)' 'v1 + v0'
    unit_control log2-unit-refine-final-sum-plain log2::modes::tests::the_fast_path_agrees_with_the_accurate_path_upward src/log2/refine.rs 'round_sum::<R>(v1, v0)' 'v1 + v0'
    # (Not controlled: a plain fma for muldd_acc's error term, which is exact in every mode, and polydd's last tail downward, which
    # no operand of the tests distinguishes: equivalent mutants.)
    # The accurate path's operations, each as the plain operation in a directed mode. The helpers' operations are
    # distinguished by unit tests on operands with full tails. No input of the oracle distinguishes any of them (the final
    # result moves only where the sign of a tail far below it decides: 24 oracle controls of the body's operations, run
    # first, all failed to fail), and the operations of the body itself (th, tl, dh, dl, sh, sl, the polynomial, the
    # table sums) are error-free transformations or exact sums whose rounding the next operation compensates: no
    # input of the 20,000 per mode of the pair test, nor of the oracle, moves (v1, v0) with one of them made plain.
    unit_control log2-unit-refine-adddd-sum-plain-upward log2::refine::tests::the_helpers_round_every_operation_upward src/log2/refine.rs 'let s = add::<R>(xh, ch);' 'let s = xh + ch;'
    unit_control log2-unit-refine-adddd-sum-plain-downward log2::refine::tests::the_helpers_round_every_operation_downward src/log2/refine.rs 'let s = add::<R>(xh, ch);' 'let s = xh + ch;'
    unit_control log2-unit-refine-adddd-sum-plain-toward-zero log2::refine::tests::the_helpers_round_every_operation_toward_zero src/log2/refine.rs 'let s = add::<R>(xh, ch);' 'let s = xh + ch;'
    unit_control log2-unit-refine-adddd-tail-plain-upward log2::refine::tests::the_helpers_round_every_operation_upward src/log2/refine.rs '(s, add::<R>(t, add::<R>(xl, cl)))' '(s, t + (xl + cl))'
    unit_control log2-unit-refine-adddd-tail-plain-downward log2::refine::tests::the_helpers_round_every_operation_downward src/log2/refine.rs '(s, add::<R>(t, add::<R>(xl, cl)))' '(s, t + (xl + cl))'
    unit_control log2-unit-refine-adddd-tail-plain-toward-zero log2::refine::tests::the_helpers_round_every_operation_toward_zero src/log2/refine.rs '(s, add::<R>(t, add::<R>(xl, cl)))' '(s, t + (xl + cl))'
    unit_control log2-unit-refine-muldd-product-plain-upward log2::refine::tests::the_helpers_round_every_operation_upward src/log2/refine.rs 'let ahlh = mul::<R>(ch, xl);' 'let ahlh = ch * xl;'
    unit_control log2-unit-refine-muldd-product-plain-downward log2::refine::tests::the_helpers_round_every_operation_downward src/log2/refine.rs 'let ahlh = mul::<R>(ch, xl);' 'let ahlh = ch * xl;'
    unit_control log2-unit-refine-muldd-product-plain-toward-zero log2::refine::tests::the_helpers_round_every_operation_toward_zero src/log2/refine.rs 'let ahlh = mul::<R>(ch, xl);' 'let ahlh = ch * xl;'
    unit_control log2-unit-refine-polydd-sum-plain-upward log2::refine::tests::the_helpers_round_every_operation_upward src/log2/refine.rs 'let th = add::<R>(ch, c[i][0]);' 'let th = ch + c[i][0];'
    unit_control log2-unit-refine-polydd-sum-plain-downward log2::refine::tests::the_helpers_round_every_operation_downward src/log2/refine.rs 'let th = add::<R>(ch, c[i][0]);' 'let th = ch + c[i][0];'
    unit_control log2-unit-refine-polydd-sum-plain-toward-zero log2::refine::tests::the_helpers_round_every_operation_toward_zero src/log2/refine.rs 'let th = add::<R>(ch, c[i][0]);' 'let th = ch + c[i][0];'
    unit_control log2-unit-refine-polydd-tail-plain-upward log2::refine::tests::the_helpers_round_every_operation_upward src/log2/refine.rs 'cl = add::<R>(cl, add::<R>(tl, c[i][1]));' 'cl += tl + c[i][1];'
    unit_control log2-unit-refine-polydd-tail-plain-toward-zero log2::refine::tests::the_helpers_round_every_operation_toward_zero src/log2/refine.rs 'cl = add::<R>(cl, add::<R>(tl, c[i][1]));' 'cl += tl + c[i][1];'
    unit_control log2-unit-muldd-order log2::refine::tests::the_double_double_helpers_in_nearest_are_the_plain_ones src/log2/refine.rs 'let ahhl = add::<R>(ahhl, add::<R>(alhh, ahlh));' 'let ahhl = add::<R>(add::<R>(ahhl, alhh), ahlh);'
    unit_control log2-unit-polydd-tail-order log2::refine::tests::the_double_double_helpers_in_nearest_are_the_plain_ones src/log2/refine.rs 'cl = add::<R>(cl, add::<R>(tl, c[i][1]));' 'cl = add::<R>(add::<R>(cl, tl), c[i][1]);'
    # The plain function keeps its own copy of the fast path (so that its machine code does not change),
    # the directed modes use `approximate`: a unit test compares them.
    unit_control log2-unit-kernel-copies-differ log2::modes::tests::the_fast_path_of_the_modes_is_the_plain_functions src/log2/mod.rs 'let tm = t | (0x3ffu64 << 52);' 'let tm = t | (0x3feu64 << 52);'
    unit_control log2-unit-plain-kernel-differs log2::modes::tests::the_fast_path_of_the_modes_is_the_plain_functions src/log2/mod.rs 'let tf = f64::from_bits(t);' 'let tf = f64::from_bits(t ^ 1);'
    # The exact case (a power of two: an integer in every mode, +0 for 1, never -0) and the special
    # cases, which are the same in every mode.
    control log2-one-negative-zero modes::log2::downward_matches_core_math src/log2/modes.rs 'return e as f64;' 'return if e == 0 { -0.0 } else { e as f64 };'
    control log2-exact-case-dropped modes::log2::upward_matches_core_math src/log2/modes.rs 'if t == 0 {' 'if t == 1 << 60 {'
    control log2-exact-case-off-by-ulp modes::log2::toward_zero_matches_core_math src/log2/modes.rs 'return e as f64;' 'return f64::from_bits((e as f64).to_bits() ^ (e != 0) as u64);'
    unit_control log2-unit-exact-case-dropped log2::modes::tests::a_power_of_two_gives_its_exponent_in_every_mode src/log2/modes.rs 'if t == 0 {' 'if t == 1 << 60 {'
    control log2-positive-zero-is-not-minus-infinity modes::log2::upward_matches_core_math src/log2/mod.rs 'if x == 0.0 {' 'if x == 1.0 {'
    control log2-negative-is-zero modes::log2::toward_zero_matches_core_math src/log2/mod.rs 'return Err(DEFAULT_NAN);' 'return Err(0.0);'
    control log2-negative-zero-is-nan modes::log2::downward_matches_core_math src/log2/mod.rs 'if t & (!0u64 >> 1) == 0 {' 'if t & (!0u64 >> 1) == 1 {'
    control log2-plus-infinity-negated modes::log2::upward_matches_core_math src/log2/mod.rs 'return Err(x);' 'return Err(-x);'
    control log2-nan-payload-dropped modes::log2::downward_matches_core_math src/log2/mod.rs 'return Err(quieted(x));' 'return Err(DEFAULT_NAN);'
    # The exception flags: each decision made wrong in one mode must be caught by the comparison with
    # the flags the C raises: division by zero for a zero, invalid for a negative number (infinity
    # included), a power of two as inexact (a normal one, a subnormal one, one the mask lets through,
    # 1, +inf), invalid dropped for a signaling NaN, the sign of a zero, and a result that is not
    # log2_with's.
    control log2-status-zero-invalid exception_status::log2::upward_matches_core_math src/log2/status.rs 'return Status::DIVIDE_BY_ZERO;' 'return Status::INVALID;'
    control log2-status-negative-zero exception_status::log2::downward_matches_core_math src/log2/status.rs 'if magnitude == 0 {' 'if bits == 0 {'
    control log2-status-minus-infinity exception_status::log2::nearest_matches_core_math src/log2/status.rs 'if bits >> 63 != 0 {' 'if bits >> 63 != 0 && magnitude < 0x7ff0_0000_0000_0000 {'
    control log2-status-power-of-two-inexact exception_status::log2::downward_matches_core_math src/log2/status.rs 'if is_power_of_two(bits) {' 'if is_power_of_two(bits) && bits == 0x3ff0_0000_0000_0000 {'
    control log2-status-one-inexact exception_status::log2::toward_zero_matches_core_math src/log2/status.rs 'if is_power_of_two(bits) {' 'if is_power_of_two(bits) && bits != 0x3ff0_0000_0000_0000 {'
    control log2-status-subnormal-power-inexact exception_status::log2::upward_matches_core_math src/log2/status.rs 'return bits.is_power_of_two();' 'return false;'
    control log2-status-mask-too-narrow exception_status::log2::nearest_matches_core_math src/log2/status.rs '    bits << 12 == 0' '    bits << 13 == 0'
    control log2-status-plus-infinity-inexact exception_status::log2::toward_zero_matches_core_math src/log2/status.rs 'return bits == 0x7ff0_0000_0000_0000;' 'return false;'
    control log2-status-invalid-dropped exception_status::log2::nearest_matches_core_math src/log2/status.rs 'if bits & (1 << 51) == 0 {' 'if bits & (1 << 51) == 2 {'
    control log2-status-wrong-result exception_status::log2::upward_matches_core_math src/log2/status.rs 'let result = log2_with::<R>(x);' 'let result = log2_with::<crate::Nearest>(x);'
    # The table of flags written from IEEE 754 (tests/support/log2_status.txt), wrong in one row: both
    # the port's test and the C's comparison with the table must fail.
    control log2-status-table-port log2::matches_the_table_in_upward_mode tests/support/log2_status.txt 'one                  0x3ff0000000000000  -   -   -   -' 'one                  0x3ff0000000000000  -   X   -   -' "table entries differ from IEEE 754" status_tables
    control log2-status-table-c exception_status::log2::core_math_c_raises_the_flags_of_ieee_754_on_the_table tests/support/log2_status.txt 'two                  0x4000000000000000  -   -   -   -' 'two                  0x4000000000000000  -   X   -   -' "table entries differ from IEEE 754"
    control log2-status-table-c-inexact exception_status::log2::core_math_c_raises_the_flags_of_ieee_754_on_the_table tests/support/log2_status.txt 'three                0x4008000000000000  X   X   X   X' 'three                0x4008000000000000  X   X   -   X' "table entries differ from IEEE 754"
}
