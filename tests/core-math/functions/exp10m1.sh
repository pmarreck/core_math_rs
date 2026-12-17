# The controls of exp10m1, sourced by check.sh (see tests/core-math/lib.sh for `control` and
# `unit_control`): each makes exp10m1 wrong in one way and requires the tests to fail.
controls_exp10m1() {
    # A table constant one ulp off: the table of 2^(i/64) of the fast path, and one entry of each table
    # of exceptional cases (hard cases of the directed modes, all in the worst-case file).
    control exp10m1-table-ulp exp10m1_matches_core_math src/exp10m1/tables.rs 'b(0x3ff02c9a3e778061)' 'b(0x3ff02c9a3e778062)'
    control exp10m1-exceptions-tiny-ulp modes::exp10m1::nearest_matches_core_math src/exp10m1/tables_exceptions_tiny_1.rs 'b(0xbfba0cb777fb6deb)' 'b(0xbfba0cb777fb6dec)'
    # A fused multiply-add split: the error of the product of a_mul (the fast path's and the accurate path's).
    control exp10m1-split-fma exp10m1_matches_core_math src/exp10m1/helpers.rs '    (hi, fma(a, b, -hi))' '    (hi, a * b - hi)'
    # The harness pointed at a function that is not the port.
    control exp10m1-wrong-function exp10m1_matches_core_math tests/oracle/cases/round2.rs 'port: Port::One(exp10m1),' 'port: Port::One(libm::exp10),'
    # The rounding modes of exp10m1: each mode-dependent operation of the C, made wrong in one
    # directed mode, must be caught by exp10m1_with in that mode against the C run under fesetround.
    # The rounding test of the fast path taken to nearest, and the C's own test dropped.
    control exp10m1-pair-nearest modes::exp10m1::upward_matches_core_math src/exp10m1/mod.rs 'if let Some(r) = round_pair_scaled::<R>(h, l, err) {' 'if let Some(r) = round_pair_scaled::<Nearest>(h, l, err) {'
    control exp10m1-c-test-accepts modes::exp10m1::downward_matches_core_math src/exp10m1/mod.rs '    c_test::<R>(h, l, err)' '    c_test::<R>(h, l, 0.0)'
    # The saturation to -1 + 2^-54, and the overflow product of an argument above the limit, as plain operations.
    control exp10m1-saturation-plain-sum modes::exp10m1::upward_matches_core_math src/exp10m1/mod.rs '        return round_sum::<R>(-1.0, b(0x3c90000000000000));' '        return -1.0 + b(0x3c90000000000000);'
    control exp10m1-overflow-plain-product modes::exp10m1::downward_matches_core_math src/exp10m1/mod.rs '        return round_product::<R>(b(0x7fefffffffffffff), x);' '        return b(0x7fefffffffffffff) * x;'
    # The tables of exceptional cases, summed to nearest instead of in the mode.
    control exp10m1-exceptions-small-plain-sum modes::exp10m1::upward_matches_core_math src/exp10m1/small.rs '    if let Some((hi, lo)) = exceptional(&EXCEPTIONS_SMALL, x) {' '    if let Some((hi, lo)) = exceptional(&EXCEPTIONS_SMALL, x).map(|(hi, lo)| (hi + lo, 0.0)) {'
    control exp10m1-exceptions-tiny-plain-sum modes::exp10m1::downward_matches_core_math src/exp10m1/accurate.rs '    if let Some((hi, lo)) = exceptional(&EXCEPTIONS_TINY, x) {' '    if let Some((hi, lo)) = exceptional(&EXCEPTIONS_TINY, x).map(|(hi, lo)| (hi + lo, 0.0)) {'
    control exp10m1-exceptions-plain-sum modes::exp10m1::upward_matches_core_math src/exp10m1/accurate.rs '    if let Some((hi, lo)) = exceptional(&EXCEPTIONS, x) {' '    if let Some((hi, lo)) = exceptional(&EXCEPTIONS, x).map(|(hi, lo)| (hi + lo, 0.0)) {'
    # The accurate paths' last sum, rounded to nearest in every mode.
    control exp10m1-accurate-tiny-last-sum modes::exp10m1::upward_matches_core_math src/exp10m1/accurate.rs '    round_sum::<R>(h, l) // exp10m1_accurate_tiny returns h + l' '    h + l'
    control exp10m1-accurate-last-sum modes::exp10m1::downward_matches_core_math src/exp10m1/accurate.rs '    round_sum::<R>(h, l) // exp10m1_accurate returns h + l' '    h + l'
    # The tiny arguments (|x| <= 2^-104): the last fused multiply-add taken to nearest; the C's `fma(C2 * x, x, l)` of
    # the next range as a plain sum; and the two exceptional subnormal arguments computed as the generic path does.
    control exp10m1-tiny-last-fma-nearest modes::exp10m1::downward_matches_core_math src/exp10m1/small.rs '    round_fma::<R>(h, b(0x3950000000000000), h2)' '    crate::fma::fma(h, b(0x3950000000000000), h2)'
    control exp10m1-small-c2-fma modes::exp10m1::nearest_matches_core_math src/exp10m1/small.rs '    let l = round_fma::<R>(round_product::<R>(C2, x), x, l);' '    let l = l + C2 * x * x;'
    control exp10m1-subnormal-exception-plain modes::exp10m1::upward_matches_core_math src/exp10m1/small.rs '    if let Some(result) = subnormal_exception::<R>(x) {' '    if let Some(result) = subnormal_exception::<crate::rounding::Nearest>(x) {'
    # The NaN rule (src/nan.rs): a NaN argument returns itself, quieted, whichever the sign (a NaN below the
    # lower limit, and one above the upper); only the comparison of NaN bits sees it.
    control exp10m1-nan-payload-dropped exp10m1_matches_core_math src/exp10m1/mod.rs '                quieted(x)' '                crate::nan::DEFAULT_NAN' 'NAN BITS'
    control exp10m1-positive-nan-payload-dropped exp10m1_matches_core_math src/exp10m1/mod.rs '            return quieted(x);' '            return if x.is_nan() { crate::nan::DEFAULT_NAN } else { x };' 'NAN BITS'
    # Not controlled: the correction term of the tiny arguments, the C's fma(-h2, 0x1p106, h), taken to nearest
    # instead of in the mode. It changes no result any test reaches (the difference of two doubles that
    # differ by little is exact in every mode; only a h2 rounded onto the subnormal grid could make it
    # inexact, and no input tried does), and a mutant that agrees on every input tried cannot fail a control.
    # The exception flags of exp10m1 (src/exp10m1/status.rs): each decision made wrong in one mode must
    # be caught by the comparison with the flags the C raises under fesetround of that mode. The exact
    # results (the range of the integers narrowed at each end, and dropped), the overflow threshold,
    # the underflow limit, invalid dropped for a signaling NaN, and a result that is not exp10m1_with's.
    control exp10m1-status-exact-upper-end exception_status::exp10m1::nearest_matches_core_math src/exp10m1/status.rs '(1.0..=15.0).contains(&x)' '(1.0..=14.0).contains(&x)'
    control exp10m1-status-exact-lower-end exception_status::exp10m1::upward_matches_core_math src/exp10m1/status.rs '(1.0..=15.0).contains(&x)' '(2.0..=15.0).contains(&x)'
    control exp10m1-status-exact-dropped exception_status::exp10m1::downward_matches_core_math src/exp10m1/status.rs '    if x == x.trunc() && (1.0..=15.0).contains(&x) {' '    if false {'
    control exp10m1-status-overflow-threshold exception_status::exp10m1::nearest_matches_core_math src/exp10m1/status.rs 'aix > 0x4073_4413_509f_79fe {' 'aix > 0x4073_4413_509f_79ff {'
    control exp10m1-status-underflow-never exception_status::exp10m1::downward_matches_core_math src/exp10m1/status.rs 'if aix <= 0x0006_f2de_c549_b943 || result.to_bits() & (!0u64 >> 1) < 0x0010_0000_0000_0000 {' 'if false {'
    control exp10m1-status-invalid-dropped exception_status::exp10m1::nearest_matches_core_math src/exp10m1/status.rs 'if ix & (1 << 51) == 0 {' 'if ix & (1 << 51) == 2 {'
    control exp10m1-status-wrong-result exception_status::exp10m1::upward_matches_core_math src/exp10m1/status.rs 'let result = exp10m1_with::<R>(x);' 'let result = exp10m1_with::<crate::Nearest>(x);'
    # The table of flags written from IEEE 754 (tests/support/exp10m1_status.txt), wrong in one row: both
    # the port's test and the C's comparison with the table must fail.
    control exp10m1-status-table-port exp10m1::matches_the_table_in_upward_mode tests/support/exp10m1_status.txt 'overflow-threshold   0x40734413509f79ff  OX  OX  OX  OX' 'overflow-threshold   0x40734413509f79ff  OX  X   OX  OX' "table entries differ from IEEE 754" status_tables
    control exp10m1-status-table-c exception_status::exp10m1::core_math_c_raises_the_flags_of_ieee_754_on_the_table tests/support/exp10m1_status.txt 'underflow-limit      0x0006f2dec549b943  UX  UX  UX  UX' 'underflow-limit      0x0006f2dec549b943  UX  UX  X   UX' "table entries differ from IEEE 754"
}
