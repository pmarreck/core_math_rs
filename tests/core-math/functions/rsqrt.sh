# The controls of rsqrt, sourced by check.sh (see tests/core-math/lib.sh for `control` and
# `unit_control`): each makes rsqrt wrong in one way and requires the tests to fail.
controls_rsqrt() {
    # The fused multiply-add of the product's error split into a multiplication and a subtraction.
    control rsqrt-split-fma rsqrt_matches_core_math src/rsqrt/mod.rs 'let drx = fma(r, x, -rx);' 'let drx = r * x - rx;'
    # The refinement test (the C's `d <= 23 || de > 100`) made too narrow: arguments whose
    # approximation is within the integer refinement's reach are no longer sent to it.
    control rsqrt-refine-test-narrow rsqrt_matches_core_math src/rsqrt/mod.rs 'let refine = d <= 23 || de > 100;' 'let refine = d <= 2 || de > 100;'
    # The rounding modes of rsqrt: each decision made wrong in one mode must be caught by
    # rsqrt_with in that mode against the C run under fesetround.
    control rsqrt-sum-plain-in-directed-mode modes::rsqrt::upward_matches_core_math src/rounding/ordered.rs 'f64::from_bits(bits.wrapping_add(u64::from(step).wrapping_mul(direction)))' 's'
    control rsqrt-sum-error-wrong-sign modes::rsqrt::downward_matches_core_math src/rounding/ordered.rs 'let e = b - (s - a);' 'let e = (s - a) - b;'
    control rsqrt-fast-sum-plain modes::rsqrt::toward_zero_matches_core_math src/rsqrt/mod.rs 'round_sum_biased::<R>(r, -dr, below_half_gap(r))' 'r - dr'
    # The exact sum of the arguments fast_sum refuses (r within 8 places of a power of two: the
    # neighborhoods of the powers of 4 in the oracle's inputs) made plain. The conditions of
    # fast_sum have no control here: the oracle's inputs pass without each of them (checked
    # 2026-12-09 for the margin: no argument of rsqrt meets the pairs (r, dr) where it matters),
    # so the lemma's controls show that each is needed (tests/proofs/controls.sh).
    control rsqrt-edge-sum-plain modes::rsqrt::upward_matches_core_math src/rsqrt/mod.rs 'round_sum_ordered::<R>(r, -dr)' 'r - dr'
    # The bias of the biased sum toward zero on the wrong side.
    control rsqrt-biased-toward-zero-side modes::rsqrt::toward_zero_matches_core_math src/rounding/ordered.rs 'RoundingMode::TowardZero => -below_half_gap.copysign(a),' 'RoundingMode::TowardZero => below_half_gap.copysign(a),'
    control rsqrt-refine-upward-step modes::rsqrt::upward_matches_core_math src/rsqrt/refine.rs 'ir = ir.wrapping_add(u64::from(R::MODE == RoundingMode::Upward));' 'ir = ir.wrapping_add(0);'
    control rsqrt-refine-downward-step modes::rsqrt::downward_matches_core_math src/rsqrt/refine.rs 'ir = ir.wrapping_add(u64::from(R::MODE == RoundingMode::Upward));' 'ir = ir.wrapping_add(1);'
    control rsqrt-refine-nearest-increment rsqrt_matches_core_math src/rsqrt/refine.rs 'let inc = (rrt >> 127) as u64;' 'let inc = 0;'
    control rsqrt-refine-subnormal-parity rsqrt_matches_core_math src/rsqrt/refine.rs 'let e = nz - 12;' 'let e = nz - 11;'
    # The special cases of every mode: the signs of the infinities, the NaN of a negative argument and
    # the zero of +inf.
    control rsqrt-zero-negative-infinity modes::rsqrt::upward_matches_core_math src/rsqrt/mod.rs 'return f64::INFINITY;' 'return f64::NEG_INFINITY;'
    control rsqrt-negative-zero-positive-infinity modes::rsqrt::downward_matches_core_math src/rsqrt/mod.rs 'return f64::NEG_INFINITY;' 'return f64::INFINITY;'
    control rsqrt-negative-is-zero modes::rsqrt::toward_zero_matches_core_math src/rsqrt/mod.rs 'return f64::NAN;' 'return 0.0;'
    control rsqrt-infinity-is-one modes::rsqrt::nearest_matches_core_math src/rsqrt/mod.rs '        return 0.0;' '        return 1.0;'
    # The exception flags: each decision made wrong in one mode must be caught by the comparison with
    # the flags the C raises: division by zero reported as invalid, a negative zero as exact, -inf as
    # valid, a power of 4 as inexact (a normal one, a subnormal one, and an odd power of
    # 2 as exact), invalid dropped for a signaling NaN, and a result that is not rsqrt_with's.
    control rsqrt-status-zero-invalid exception_status::rsqrt::upward_matches_core_math src/rsqrt/status.rs 'return Status::DIVIDE_BY_ZERO;' 'return Status::INVALID;'
    control rsqrt-status-negative-zero exception_status::rsqrt::downward_matches_core_math src/rsqrt/status.rs 'if magnitude == 0 {' 'if bits == 0 {'
    control rsqrt-status-minus-infinity exception_status::rsqrt::nearest_matches_core_math src/rsqrt/status.rs 'if bits >> 63 != 0 {' 'if bits >> 63 != 0 && magnitude < 0x7ff0_0000_0000_0000 {'
    control rsqrt-status-power-of-four exception_status::rsqrt::upward_matches_core_math src/rsqrt/status.rs 'mantissa == 0 && (field - 1023) % 2 == 0' 'mantissa == 0 && (field - 1023) % 2 != 0'
    control rsqrt-status-subnormal-power-of-four exception_status::rsqrt::downward_matches_core_math src/rsqrt/status.rs '(mantissa.trailing_zeros() as i32 - 1074) % 2 == 0' '(mantissa.trailing_zeros() as i32 - 1073) % 2 == 0'
    control rsqrt-status-power-of-two-exact exception_status::rsqrt::nearest_matches_core_math src/rsqrt/status.rs 'mantissa == 0 && (field - 1023) % 2 == 0' 'mantissa == 0'
    control rsqrt-status-invalid-dropped exception_status::rsqrt::nearest_matches_core_math src/rsqrt/status.rs 'if bits & (1 << 51) == 0 {' 'if bits & (1 << 51) == 2 {'
    control rsqrt-status-wrong-result exception_status::rsqrt::upward_matches_core_math src/rsqrt/status.rs 'let result = rsqrt_with::<R>(x);' 'let result = rsqrt_with::<crate::Nearest>(x);'
    # The table of flags written from IEEE 754 (tests/support/rsqrt_status.txt), wrong in one row: both
    # the port's test and the C's comparison with the table must fail.
    control rsqrt-status-table-port rsqrt::matches_the_table_in_upward_mode tests/support/rsqrt_status.txt 'four                 0x4010000000000000  -   -   -   -' 'four                 0x4010000000000000  -   X   -   -' "table entries differ from IEEE 754" status_tables
    control rsqrt-status-table-c exception_status::rsqrt::core_math_c_raises_the_flags_of_ieee_754_on_the_table tests/support/rsqrt_status.txt '-zero                0x8000000000000000  Z   Z   Z   Z' '-zero                0x8000000000000000  Z   Z   -   Z' "table entries differ from IEEE 754"
}
