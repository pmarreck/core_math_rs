# The controls of log1p, sourced by check.sh (see tests/core-math/lib.sh for `control` and
# `unit_control`): each makes log1p wrong in one way and requires the tests to fail.
controls_log1p() {
    # A table constant one ulp off: the fast path's logarithm and reciprocal, and the accurate
    # path's factor.
    control log1p-lf-ulp log1p_matches_core_math src/log1p/tables.rs 'b(0xbfd5d5bde3994000)' 'b(0xbfd5d5bde3994001)'
    control log1p-rf-ulp log1p_matches_core_math src/log1p/tables.rs 'b(0x3ff6816818000000)' 'b(0x3ff6816818000001)'
    control log1p-rt-ulp log1p_matches_core_math src/log1p/tables.rs 'b(0x3ff6a09e68000000)' 'b(0x3ff6a09e68000001)'
    control log1p-ln-ulp log1p_matches_core_math src/log1p/refine_tables.rs 'b(0xbfd62e43033a8000)' 'b(0xbfd62e43033a8001)'
    # One fused multiply-add split into a multiplication and an addition.
    control log1p-split-fma log1p_matches_core_math src/log1p/mod.rs 'let l0 = fm(hx, x, x - ln1);' 'let l0 = hx * x + (x - ln1);'
    # A single nearest operation in a directed fast path can change the refinement seed.
    unit_control log1p-fast-square-nearest log1p::refine::tests::fast_bounds_match_c_in_every_mode src/log1p/mod.rs 'let x2 = x * x;' 'let x2 = f::<R>(x.v() * x.v());'
    unit_control log1p-fast-reduce-nearest log1p::refine::tests::reduction_product_matches_c src/log1p/mod.rs 'let dh = rs * t;' 'let dh = f::<R>(rs.v() * t.v());'
    control log1p-refine-split-fma log1p_matches_core_math src/log1p/refine.rs 'let tl = round_fma::<R>(t12, t34, -th);' 'let tl = sub::<R>(mul::<R>(t12, t34), th);'
    # The accurate path rounds every operation in the mode, as the C's under fesetround; each control
    # does one operation in round-to-nearest, and the double-double of the C (the digests of refine.rs,
    # recorded from the C run under fesetround) must differ in some directed mode. Not controlled, because
    # no input makes the mode of the operation visible in the pair (the mutated path gives the C's pair
    # on every input of the digests): the products of two entries of rt and of the first two constants by
    # je (exact), the product by the third constant, the sums of the table of logarithms, `ln22 + l[2]`,
    # the product that picks the table row, and the low operations of the polynomials (`mulddd`,
    # `polyddd`'s `fastsum`, the product `th * dtf`), whose rounding is 2^-106 below the pair.
    unit_control log1p-refine-product-th log1p::refine::tests::the_digest_of_twenty_thousand_pairs_in_every_mode_is_the_c_s src/log1p/refine.rs 'let th = mul::<R>(t12, t34);' 'let th = t12 * t34;'
    unit_control log1p-refine-product-dh log1p::refine::tests::the_digest_of_twenty_thousand_pairs_in_every_mode_is_the_c_s src/log1p/refine.rs 'let dh = mul::<R>(th, t);' 'let dh = th * t;'
    unit_control log1p-refine-product-sh log1p::refine::tests::the_digest_of_twenty_thousand_pairs_in_every_mode_is_the_c_s src/log1p/refine.rs 'let sh = mul::<R>(tl, t);' 'let sh = tl * t;'
    unit_control log1p-refine-product-xh-squared log1p::refine::tests::the_digest_of_twenty_thousand_pairs_in_every_mode_is_the_c_s src/log1p/refine.rs 'mul::<R>(xh, xh)' 'xh * xh'
    unit_control log1p-refine-product-small-square log1p::refine::tests::the_digest_of_twenty_thousand_pairs_in_every_mode_is_the_c_s src/log1p/refine.rs 'let mut x2h = mul::<R>(x, x);' 'let mut x2h = x * x;'
    unit_control log1p-refine-twosum log1p::refine::tests::the_digest_of_twenty_thousand_pairs_in_every_mode_is_the_c_s src/log1p/refine.rs 'twosum::<R>(1.0, x)' 'twosum::<crate::rounding::Nearest>(1.0, x)'
    unit_control log1p-refine-sum-double-double log1p::refine::tests::the_digest_of_twenty_thousand_pairs_in_every_mode_is_the_c_s src/log1p/refine.rs 'sum::<R>(ln21, ln20, sh, sl)' 'sum::<crate::rounding::Nearest>(ln21, ln20, sh, sl)'
    unit_control log1p-refine-fasttwosum-final log1p::refine::tests::the_digest_of_twenty_thousand_pairs_in_every_mode_is_the_c_s src/log1p/refine.rs 'fasttwosum::<R>(ln22, ln21)' 'fasttwosum::<crate::rounding::Nearest>(ln22, ln21)'
    unit_control log1p-refine-fastsum-x log1p::refine::tests::the_digest_of_twenty_thousand_pairs_in_every_mode_is_the_c_s src/log1p/refine.rs 'fastsum::<R>(xh, xl, sh, sl)' 'fastsum::<crate::rounding::Nearest>(xh, xl, sh, sl)'
    unit_control log1p-refine-polydd log1p::refine::tests::the_digest_of_twenty_thousand_pairs_in_every_mode_is_the_c_s src/log1p/refine.rs 'polydd::<R>(xh, xl, &CY, sl)' 'polydd::<crate::rounding::Nearest>(xh, xl, &CY, sl)'
    unit_control log1p-refine-muldd log1p::refine::tests::the_digest_of_twenty_thousand_pairs_in_every_mode_is_the_c_s src/log1p/refine.rs 'let (sh, sl) = muldd::<R>(xh, xl, sh, sl);' 'let (sh, sl) = muldd::<crate::rounding::Nearest>(xh, xl, sh, sl);'
    unit_control log1p-refine-subtraction-dh log1p::refine::tests::the_digest_of_twenty_thousand_pairs_in_every_mode_is_the_c_s src/log1p/refine.rs 'fasttwosum::<R>(sub::<R>(dh, 1.0), dl)' 'fasttwosum::<R>(dh - 1.0, dl)'
    # The rounding modes of log1p: each decision made wrong in one directed mode must be caught by
    # log1p_with in that mode against the C run under fesetround.
    # eps is widened to 2 eps in the test, so the narrowing is to 0.15 (0.3 hid it behind the widening).
    control log1p-scaled-error-narrow modes::log1p::toward_zero_matches_core_math src/log1p/mod.rs 'round_pair_scaled::<R>(ln1, ln0, eps.abs())' 'round_pair_scaled::<R>(ln1, ln0, eps.abs() * 0.15)'
    control log1p-test-upper-only modes::log1p::upward_matches_core_math src/log1p/mod.rs 'let lb = round_sum::<R>(ln1, round_sum::<R>(ln0, -eps));' 'let lb = round_sum::<R>(ln1, round_sum::<R>(ln0, eps));'
    control log1p-accurate-final-sum-plain modes::log1p::upward_matches_core_math src/log1p/refine.rs 'round_sum::<R>(high, low)' 'high + low'
    # The tiny range, decided in closed form: which modes step below x, and the direction of the
    # step for each sign.
    control log1p-tiny-downward-stays modes::log1p::downward_matches_core_math src/log1p/mod.rs 'RoundingMode::Downward => true,' 'RoundingMode::Downward => false,'
    control log1p-tiny-upward-steps modes::log1p::upward_matches_core_math src/log1p/mod.rs 'RoundingMode::Nearest | RoundingMode::Upward => false,' 'RoundingMode::Nearest | RoundingMode::Upward => true,'
    control log1p-tiny-toward-zero-sign modes::log1p::toward_zero_matches_core_math src/log1p/mod.rs 'RoundingMode::TowardZero => x > 0.0,' 'RoundingMode::TowardZero => true,'
    control log1p-tiny-negative-step-wrong-way modes::log1p::downward_matches_core_math src/log1p/mod.rs 'f64::from_bits(x.to_bits() + 1)' 'f64::from_bits(x.to_bits() - 1)'
    control log1p-tiny-positive-step-wrong-way modes::log1p::toward_zero_matches_core_math src/log1p/mod.rs 'f64::from_bits(x.to_bits() - 1)' 'f64::from_bits(x.to_bits() + 1)'
    # The special cases of every mode.
    control log1p-minus-one-positive-infinity modes::log1p::upward_matches_core_math src/log1p/mod.rs 'return f64::NEG_INFINITY;' 'return f64::INFINITY;'
    control log1p-below-minus-one-is-zero modes::log1p::toward_zero_matches_core_math src/log1p/mod.rs 'return DEFAULT_NAN;' 'return 0.0;'
    control log1p-infinity-is-x-plus-x modes::log1p::downward_matches_core_math src/log1p/mod.rs 'if ix == 0x7ff0000000000000 {' 'if ix == 0x7ff0000000000001 {'
    # The exception flags: each decision made wrong in one mode must be caught by the comparison with
    # the flags the C raises: division by zero reported as invalid, the argument -1 as invalid, a
    # result below -1 as valid, the zeros as inexact, +inf as inexact, underflow dropped, its
    # threshold moved, 2^-1022 as tiny in every mode, invalid dropped for a signaling NaN, and a
    # result that is not log1p_with's.
    control log1p-status-minus-one-invalid exception_status::log1p::upward_matches_core_math src/log1p/status.rs 'return Status::DIVIDE_BY_ZERO;' 'return Status::INVALID;'
    control log1p-status-below-minus-one exception_status::log1p::downward_matches_core_math src/log1p/status.rs 'if bits >> 63 != 0 && magnitude >= 0x3ff0_0000_0000_0000 {' 'if bits >> 63 != 0 && magnitude >= 0x4000_0000_0000_0000 {'
    control log1p-status-zero-inexact exception_status::log1p::nearest_matches_core_math src/log1p/status.rs 'if magnitude == 0 || bits == 0x7ff0_0000_0000_0000 {' 'if bits == 0x7ff0_0000_0000_0000 {'
    control log1p-status-infinity-inexact exception_status::log1p::toward_zero_matches_core_math src/log1p/status.rs 'if magnitude == 0 || bits == 0x7ff0_0000_0000_0000 {' 'if magnitude == 0 {'
    control log1p-status-underflow-dropped exception_status::log1p::nearest_matches_core_math src/log1p/status.rs 'return Status::INEXACT | Status::UNDERFLOW;' 'return Status::INEXACT;'
    control log1p-status-underflow-threshold exception_status::log1p::upward_matches_core_math src/log1p/status.rs 'if magnitude < 0x0010_0000_0000_0000 ||' 'if magnitude < 0x0020_0000_0000_0000 ||'
    control log1p-status-least-normal-always-tiny exception_status::log1p::nearest_matches_core_math src/log1p/status.rs '(magnitude == 0x0010_0000_0000_0000 && below)' '(magnitude == 0x0010_0000_0000_0000)'
    control log1p-status-least-normal-sign exception_status::log1p::downward_matches_core_math src/log1p/status.rs 'matches!(R::MODE, RoundingMode::Downward | RoundingMode::TowardZero);' 'bits >> 63 != 0 || matches!(R::MODE, RoundingMode::Downward | RoundingMode::TowardZero);'
    control log1p-status-invalid-dropped exception_status::log1p::nearest_matches_core_math src/log1p/status.rs 'if bits & (1 << 51) == 0 {' 'if bits & (1 << 51) == 2 {'
    control log1p-status-wrong-result exception_status::log1p::upward_matches_core_math src/log1p/status.rs 'let result = log1p_with::<R>(x);' 'let result = log1p_with::<crate::Nearest>(x);'
    # The table of flags written from IEEE 754 (tests/support/log1p_status.txt), wrong in one row: both
    # the port's test and the C's comparison with the table must fail.
    control log1p-status-table-port log1p::matches_the_table_in_upward_mode tests/support/log1p_status.txt 'minus-one            0xbff0000000000000  Z   Z   Z   Z' 'minus-one            0xbff0000000000000  Z   I   Z   Z' "table entries differ from IEEE 754" status_tables
    control log1p-status-table-c exception_status::log1p::core_math_c_raises_the_flags_of_ieee_754_on_the_table tests/support/log1p_status.txt 'least-normal         0x0010000000000000  X   X   UX  UX' 'least-normal         0x0010000000000000  X   X   X   UX' "table entries differ from IEEE 754"
}
