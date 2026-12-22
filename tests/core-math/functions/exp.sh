# The controls of exp, sourced by check.sh (see tests/core-math/lib.sh for `control` and
# `unit_control`): each makes exp wrong in one way and requires the tests to fail.
controls_exp() {
    control exp-table-ulp exp_matches_core_math src/exp/tables.rs b\(0x3ff02c9a3e778061\) b\(0x3ff02c9a3e778062\)
    control exp-split-fma exp_matches_core_math src/exp/mod.rs 'fma(ch, xh, -ahhh)' '(ch * xh - ahhh)'
    # The harness pointed at a function that is not the port.
    control exp-wrong-function exp_matches_core_math tests/oracle/cases.rs 'port: Port::One(exp),' 'port: Port::One(libm::exp),'
    # The rounding modes of exp: each mode-dependent operation of the C, made wrong in one
    # directed mode, must be caught by exp_with in that mode against the C run under fesetround.
    # A rounding helper that moves the wrong way in downward mode.
    control rounding-downward-wrong-way modes::exp::downward_matches_core_math src/rounding.rs 'RoundingMode::Downward => e < 0.0,' 'RoundingMode::Downward => e > 0.0,'
    # Overflow giving infinity downward (the largest finite double), underflow giving zero upward (the
    # least subnormal), and 1 + x for tiny x as the plain sum (upward gives the double after 1).
    control exp-overflow-downward-infinity modes::exp::downward_matches_core_math src/exp/mod.rs 'return overflow::<R>(false);' 'return f64::INFINITY;'
    control exp-underflow-upward-zero modes::exp::upward_matches_core_math src/exp/mod.rs 'return underflow::<R>(false);' 'return 0.0;'
    # The accurate path computed in round-to-nearest arithmetic in a directed mode.
    control exp-accurate-nearest modes::exp::toward_zero_matches_core_math src/exp/accurate.rs 'emulated_in::<R>(x)' 'emulated_in::<Nearest>(x)'
    control exp-tiny-upward-plain-sum modes::exp::upward_matches_core_math src/exp/mod.rs 'return round_sum::<R>(1.0, x);' 'return 1.0 + x;'
    # The exceptional cases of the accurate path, rounded as a plain sum instead of in the mode.
    control exp-database-plain-sum modes::exp::downward_matches_core_math src/exp/accurate.rs 'return round_sum::<R>(DB[lo][1], DB[lo][2]);' 'return DB[lo][1] + DB[lo][2];'
    # The fused multiply-add emulation, without the low part of the product.
    control rounding-fma-without-low-part modes::exp::upward_matches_core_math src/rounding.rs 'let v = sum_to_odd(tl, ul);' 'let v = tl;'
    # The exception flags of exp (src/exp/status.rs): each decision made wrong in one mode must be
    # caught by the comparison with the flags the C raises under fesetround of that mode. The inexact
    # decision (the tiny arguments taken as exact), the underflow decision (the threshold for a tiny
    # result moved up, and a zero result taken as not tiny), the overflow decision (the threshold one
    # ulp up), invalid dropped for a signaling NaN, and a result that is not exp_with's.
    control exp-status-inexact-tiny exception_status::exp::nearest_matches_core_math src/exp/status.rs 'if aix == 0x7ff0_0000_0000_0000 || aix == 0 {' 'if aix == 0x7ff0_0000_0000_0000 || aix <= 0x3c90_0000_0000_0000 {'
    control exp-status-underflow-threshold exception_status::exp::upward_matches_core_math src/exp/status.rs '< 0x0010_0000_0000_0000 {' '< 0x0020_0000_0000_0000 {'
    control exp-status-underflow-zero-result exception_status::exp::toward_zero_matches_core_math src/exp/status.rs 'if result.to_bits() & (!0u64 >> 1) < 0x0010_0000_0000_0000 {' 'if (1..0x0010_0000_0000_0000).contains(&(result.to_bits() & (!0u64 >> 1))) {'
    control exp-status-overflow-threshold exception_status::exp::downward_matches_core_math src/exp/status.rs 'if ix >= 0x4086_2e42_fefa_39f0 && ix >> 63 == 0 {' 'if ix >= 0x4086_2e42_fefa_39f1 && ix >> 63 == 0 {'
    control exp-status-invalid-dropped exception_status::exp::nearest_matches_core_math src/exp/status.rs 'if ix & (1 << 51) == 0 {' 'if ix & (1 << 51) == 2 {'
    control exp-status-wrong-result exception_status::exp::upward_matches_core_math src/exp/status.rs 'let result = exp_with::<R>(x);' 'let result = exp_with::<crate::Nearest>(x);'
    # The table of flags written from IEEE 754 (tests/support/exp_status.txt), wrong in one row: both
    # the port's test and the C's comparison with the table must fail.
    control exp-status-table-port exp::matches_the_table_in_upward_mode tests/support/exp_status.txt 'one-thousand         0x408f400000000000  OX  OX  OX  OX' 'one-thousand         0x408f400000000000  OX  X   OX  OX' "table entries differ from IEEE 754" status_tables
    control exp-status-table-c exception_status::exp::core_math_c_raises_the_flags_of_ieee_754_on_the_table tests/support/exp_status.txt 'signaling-nan        0x7ff4000000000000  I   I   I   I' 'signaling-nan        0x7ff4000000000000  I   I   -   I' "table entries differ from IEEE 754"
}
