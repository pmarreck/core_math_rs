# The controls of log2p1, sourced by check.sh (see tests/core-math/lib.sh for `control` and
# `unit_control`): each makes log2p1 wrong in one way and requires the tests to fail.
controls_log2p1() {
    # A table constant one ulp off (or off enough to matter, where the later terms absorb one ulp): the
    # reciprocal and logarithm of the fast path, the two polynomials, the polynomial and the exceptional
    # cases of the accurate path for small arguments, and the double-double tables of the accurate path.
    control log2p1-inverse-ulp log2p1_matches_core_math src/log2p1/tables.rs 'b(0x3ff6980000000000),' 'b(0x3ff6980000000001),'
    control log2p1-log-inv-ulp log2p1_matches_core_math src/log2p1/log_tables.rs '[b(0xbfd615ddb4bec000), b(0xbd13c7ca90bc04b2)],' '[b(0xbfd615ddb4bec001), b(0xbd13c7ca90bc04b2)],'
    control log2p1-p-coefficient log2p1_matches_core_math src/log2p1/tables.rs 'b(0x3fd5555555555550), // degree 3' 'b(0x3fd5555599555550), // degree 3'
    control log2p1-pa-coefficient log2p1_matches_core_math src/log2p1/tables.rs 'b(0x3fd5555555555555), // degree 3' 'b(0x3fd5555599555555), // degree 3'
    control log2p1-pacc-coefficient log2p1_matches_core_math src/log2p1/tables.rs 'b(0xbfe71547652b82fe),' 'b(0xbfe71547652b8300),'
    # The fast path settles each exceptional case in the modes where it is far from a rounding boundary, so each
    # entry is reached (by the accurate path) in the directed modes (an exact result almost a double) or in
    # round-to-nearest (almost a midpoint), not both.
    control log2p1-exceptions-value-directed modes::log2p1::upward_matches_core_math src/log2p1/exceptions.rs '[b(0xbf9f5baee010ccc6), b(0xbfa6f94484e5e1fd)],' '[b(0xbf9f5baee010ccc6), b(0xbfa6f94484e5e1fe)],'
    control log2p1-exceptions-value-nearest log2p1_matches_core_math src/log2p1/exceptions.rs '[b(0xbf898e2aeed83e64), b(0xbf928cddfa8611e5)],' '[b(0xbf898e2aeed83e64), b(0xbf928cddfa8611e6)],'
    control log2p1-exceptions-rnd modes::log2p1::upward_matches_core_math src/log2p1/exceptions_rnd.rs '1,  // -0x1.f5baee010ccc6p-6' '-1, // -0x1.f5baee010ccc6p-6'
    control log2p1-exact-table exception_status::log2p1::nearest_matches_core_math src/log2p1/tables.rs 'b(0x4008000000000000),' 'b(0x4008000000000001),'
    control log2p1-dint-inverse-ulp log2p1_matches_core_math src/log2p1/dint_tables.rs 'd(0x8fb823ee08fb823f, 0x0, 0, 0x0),' 'd(0x8fb823ef08fb823f, 0x0, 0, 0x0),'
    control log2p1-dint-log-inv-ulp log2p1_matches_core_math src/log2p1/dint_log_tables.rs 'd(0xed393b1c22351281, 0xff4e2e660317d55f, -4, 0x1),' 'd(0xed393b1c2e351281, 0xff4e2e660317d55f, -4, 0x1),'
    control log2p1-dint-p2-coefficient log2p1_matches_core_math src/log2p1/dint_tables.rs 'd(0xaaaaaaaaaaaaaaaa, 0xaaaaaaaaa5c48b54, -2, 0x0),' 'd(0xaaaaaaaabaaaaaaa, 0xaaaaaaaaa5c48b54, -2, 0x0),'
    control log2p1-dint-log2-ulp log2p1_matches_core_math src/log2p1/dint_tables.rs 'pub(super) const LOG2: Dint = d(0xb17217f7d1cf79ab, 0xc9e3b39803f2f6af, -1, 0);' 'pub(super) const LOG2: Dint = d(0xb17217f7d1cf79ac, 0xc9e3b39803f2f6af, -1, 0);'
    control log2p1-dint-log2-inv-ulp log2p1_matches_core_math src/log2p1/dint_tables.rs 'd(0xb8aa3b295c17f0bb, 0xbe87fed0691d3e89, 12, 0)' 'd(0xb8aa3b295c17f0bc, 0xbe87fed0691d3e89, 12, 0)'
    control log2p1-invlog2h-ulp log2p1_matches_core_math src/log2p1/mod.rs 'b(0x3ff71547652b82fe); // 0x1.71547652b82fep+0' 'b(0x3ff71547652b82ff); // 0x1.71547652b82fep+0'
    # One fused multiply-add split into a multiplication and an addition.
    control log2p1-split-fma log2p1_matches_core_math src/log2p1/mod.rs 'let z = fma(r, y, -1.0); // exact' 'let z = r * y - 1.0; // exact'
    control log2p1-split-a-mul log2p1_matches_core_math src/log2p1/mod.rs '(hi, fma(a, b, -hi))' '(hi, a * b - hi)'
    control log2p1-split-a-mul-accurate log2p1_matches_core_math src/log2p1/accurate.rs '(hi, round_fma::<R>(a, b, -hi))' '(hi, a * b - hi)'
    # The rounding modes of log2p1: each decision made wrong in one directed mode must be caught by
    # log2p1_with in that mode against the C run under fesetround.
    control log2p1-scaled-error-narrow modes::log2p1::toward_zero_matches_core_math src/log2p1/mod.rs 'round_pair_scaled::<R>(h, l, err.abs())' 'round_pair_scaled::<R>(h, l, err.abs() * 0.001)'
    control log2p1-c-test-accepts-always modes::log2p1::upward_matches_core_math src/log2p1/mod.rs 'match c_test::<R>(h, l, err) {' 'match c_test::<R>(h, l, 0.0) {'
    control log2p1-accurate-final-sum-plain modes::log2p1::upward_matches_core_math src/log2p1/accurate.rs 'round_sum::<R>(h, l)' 'h + l'
    control log2p1-dint-tod-sum-plain modes::log2p1::downward_matches_core_math src/log2p1/dint_log.rs 'let rf = round_sum::<R>(b(r), if a.sgn == 0 { rd } else { -rd });' 'let rf = b(r) + if a.sgn == 0 { rd } else { -rd };'
    control log2p1-exception-sum-plain modes::log2p1::upward_matches_core_math src/log2p1/accurate.rs 'return round_sum::<R>(h, h * b(0x3c90000000000000) * del as f64); // h * 0x1p-54' 'return h + h * b(0x3c90000000000000) * del as f64; // h * 0x1p-54'
    control log2p1-power-of-two-sum-plain modes::log2p1::upward_matches_core_math src/log2p1/accurate.rs 'return round_sum::<R>(e as f64, b(0x3cf0000000000000)); // e + 0x1p-48' 'return e as f64; // e + 0x1p-48'
    # The directed arithmetic of the small range's polynomial (the C's own rounding, operation by
    # operation): each operation done in round-to-nearest instead.
    control log2p1-small-fast-two-sum-plain modes::log2p1::upward_matches_core_math src/log2p1/accurate.rs 'let hi = round_sum::<R>(a, b);' 'let hi = a + b;'
    control log2p1-small-s-mul-fma-plain modes::log2p1::upward_matches_core_math src/log2p1/accurate.rs '(hi, round_fma::<R>(a, bl, s))' '(hi, crate::fma::fma(a, bl, s))'
    # The tiny range runs the C's operations one by one in the mode (the helpers): each operation done in
    # round-to-nearest, or in the wrong mode, instead.
    # Not controlled: the double-double product, the sum, the scaling product and the correction of the C's sequence in
    # round-to-nearest instead. Each changes an intermediate and no result any test reaches (the final fused operation
    # decides, and the intermediates matter only for an argument whose product lies within about 2^-106 of a
    # rounding boundary, and no input tried is known to be one); a mutant that agrees on every input
    # tried cannot fail a control. The emulation keeps each operation as the C has it.
    control log2p1-tiny-exception-plain modes::log2p1::upward_matches_core_math src/log2p1/tiny.rs 'round_fma::<R>(b(0x1a70000000000000), b(0x1a70000000000000), c)' 'c'
    control log2p1-tiny-exception-negative-plain modes::log2p1::downward_matches_core_math src/log2p1/tiny.rs 'round_fma::<R>(-b(0x1a70000000000000), b(0x1a70000000000000), -c)' '-c'
    control log2p1-tiny-final-fma-plain modes::log2p1::downward_matches_core_math src/log2p1/tiny.rs 'round_fma::<R>(l, b(0x3950000000000000), res)' 'crate::fma::fma(l, b(0x3950000000000000), res)'
    control log2p1-tiny-final-fma-plain-upward modes::log2p1::upward_matches_core_math src/log2p1/tiny.rs 'round_fma::<R>(l, b(0x3950000000000000), res)' 'crate::fma::fma(l, b(0x3950000000000000), res)'
    # The reference the unit test holds `tiny` to (the closed form, kept in tests): the value the C special-cases, the
    # mode that rounds away from zero for each sign, the rounding of the integer position, the normal range's
    # scaled sum, the range of the closed form and its constant. Each made wrong must fail that test.
    unit_control log2p1-shortcut-exception-stays log2p1::tests::the_emulation_of_the_tiny_range_is_the_exact_rounding_in_every_mode src/log2p1/tiny.rs 'EXCEPTION_RESULT + away::<R>(negative) as u64' 'EXCEPTION_RESULT'
    unit_control log2p1-shortcut-toward-zero-away log2p1::tests::the_emulation_of_the_tiny_range_is_the_exact_rounding_in_every_mode src/log2p1/tiny.rs 'RoundingMode::Nearest | RoundingMode::TowardZero => false,' 'RoundingMode::Nearest => false, RoundingMode::TowardZero => true,'
    unit_control log2p1-shortcut-upward-sign log2p1::tests::the_emulation_of_the_tiny_range_is_the_exact_rounding_in_every_mode src/log2p1/tiny.rs 'RoundingMode::Upward => !negative,' 'RoundingMode::Upward => negative,'
    unit_control log2p1-shortcut-downward-sign log2p1::tests::the_emulation_of_the_tiny_range_is_the_exact_rounding_in_every_mode src/log2p1/tiny.rs 'RoundingMode::Downward => negative,' 'RoundingMode::Downward => !negative,'
    unit_control log2p1-shortcut-nearest-rounds-down log2p1::tests::the_emulation_of_the_tiny_range_is_the_exact_rounding_in_every_mode src/log2p1/tiny.rs 'frac > half || (frac == half && n & 1 == 1)' 'frac > half + (half >> 1)'
    unit_control log2p1-shortcut-directed-never-up log2p1::tests::the_emulation_of_the_tiny_range_is_the_exact_rounding_in_every_mode src/log2p1/tiny.rs 'away::<R>(negative) && frac != 0' 'away::<R>(negative) && frac > half'
    unit_control log2p1-shortcut-normal-sum-plain log2p1::tests::the_emulation_of_the_tiny_range_is_the_exact_rounding_in_every_mode src/log2p1/tiny.rs 'round_sum::<R>(h, l) * b(0x3950000000000000) // 0x1p-106' '(h + l) * b(0x3950000000000000) // 0x1p-106'
    unit_control log2p1-shortcut-closed-form-range log2p1::tests::the_emulation_of_the_tiny_range_is_the_exact_rounding_in_every_mode src/log2p1/tiny.rs 'if mag < CLOSED_BELOW {' 'if mag < CLOSED_BELOW >> 1 {'
    unit_control log2p1-tiny-constant-high-bits log2p1::tests::the_tiny_constant_is_the_double_double_of_the_c src/log2p1/tiny.rs 'const C_INT: u128 = (0x171547652b82fe << 56) + 0x1777d0ffda0d24;' 'const C_INT: u128 = (0x171547652b82ff << 56) + 0x1777d0ffda0d24;'
    unit_control log2p1-tiny-constant-low-bits log2p1::tests::the_tiny_constant_is_the_double_double_of_the_c src/log2p1/tiny.rs 'const C_INT: u128 = (0x171547652b82fe << 56) + 0x1777d0ffda0d24;' 'const C_INT: u128 = (0x171547652b82fe << 56) + 0x1777d0ffda0d25;'
    # The accurate path's 1 + x as the C splits it in the mode (fast_two_sum under fesetround): in round-to-nearest
    # instead, in each of its two branches.
    unit_control log2p1-accurate-one-plus-x-nearest log2p1::tests::the_accurate_path_splits_one_plus_x_as_the_c_does_in_the_mode src/log2p1/accurate.rs 'fast_two_sum_in::<R>(1.0, x)' 'fast_two_sum_in::<crate::Nearest>(1.0, x)'
    unit_control log2p1-accurate-one-plus-x-large-nearest log2p1::tests::the_accurate_path_splits_one_plus_x_as_the_c_does_in_the_mode src/log2p1/accurate.rs 'fast_two_sum_in::<R>(x, 1.0)' 'fast_two_sum_in::<crate::Nearest>(x, 1.0)'
    # The special cases and the exact results of every mode.
    control log2p1-minus-one-positive-infinity modes::log2p1::upward_matches_core_math src/log2p1/mod.rs 'return f64::NEG_INFINITY;' 'return f64::INFINITY;'
    control log2p1-below-minus-one-is-zero modes::log2p1::toward_zero_matches_core_math src/log2p1/mod.rs 'return DEFAULT_NAN;' 'return 0.0;'
    # The NaN rule (src/nan.rs): an invalid operation returns the default NaN and a NaN argument itself, quieted;
    # only the comparison of NaN bits sees either.
    control log2p1-nan-payload-dropped log2p1_matches_core_math src/log2p1/mod.rs 'return if x.is_nan() { quieted(x) } else { x };' 'return if x.is_nan() { DEFAULT_NAN } else { x };' 'NAN BITS'
    control log2p1-invalid-nan-signed log2p1_matches_core_math src/log2p1/mod.rs 'return DEFAULT_NAN;' 'return -DEFAULT_NAN;' 'NAN BITS'
    control log2p1-minus-infinity-is-x-plus-x modes::log2p1::downward_matches_core_math src/log2p1/mod.rs 'if e == 0x400 && x != f64::NEG_INFINITY {' 'if e == 0x400 && x != f64::INFINITY {'
    control log2p1-exact-result-off-by-one modes::log2p1::upward_matches_core_math src/log2p1/mod.rs 'return (e + 1) as f64;' 'return e as f64;'
    control log2p1-exact-negative-off-by-one modes::log2p1::downward_matches_core_math src/log2p1/mod.rs 'return ((w >> 52) as i32 - 0x3ff) as f64;' 'return ((w >> 52) as i32 - 0x3fe) as f64;'
    # The exception flags: each decision made wrong in one mode must be caught by the comparison with
    # the flags the C raises: division by zero reported as invalid, the argument -1 as valid, a result
    # below -1 as valid, the zeros as inexact, +inf as inexact, the exact results as inexact, underflow
    # dropped or its threshold moved, the least normal result as always or never tiny, the boundary of
    # its tininess moved, invalid dropped for a signaling NaN, and a result that is not log2p1_with's.
    control log2p1-status-minus-one-invalid exception_status::log2p1::upward_matches_core_math src/log2p1/status.rs 'return Status::DIVIDE_BY_ZERO;' 'return Status::INVALID;'
    control log2p1-status-below-minus-one exception_status::log2p1::downward_matches_core_math src/log2p1/status.rs 'if bits >> 63 != 0 && magnitude >= 0x3ff0_0000_0000_0000 {' 'if bits >> 63 != 0 && magnitude >= 0x4000_0000_0000_0000 {'
    control log2p1-status-zero-inexact exception_status::log2p1::nearest_matches_core_math src/log2p1/status.rs 'if magnitude == 0 || bits == 0x7ff0_0000_0000_0000 {' 'if bits == 0x7ff0_0000_0000_0000 {'
    control log2p1-status-infinity-inexact exception_status::log2p1::toward_zero_matches_core_math src/log2p1/status.rs 'if magnitude == 0 || bits == 0x7ff0_0000_0000_0000 {' 'if magnitude == 0 {'
    control log2p1-status-exact-inexact exception_status::log2p1::nearest_matches_core_math src/log2p1/status.rs 'if is_exact(x) {' 'if false {'
    control log2p1-status-exact-negative-inexact exception_status::log2p1::upward_matches_core_math src/log2p1/status.rs 'e == -1 && x < 0.0 && (1.0 + x).to_bits() << 12 == 0' 'false'
    control log2p1-status-underflow-dropped exception_status::log2p1::nearest_matches_core_math src/log2p1/status.rs 'return Status::INEXACT | Status::UNDERFLOW;' 'return Status::INEXACT;'
    control log2p1-status-underflow-threshold exception_status::log2p1::upward_matches_core_math src/log2p1/status.rs 'if result_magnitude < 0x0010_0000_0000_0000' 'if result_magnitude < 0x0020_0000_0000_0000'
    control log2p1-status-least-normal-never-tiny exception_status::log2p1::upward_matches_core_math src/log2p1/status.rs '&& tiny_after_rounding::<R>(x))' '&& false)'
    control log2p1-status-least-normal-always-tiny exception_status::log2p1::downward_matches_core_math src/log2p1/status.rs '&& tiny_after_rounding::<R>(x))' '&& true)'
    control log2p1-status-tininess-away-bound exception_status::log2p1::upward_matches_core_math src/log2p1/tiny.rs '_ => frac <= half,' '_ => frac > half,'
    control log2p1-status-invalid-dropped exception_status::log2p1::nearest_matches_core_math src/log2p1/status.rs 'if bits & (1 << 51) == 0 {' 'if bits & (1 << 51) == 2 {'
    control log2p1-status-wrong-result exception_status::log2p1::upward_matches_core_math src/log2p1/status.rs 'let result = log2p1_with::<R>(x);' 'let result = log2p1_with::<crate::Nearest>(x);'
    # The table of flags written from IEEE 754 (tests/support/log2p1_status.txt), wrong in one row: both
    # the port's test and the C's comparison with the table must fail.
    control log2p1-status-table-port log2p1::matches_the_table_in_upward_mode tests/support/log2p1_status.txt 'minus-one            0xbff0000000000000  Z   Z   Z   Z' 'minus-one            0xbff0000000000000  Z   I   Z   Z' "table entries differ from IEEE 754" status_tables
    control log2p1-status-table-c exception_status::log2p1::core_math_c_raises_the_flags_of_ieee_754_on_the_table tests/support/log2p1_status.txt 'subnormal-at-tiny-bound 0x000b17217f7d1cf7 UX UX UX UX' 'subnormal-at-tiny-bound 0x000b17217f7d1cf7 UX X UX UX' "table entries differ from IEEE 754"
}
