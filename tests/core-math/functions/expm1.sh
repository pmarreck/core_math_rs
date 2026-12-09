# The controls of expm1, sourced by check.sh (see tests/core-math/lib.sh for `control` and
# `unit_control`): each makes expm1 wrong in one way and requires the tests to fail.
controls_expm1() {
    control expm1-table-ulp expm1_matches_core_math src/expm1/tables.rs b\(0x3ff02c9a3e778061\) b\(0x3ff02c9a3e778062\)
    control expm1-small-table-ulp expm1_matches_core_math src/expm1/tables.rs 'b(0xbfc9f3129931fab0)' 'b(0xbfc9f3129931fab1)'
    control expm1-split-fma expm1_matches_core_math src/exp_family.rs 'fma(ch, xh, -ahhh)' '(ch * xh - ahhh)'
    control expm1-split-fma-accurate modes::expm1::upward_matches_core_math src/expm1/accurate.rs 'round_sum::<R>(round_product::<R>(c, xl), fma(c, xh, -h)))' 'round_sum::<R>(round_product::<R>(c, xl), c * xh - h))'
    # The harness pointed at a function that is not the port.
    control expm1-wrong-function expm1_matches_core_math tests/oracle/cases.rs 'port: Port::One(expm1),' 'port: Port::One(libm::expm1),'
    # The rounding modes of expm1: each mode-dependent operation of the C, made wrong in one
    # directed mode, must be caught by expm1_with in that mode against the C run under fesetround.
    # Overflow giving infinity downward (the largest finite double), -1 + 2^-55 for a very negative
    # x as -1 (upward and toward zero give the double after -1), and the constant of the
    # saturation toward -1 changed by one unit. (Its product is rounded in the mode too, in the
    # port as in the C, but the sum after it decides: a plain product gives the same results.)
    control expm1-overflow-downward-infinity modes::expm1::downward_matches_core_math src/expm1/mod.rs 'return overflow::<R>(false);' 'return f64::INFINITY;'
    control expm1-saturation-plain modes::expm1::upward_matches_core_math src/expm1/mod.rs 'return round_sum::<R>(-1.0, b(0x3c80000000000000));' 'return -1.0;'
    control expm1-saturation-formula-plain modes::expm1::upward_matches_core_math src/expm1/mod.rs '-b(0x3fefffffffffffff),' '-b(0x3ff0000000000000),'
    # The tiny arguments, whose result is x or the double next to it: upward on the wrong side,
    # and toward zero's sign.
    control expm1-tiny-upward-same modes::expm1::upward_matches_core_math src/expm1/mod.rs 'RoundingMode::Upward => true,' 'RoundingMode::Upward => false,'
    control expm1-tiny-toward-zero-sign modes::expm1::toward_zero_matches_core_math src/expm1/mod.rs 'RoundingMode::TowardZero => x < 0.0,' 'RoundingMode::TowardZero => x > 0.0,'
    # The exceptional cases of the accurate path, rounded as a plain sum instead of in the mode.
    control expm1-database-plain-sum modes::expm1::downward_matches_core_math src/expm1/accurate.rs 'return round_sum::<R>(f64::from_bits(r), dr);' 'return f64::from_bits(r) + dr;'
    # The final sum of the accurate path for |x| < 0.25, as the plain sum.
    control expm1-small-final-plain modes::expm1::upward_matches_core_math src/expm1/accurate.rs 'round_sum::<R>(v0, v1)' 'v0 + v1'
    # The error bounds of the two fast paths, too narrow in a directed mode, and the tail under
    # which the staged accurate path leaves the sign of the error to the emulation.
    control expm1-large-eps-narrow modes::expm1::toward_zero_matches_core_math src/expm1/mod.rs 'let eps = b(0x3c0833beace2b6fe) * th; // 1.64e-19 * th' 'let eps = 0.001 * b(0x3c0833beace2b6fe) * th;'
    control expm1-small-eps-narrow modes::expm1::downward_matches_core_math src/expm1/mod.rs 'let eps = z2 * E0 + b(0x3970000000000000);' 'let eps = 0.001 * (z2 * E0 + b(0x3970000000000000));'
    control expm1-staged-tail-zero modes::expm1::downward_matches_core_math src/expm1/accurate.rs 'const TAIL: f64 = b(0x3ab0000000000000);' 'const TAIL: f64 = b(0x0000000000000000);'
    unit_control expm1-staged-tail-small expm1::accurate::tests::the_cases_of_the_database_and_their_neighbors src/expm1/accurate.rs 'const TAIL: f64 = b(0x3ab0000000000000);' 'const TAIL: f64 = b(0x0000000000000000);'
    # The exception flags of expm1 (src/expm1/status.rs): each decision made wrong in one mode must
    # be caught by the comparison with the flags the C raises under fesetround of that mode. The
    # inexact decision (the tiny arguments taken as exact), the underflow decision (the threshold
    # for a tiny result moved up, a zero result taken as not tiny, the largest subnormal rounded
    # up to 2^-1022 taken as not tiny), the overflow decision (the threshold one ulp up), invalid
    # dropped for a signaling NaN, and a result that is not expm1_with's.
    control expm1-status-inexact-tiny exception_status::expm1::nearest_matches_core_math src/expm1/status.rs 'if aix == 0x7ff0_0000_0000_0000 || aix == 0 {' 'if aix == 0x7ff0_0000_0000_0000 || aix <= 0x3c90_0000_0000_0000 {'
    control expm1-status-underflow-threshold exception_status::expm1::upward_matches_core_math src/expm1/status.rs '< 0x0010_0000_0000_0000' '< 0x0020_0000_0000_0000'
    control expm1-status-underflow-zero-result exception_status::expm1::toward_zero_matches_core_math src/expm1/status.rs 'if result.to_bits() & (!0u64 >> 1) < 0x0010_0000_0000_0000' 'if (1..0x0010_0000_0000_0000).contains(&(result.to_bits() & (!0u64 >> 1)))'
    control expm1-status-underflow-largest-subnormal exception_status::expm1::upward_matches_core_math src/expm1/status.rs '|| (R::MODE == RoundingMode::Upward && ix == 0x000f_ffff_ffff_ffff)' ''
    control expm1-status-overflow-threshold exception_status::expm1::downward_matches_core_math src/expm1/status.rs 'if ix >= 0x4086_2e42_fefa_39f0 && ix >> 63 == 0 {' 'if ix >= 0x4086_2e42_fefa_39f1 && ix >> 63 == 0 {'
    control expm1-status-invalid-dropped exception_status::expm1::nearest_matches_core_math src/expm1/status.rs 'if ix & (1 << 51) == 0 {' 'if ix & (1 << 51) == 2 {'
    control expm1-status-wrong-result exception_status::expm1::upward_matches_core_math src/expm1/status.rs 'let result = expm1_with::<R>(x);' 'let result = expm1_with::<crate::Nearest>(x);'
    # The table of flags written from IEEE 754 (tests/support/expm1_status.txt), wrong in one row: both
    # the port's test and the C's comparison with the table must fail.
    control expm1-status-table-port expm1::matches_the_table_in_upward_mode tests/support/expm1_status.txt 'largest-subnormal    0x000fffffffffffff  UX  UX  UX  UX' 'largest-subnormal    0x000fffffffffffff  UX  X   UX  UX' "table entries differ from IEEE 754" status_tables
    control expm1-status-table-c exception_status::expm1::core_math_c_raises_the_flags_of_ieee_754_on_the_table tests/support/expm1_status.txt 'signaling-nan        0x7ff4000000000000  I   I   I   I' 'signaling-nan        0x7ff4000000000000  I   I   -   I' "table entries differ from IEEE 754"
}
