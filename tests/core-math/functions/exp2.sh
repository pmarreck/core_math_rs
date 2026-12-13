# The controls of exp2, sourced by check.sh (see tests/core-math/lib.sh for `control` and
# `unit_control`): each makes exp2 wrong in one way and requires the tests to fail.
controls_exp2() {
    control exp2-table-ulp exp2_matches_core_math src/exp2/tables.rs b\(0x3ff02c9a3e778061\) b\(0x3ff02c9a3e778062\)
    control exp2-split-fma exp2_matches_core_math src/exp_family.rs 'fma(ch, xh, -ahhh)' '(ch * xh - ahhh)'
    control exp2-split-fma-accurate modes::exp2::upward_matches_core_math src/exp2/accurate.rs 'round_sum::<R>(round_product::<R>(cl, xh), fma(ch, xh, -ahhh)),' 'round_sum::<R>(round_product::<R>(cl, xh), ch * xh - ahhh),'
    # The harness pointed at a function that is not the port.
    control exp2-wrong-function exp2_matches_core_math tests/oracle/cases.rs 'port: Port::One(exp2),' 'port: Port::One(libm::exp2),'
    # The rounding modes of exp2: each mode-dependent operation of the C, made wrong in one
    # directed mode, must be caught by exp2_with in that mode against the C run under fesetround.
    # Overflow giving infinity downward (the largest finite double), underflow giving zero upward
    # (the least subnormal), and 1 + 2^-54 for tiny x as the plain sum (upward gives the double
    # after 1).
    control exp2-overflow-downward-infinity modes::exp2::downward_matches_core_math src/exp2/mod.rs 'return overflow::<R>(false);' 'return f64::INFINITY;'
    control exp2-underflow-upward-zero modes::exp2::upward_matches_core_math src/exp2/mod.rs 'return underflow::<R>(false);' 'return 0.0;'
    control exp2-tiny-upward-plain-sum modes::exp2::upward_matches_core_math src/exp2/mod.rs 'return round_sum::<R>(1.0, b(0x3c90000000000000).copysign(x));' 'return 1.0 + b(0x3c90000000000000).copysign(x);'
    # The exceptional cases of the accurate path, rounded as a plain sum instead of in the mode.
    control exp2-database-plain-sum modes::exp2::downward_matches_core_math src/exp2/accurate.rs 'return round_sum::<R>(f64::from_bits(y), dy);' 'return f64::from_bits(y) + dy;'
    # The exact results: an integer argument taken as an inexact one (the rounding test and the
    # accurate path then run on a power of two, which they do not round correctly).
    control exp2-integer-not-exact modes::exp2::upward_matches_core_math src/exp2/mod.rs 'if integral {' 'if false {'
    # The error bound of the rounding tests, too narrow in a directed mode, and the tail under which
    # the staged accurate path leaves the sign of the error to the emulation. The bound narrowed is
    # the C's (EPS, which the C's test uses): PAIR_EPS, the one handed to round_pair, is the least
    # eps round_pair takes (2^-62), so narrowed it is declined and the C's test decides, with no
    # wrong result (2026-12-12).
    control exp2-eps-narrow modes::exp2::toward_zero_matches_core_math src/exp2/mod.rs 'const EPS: f64 = b(0x3c0fd00000000000);' 'const EPS: f64 = b(0x3b00000000000000);'
    control exp2-staged-tail-zero modes::exp2::downward_matches_core_math src/exp2/accurate.rs 'const TAIL: f64 = b(0x3ab0000000000000);' 'const TAIL: f64 = b(0x0000000000000000);'
    unit_control exp2-staged-tail-small exp2::accurate::tests::the_cases_of_the_database_and_their_neighbors src/exp2/accurate.rs 'const TAIL: f64 = b(0x3ab0000000000000);' 'const TAIL: f64 = b(0x0000000000000000);'
    # The exception flags of exp2 (src/exp2/status.rs): each decision made wrong in one mode must
    # be caught by the comparison with the flags the C raises under fesetround of that mode. The
    # exact results (the range of the integers narrowed at each end), the inexact decision (the
    # tiny arguments taken as exact), the underflow decision (the threshold for a tiny result
    # moved up, and a zero result taken as not tiny), the overflow decision (the threshold one
    # ulp up), invalid dropped for a signaling NaN, and a result that is not exp2_with's.
    control exp2-status-exact-upper-end exception_status::exp2::nearest_matches_core_math src/exp2/status.rs '(-1074.0..=1023.0).contains(&x)' '(-1074.0..=1022.0).contains(&x)'
    control exp2-status-exact-lower-end exception_status::exp2::upward_matches_core_math src/exp2/status.rs '(-1074.0..=1023.0).contains(&x)' '(-1073.0..=1023.0).contains(&x)'
    control exp2-status-exact-dropped exception_status::exp2::downward_matches_core_math src/exp2/status.rs 'if x == x.trunc() && (-1074.0..=1023.0).contains(&x) {' 'if false {'
    control exp2-status-inexact-tiny exception_status::exp2::nearest_matches_core_math src/exp2/status.rs 'if aix == 0x7ff0_0000_0000_0000 || aix == 0 {' 'if aix == 0x7ff0_0000_0000_0000 || aix <= 0x3c97_1547_652b_82fe {'
    control exp2-status-underflow-threshold exception_status::exp2::upward_matches_core_math src/exp2/status.rs '< 0x0010_0000_0000_0000 {' '< 0x0020_0000_0000_0000 {'
    control exp2-status-underflow-zero-result exception_status::exp2::toward_zero_matches_core_math src/exp2/status.rs 'if result.to_bits() & (!0u64 >> 1) < 0x0010_0000_0000_0000 {' 'if (1..0x0010_0000_0000_0000).contains(&(result.to_bits() & (!0u64 >> 1))) {'
    control exp2-status-overflow-threshold exception_status::exp2::downward_matches_core_math src/exp2/status.rs 'if ix >= 0x4090_0000_0000_0000 && ix >> 63 == 0 {' 'if ix >= 0x4090_0000_0000_0001 && ix >> 63 == 0 {'
    control exp2-status-invalid-dropped exception_status::exp2::nearest_matches_core_math src/exp2/status.rs 'if ix & (1 << 51) == 0 {' 'if ix & (1 << 51) == 2 {'
    control exp2-status-wrong-result exception_status::exp2::upward_matches_core_math src/exp2/status.rs 'let result = exp2_with::<R>(x);' 'let result = exp2_with::<crate::Nearest>(x);'
    # The table of flags written from IEEE 754 (tests/support/exp2_status.txt), wrong in one row: both
    # the port's test and the C's comparison with the table must fail.
    control exp2-status-table-port exp2::matches_the_table_in_upward_mode tests/support/exp2_status.txt 'overflow-threshold   0x4090000000000000  OX  OX  OX  OX' 'overflow-threshold   0x4090000000000000  OX  X   OX  OX' "table entries differ from IEEE 754" status_tables
    control exp2-status-table-c exception_status::exp2::core_math_c_raises_the_flags_of_ieee_754_on_the_table tests/support/exp2_status.txt 'signaling-nan        0x7ff4000000000000  I   I   I   I' 'signaling-nan        0x7ff4000000000000  I   I   -   I' "table entries differ from IEEE 754"
}
