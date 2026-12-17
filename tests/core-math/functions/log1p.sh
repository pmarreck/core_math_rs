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
    control log1p-split-fma log1p_matches_core_math src/log1p/mod.rs 'let mut l0 = fma(hx, x, x - ln1);' 'let mut l0 = hx * x + (x - ln1);'
    control log1p-refine-split-fma log1p_matches_core_math src/log1p/refine.rs 'let tl = fma(t12, t34, -th);' 'let tl = t12 * t34 - th;'
    # The rounding modes of log1p: each decision made wrong in one directed mode must be caught by
    # log1p_with in that mode against the C run under fesetround.
    # eps is widened to 2 eps in the test, so the narrowing is to 0.15 (0.3 hid it behind the widening).
    control log1p-scaled-error-narrow modes::log1p::toward_zero_matches_core_math src/log1p/mod.rs 'round_pair_scaled::<R>(ln1, ln0, eps.abs())' 'round_pair_scaled::<R>(ln1, ln0, eps.abs() * 0.15)'
    control log1p-test-upper-only modes::log1p::upward_matches_core_math src/log1p/mod.rs 'let lb = round_sum::<R>(ln1, round_sum::<R>(ln0, -eps));' 'let lb = round_sum::<R>(ln1, round_sum::<R>(ln0, eps));'
    control log1p-accurate-final-sum-plain modes::log1p::upward_matches_core_math src/log1p/refine.rs 'round_sum::<R>(ln22, ln21)' 'ln22 + ln21'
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
