# The controls of exp10, sourced by check.sh (see tests/core-math/lib.sh for `control` and
# `unit_control`): each makes exp10 wrong in one way and requires the tests to fail.
controls_exp10() {
    control exp10-table-ulp exp10_matches_core_math src/exp10/tables.rs b\(0x3ff02c9a3e778061\) b\(0x3ff02c9a3e778062\)
    control exp10-split-fma exp10_matches_core_math src/exp_family.rs 'fma(ch, xh, -ahhh)' '(ch * xh - ahhh)'
    control exp10-split-fma-accurate modes::exp10::upward_matches_core_math src/exp10/accurate.rs 'fma(L1, t, -dxl)' '(L1 * t - dxl)'
    # The harness pointed at a function that is not the port.
    control exp10-wrong-function exp10_matches_core_math tests/oracle/cases.rs 'port: Port::One(exp10),' 'port: Port::One(libm::exp10),'
    # The rounding modes of exp10: each mode-dependent operation of the C, made wrong in one
    # directed mode, must be caught by exp10_with in that mode against the C run under fesetround.
    # Overflow giving infinity downward (the largest finite double), underflow giving zero upward
    # (the least subnormal), and 1 + x for tiny x as the plain sum (upward gives the double after 1).
    control exp10-overflow-downward-infinity modes::exp10::downward_matches_core_math src/exp10/mod.rs 'return overflow::<R>(false);' 'return f64::INFINITY;'
    control exp10-underflow-upward-zero modes::exp10::upward_matches_core_math src/exp10/mod.rs 'return underflow::<R>(false);' 'return 0.0;'
    control exp10-tiny-upward-plain-sum modes::exp10::upward_matches_core_math src/exp10/mod.rs 'return round_sum::<R>(1.0, x);' 'return 1.0 + x;'
    # The exceptional cases of the accurate path, rounded as a plain sum instead of in the mode.
    control exp10-database-plain-sum modes::exp10::downward_matches_core_math src/exp10/accurate.rs 'return round_sum::<R>(f64::from_bits(r), d);' 'return f64::from_bits(r) + d;'
    # The final sum of the accurate path for an argument near 0, as the plain sum.
    control exp10-near-zero-plain-sum modes::exp10::upward_matches_core_math src/exp10/accurate.rs 'round_sum::<R>(th, f64::from_bits(ix))' 'th + f64::from_bits(ix)'
    # The exact results: the integer arguments taken as inexact ones.
    control exp10-integer-not-exact modes::exp10::upward_matches_core_math src/exp10/mod.rs 'if ix << 16 == 0 && (aix >> 48) <= 0x4036 {' 'if false {'
    # The error bound of the rounding tests, too narrow in a directed mode, and the tail under which
    # the staged accurate path leaves the sign of the error to the emulation.
    control exp10-eps-narrow modes::exp10::toward_zero_matches_core_math src/exp10/mod.rs 'const EPS: f64 = b(0x3c1003039c8661a6);' 'const EPS: f64 = b(0x3b00000000000000);'
    control exp10-staged-tail-zero modes::exp10::downward_matches_core_math src/exp10/accurate.rs 'const TAIL: f64 = b(0x3ab0000000000000);' 'const TAIL: f64 = b(0x0000000000000000);'
    unit_control exp10-staged-tail-small exp10::accurate::tests::the_cases_of_the_database_and_their_neighbors src/exp10/accurate.rs 'const TAIL: f64 = b(0x3ab0000000000000);' 'const TAIL: f64 = b(0x0000000000000000);'
    # The exception flags of exp10 (src/exp10/status.rs): each decision made wrong in one mode must
    # be caught by the comparison with the flags the C raises under fesetround of that mode. The
    # exact results (the range of the integers narrowed at each end), the inexact decision (the
    # tiny arguments taken as exact), the underflow decision (the threshold for a tiny result
    # moved up, and a zero result taken as not tiny), the overflow decision (the threshold one
    # ulp up), invalid dropped for a signaling NaN, and a result that is not exp10_with's.
    control exp10-status-exact-upper-end exception_status::exp10::nearest_matches_core_math src/exp10/status.rs '(1.0..=22.0).contains(&x)' '(1.0..=21.0).contains(&x)'
    control exp10-status-exact-lower-end exception_status::exp10::upward_matches_core_math src/exp10/status.rs '(1.0..=22.0).contains(&x)' '(2.0..=22.0).contains(&x)'
    control exp10-status-exact-dropped exception_status::exp10::downward_matches_core_math src/exp10/status.rs 'if x == x.trunc() && (1.0..=22.0).contains(&x) {' 'if false {'
    control exp10-status-inexact-tiny exception_status::exp10::nearest_matches_core_math src/exp10/status.rs 'if aix == 0x7ff0_0000_0000_0000 || aix == 0 {' 'if aix == 0x7ff0_0000_0000_0000 || aix <= 0x3c7b_cb7b_1526_e50e {'
    control exp10-status-underflow-threshold exception_status::exp10::upward_matches_core_math src/exp10/status.rs '< 0x0010_0000_0000_0000 {' '< 0x0020_0000_0000_0000 {'
    control exp10-status-underflow-zero-result exception_status::exp10::toward_zero_matches_core_math src/exp10/status.rs 'if result.to_bits() & (!0u64 >> 1) < 0x0010_0000_0000_0000 {' 'if (1..0x0010_0000_0000_0000).contains(&(result.to_bits() & (!0u64 >> 1))) {'
    control exp10-status-overflow-threshold exception_status::exp10::downward_matches_core_math src/exp10/status.rs 'if ix > 0x4073_4413_509f_79fe && ix >> 63 == 0 {' 'if ix > 0x4073_4413_509f_79ff && ix >> 63 == 0 {'
    control exp10-status-invalid-dropped exception_status::exp10::nearest_matches_core_math src/exp10/status.rs 'if ix & (1 << 51) == 0 {' 'if ix & (1 << 51) == 2 {'
    control exp10-status-wrong-result exception_status::exp10::upward_matches_core_math src/exp10/status.rs 'let result = exp10_with::<R>(x);' 'let result = exp10_with::<crate::Nearest>(x);'
    # The table of flags written from IEEE 754 (tests/support/exp10_status.txt), wrong in one row: both
    # the port's test and the C's comparison with the table must fail.
    control exp10-status-table-port exp10::matches_the_table_in_upward_mode tests/support/exp10_status.txt 'twenty-three         0x4037000000000000  X   X   X   X' 'twenty-three         0x4037000000000000  X   -   X   X' "table entries differ from IEEE 754" status_tables
    control exp10-status-table-c exception_status::exp10::core_math_c_raises_the_flags_of_ieee_754_on_the_table tests/support/exp10_status.txt 'signaling-nan        0x7ff4000000000000  I   I   I   I' 'signaling-nan        0x7ff4000000000000  I   I   -   I' "table entries differ from IEEE 754"
}
