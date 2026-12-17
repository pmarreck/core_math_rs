# The controls of exp2m1, sourced by check.sh (see tests/core-math/lib.sh for `control` and
# `unit_control`): each makes exp2m1 wrong in one way and requires the tests to fail.
controls_exp2m1() {
    # A table constant one ulp off: the table of 2^(i/64) of the fast path, the degree-3 coefficient of its
    # polynomial for |x| <= 0.125, and one entry of each table of exceptional cases (hard cases, all in
    # the worst-case file).
    control exp2m1-table-ulp exp2m1_matches_core_math src/exp2m1/tables.rs 'b(0x3ff02c9a3e778061)' 'b(0x3ff02c9a3e778062)'
    control exp2m1-poly-ulp exp2m1_matches_core_math src/exp2m1/tables.rs 'b(0x3fac6b08d704a0bf)' 'b(0x3fac6b08d704a0c0)'
    control exp2m1-exceptions-tiny-ulp modes::exp2m1::upward_matches_core_math src/exp2m1/tables_exceptions_tiny.rs 'b(0xbfb4e2d8b0cead45)' 'b(0xbfb4e2d8b0cead46)'
    control exp2m1-exceptions-ulp modes::exp2m1::upward_matches_core_math src/exp2m1/tables_exceptions_1.rs 'b(0xbfe722e3006b8e0b)' 'b(0xbfe722e3006b8e0c)'
    # A fused multiply-add split: the error of the product of a_mul (the fast path's and the accurate path's).
    control exp2m1-split-fma exp2m1_matches_core_math src/exp2m1/helpers.rs '    (hi, fma(a, b, -hi))' '    (hi, a * b - hi)'
    # The harness pointed at a function that is not the port.
    control exp2m1-wrong-function exp2m1_matches_core_math tests/oracle/cases/round2.rs 'port: Port::One(exp2m1),' 'port: Port::One(libm::exp2),'
    # The rounding modes of exp2m1: each mode-dependent operation of the C, made wrong in one
    # directed mode, must be caught by exp2m1_with in that mode against the C run under fesetround.
    # The rounding test of the fast path taken to nearest, and the C's own test dropped.
    control exp2m1-pair-nearest modes::exp2m1::upward_matches_core_math src/exp2m1/mod.rs 'if let Some(r) = round_pair_scaled::<R>(h, l, err) {' 'if let Some(r) = round_pair_scaled::<Nearest>(h, l, err) {'
    control exp2m1-c-test-accepts modes::exp2m1::downward_matches_core_math src/exp2m1/mod.rs '    c_test::<R>(h, l, err)' '    c_test::<R>(h, l, 0.0)'
    # The saturation to -1 + 2^-54, and the overflow of an argument above 1024, as plain sums.
    control exp2m1-saturation-plain-sum modes::exp2m1::upward_matches_core_math src/exp2m1/mod.rs '        return round_sum::<R>(-1.0, b(0x3c90000000000000));' '        return -1.0 + b(0x3c90000000000000);'
    control exp2m1-overflow-plain-sum modes::exp2m1::downward_matches_core_math src/exp2m1/mod.rs '            round_product::<R>(x, b(0x7bffffffffffffff)),' '            x * b(0x7bffffffffffffff),'
    # The tables of exceptional cases, summed to nearest instead of in the mode.
    control exp2m1-exceptions-small-plain-sum modes::exp2m1::upward_matches_core_math src/exp2m1/small.rs '    if let Some((hi, lo)) = exceptional(&EXCEPTIONS_SMALL, x) {' '    if let Some((hi, lo)) = exceptional(&EXCEPTIONS_SMALL, x).map(|(hi, lo)| (hi + lo, 0.0)) {'
    control exp2m1-exceptions-tiny-plain-sum modes::exp2m1::downward_matches_core_math src/exp2m1/accurate.rs '    if let Some((hi, lo)) = exceptional(&EXCEPTIONS_TINY, x) {' '    if let Some((hi, lo)) = exceptional(&EXCEPTIONS_TINY, x).map(|(hi, lo)| (hi + lo, 0.0)) {'
    control exp2m1-exceptions-plain-sum modes::exp2m1::upward_matches_core_math src/exp2m1/accurate.rs '    if let Some((hi, lo)) = exceptional(&EXCEPTIONS, x) {' '    if let Some((hi, lo)) = exceptional(&EXCEPTIONS, x).map(|(hi, lo)| (hi + lo, 0.0)) {'
    # The accurate path: the sum that ends it, rounded to nearest in every mode.
    # The accurate paths' last sum, rounded to nearest in every mode.
    control exp2m1-accurate-tiny-last-sum modes::exp2m1::upward_matches_core_math src/exp2m1/accurate.rs '    round_sum::<R>(h, l) // exp2m1_accurate_tiny returns h + l' '    h + l'
    control exp2m1-accurate-last-sum modes::exp2m1::downward_matches_core_math src/exp2m1/accurate.rs '    round_sum::<R>(h, l) // exp2m1_accurate returns h + l' '    h + l'
    # The tiny arguments (|x| <= 2^-104): the last fused multiply-add taken to nearest.
    control exp2m1-tiny-last-fma-nearest modes::exp2m1::downward_matches_core_math src/exp2m1/small.rs '    round_fma::<R>(h, b(0x3950000000000000), h2)' '    crate::fma::fma(h, b(0x3950000000000000), h2)'
    # The NaN rule (src/nan.rs): a NaN argument returns itself, quieted, whichever the sign (a NaN below the
    # lower limit, and one above the upper); only the comparison of NaN bits sees it.
    control exp2m1-nan-payload-dropped exp2m1_matches_core_math src/exp2m1/mod.rs '                quieted(x)' '                crate::nan::DEFAULT_NAN' 'NAN BITS'
    control exp2m1-positive-nan-payload-dropped exp2m1_matches_core_math src/exp2m1/mod.rs '            return quieted(x);' '            return if x.is_nan() { crate::nan::DEFAULT_NAN } else { x };' 'NAN BITS'
    # Not controlled: the correction term of the tiny arguments, the C's fma(-h2, 0x1p106, h), taken to nearest
    # instead of in the mode. It changes no result any test reaches (the difference of two doubles that
    # differ by little is exact in every mode; only a h2 rounded onto the subnormal grid could make it
    # inexact, and no input tried does), and a mutant that agrees on every input tried cannot fail a control.
    # The exception flags of exp2m1 (src/exp2m1/status.rs): each decision made wrong in one mode must
    # be caught by the comparison with the flags the C raises under fesetround of that mode. The exact
    # results (the range of the integers narrowed at each end, and dropped), the overflow of 1024 itself
    # (whose result is the largest double downward), the overflow above it, the underflow limit one
    # step up and its direction, invalid dropped for a signaling NaN, and a result that is not exp2m1_with's.
    control exp2m1-status-exact-upper-end exception_status::exp2m1::nearest_matches_core_math src/exp2m1/status.rs '(-53.0..=53.0).contains(&x)' '(-53.0..=52.0).contains(&x)'
    control exp2m1-status-exact-lower-end exception_status::exp2m1::upward_matches_core_math src/exp2m1/status.rs '(-53.0..=53.0).contains(&x)' '(-52.0..=53.0).contains(&x)'
    control exp2m1-status-exact-dropped exception_status::exp2m1::downward_matches_core_math src/exp2m1/status.rs '    if x == x.trunc() && (-53.0..=53.0).contains(&x) {' '    if false {'
    control exp2m1-status-overflow-1024 exception_status::exp2m1::downward_matches_core_math src/exp2m1/status.rs '(x == 1024.0 && result.is_infinite())' '(x == 1024.0)'
    control exp2m1-status-overflow-above exception_status::exp2m1::nearest_matches_core_math src/exp2m1/status.rs 'x > 1024.0 ||' 'x > 1025.0 ||'
    control exp2m1-status-underflow-limit exception_status::exp2m1::upward_matches_core_math src/exp2m1/status.rs 'aix <= 0x0017_1547_652b_82fd ||' 'aix <= 0x0017_1547_652b_82fc ||'
    control exp2m1-status-underflow-limit-mode exception_status::exp2m1::downward_matches_core_math src/exp2m1/status.rs 'aix <= 0x0017_1547_652b_82fd ||' 'aix <= 0x0017_1547_652b_82fe ||'
    control exp2m1-status-underflow-result exception_status::exp2m1::upward_matches_core_math src/exp2m1/status.rs '< 0x0010_0000_0000_0000 {' '< 0x0008_0000_0000_0000 {'
    control exp2m1-status-invalid-dropped exception_status::exp2m1::nearest_matches_core_math src/exp2m1/status.rs 'if ix & (1 << 51) == 0 {' 'if ix & (1 << 51) == 2 {'
    control exp2m1-status-wrong-result exception_status::exp2m1::upward_matches_core_math src/exp2m1/status.rs 'let result = exp2m1_with::<R>(x);' 'let result = exp2m1_with::<crate::Nearest>(x);'
    # The table of flags written from IEEE 754 (tests/support/exp2m1_status.txt), wrong in one row: both
    # the port's test and the C's comparison with the table must fail.
    control exp2m1-status-table-port exp2m1::matches_the_table_in_downward_mode tests/support/exp2m1_status.txt 'one-thousand-twenty-four 0x4090000000000000 OX  OX  X   X' 'one-thousand-twenty-four 0x4090000000000000 OX  OX  OX  X' "table entries differ from IEEE 754" status_tables
    control exp2m1-status-table-c exception_status::exp2m1::core_math_c_raises_the_flags_of_ieee_754_on_the_table tests/support/exp2m1_status.txt 'underflow-limit-plus-one 0x00171547652b82fe X X UX UX' 'underflow-limit-plus-one 0x00171547652b82fe X X X UX' "table entries differ from IEEE 754"
}
