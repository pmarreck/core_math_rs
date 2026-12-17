# The controls of tgamma, sourced by check.sh (see tests/core-math/lib.sh for `control` and
# `unit_control`): each makes tgamma wrong in one way and requires the tests to fail.

controls_tgamma() {
    # A table constant changed by one ulp, or by enough units of its last place to matter where a later step
    # absorbs less (the error bound of a fast path, or a correction): the
    # polynomials of the fast paths, the helpers of its reflection and asymptotic ranges, the polynomials
    # of the accurate path (one in each of its nine intervals), and an entry of the table of exceptions.
    control tgamma-c-fast-ulp tgamma_matches_core_math src/tgamma/tables.rs 'b(0x3fefc7e0a6e9c2c9)' 'b(0x3fefc7e0a6e9d2c9)'
    control tgamma-cc-fast-ulp tgamma_matches_core_math src/tgamma/tables.rs 'b(0x3fefa658c23b1578)' 'b(0x3fefa658c23b1579)'
    control tgamma-c-mid-ulp tgamma_matches_core_math src/tgamma/mod.rs 'let c = &C_MID;' 'let c = &{ let mut t = C_MID; t[10] = f64::from_bits(t[10].to_bits() + 1073741824); t };'
    control tgamma-cc-mid-ulp tgamma_matches_core_math src/tgamma/tables.rs 'b(0x3c7c07f9774e12b3)' 'b(0x3c7c17f9774e12b3)'
    control tgamma-db-argument-ulp tgamma_matches_core_math src/tgamma/tables.rs 'b(0xc05dfe438a574b34)' 'b(0xc05dfe438a574b35)'
    control tgamma-c-small-ulp tgamma_matches_core_math src/tgamma/accurate_tables.rs 'b(0x3fefd56c1b531709)' 'b(0x3fefd56c5b531709)'
    control tgamma-cc-small-ulp tgamma_matches_core_math src/tgamma/accurate_tables.rs 'b(0x3c8dd92b465a81dd)' 'b(0x3c8dd92b465a91dd)'
    control tgamma-cl-160-ulp tgamma_matches_core_math src/tgamma/accurate_tables_a.rs 'b(0x3ed7df9be2dd4bfe)' 'b(0x3ed7df9be2dd4bff)'
    control tgamma-cl-128-ulp tgamma_matches_core_math src/tgamma/accurate_tables_a.rs 'b(0x3eac647adb963f23)' 'b(0x3eac647adb963f24)'
    control tgamma-cl-96-ulp tgamma_matches_core_math src/tgamma/accurate_tables_a.rs 'b(0x3ecc78cd57b8f02e)' 'b(0x3ecc78cd57b8f02f)'
    control tgamma-cl-64-ulp tgamma_matches_core_math src/tgamma/accurate_tables_b.rs 'b(0x3ed5707d010a8f9e)' 'b(0x3ed5707d010a8f9f)'
    control tgamma-cl-32-ulp tgamma_matches_core_math src/tgamma/accurate_tables_b.rs 'b(0x3ed08788e5afe5de)' 'b(0x3ed08788e5afe5df)'
    control tgamma-cl-26-ulp tgamma_matches_core_math src/tgamma/accurate_tables_b.rs 'b(0x3eca7b3763fc86d4)' 'b(0x3eca7b3763fc86d5)'
    control tgamma-cl-16-ulp tgamma_matches_core_math src/tgamma/accurate_tables_c.rs 'b(0x3e6d0981002b8dcd)' 'b(0x3e6d0981002b8dce)'
    control tgamma-cl-8-ulp tgamma_matches_core_math src/tgamma/accurate_tables_c.rs 'b(0x3ec088c57e431647)' 'b(0x3ec088c57e431648)'
    control tgamma-cl-0-ulp tgamma_matches_core_math src/tgamma/accurate_tables_c.rs 'b(0x3ebe7866c657d7e3)' 'b(0x3ebe7866c657d7e4)'
    control tgamma-ch-160-ulp tgamma_matches_core_math src/tgamma/accurate_tables_a.rs 'b(0x4004569000000000)' 'b(0x4004569000000001)'
    control tgamma-ch-0-ulp tgamma_matches_core_math src/tgamma/accurate_tables_c.rs 'b(0x3ff7437000000000)' 'b(0x3ff7437000000001)'
    control tgamma-r1-ulp tgamma_matches_core_math src/tgamma/asym_tables.rs 'b(0x3fef508000000000)' 'b(0x3fef508000000001)'
    control tgamma-l1-ulp tgamma_matches_core_math src/tgamma/asym_tables.rs 'b(0x3f962d07ab000000)' 'b(0x3f962d07ab001000)'
    control tgamma-log-c-ulp tgamma_matches_core_math src/tgamma/asym_tables.rs 'b(0x3fd55555555543d5)' 'b(0x3fd55565555543d5)'
    control tgamma-st-ulp tgamma_matches_core_math src/tgamma/asym_tables.rs 'b(0x3f992155f7a3667e)' 'b(0x3f992155f7a3667f)'
    control tgamma-sinpi-c-ulp tgamma_matches_core_math src/tgamma/asym_tables.rs 'b(0x3e503c1f081b5ac4)' 'b(0x3e503c2f081b5ac4)'
    control tgamma-e0-ulp tgamma_matches_core_math src/tgamma/asym_tables.rs 'b(0x3ff059b0d3158574)' 'b(0x3ff059b0d3158575)'
    control tgamma-e1-ulp tgamma_matches_core_math src/tgamma/asym_tables.rs 'b(0x3ff002c605e2e8cf)' 'b(0x3ff002c605e2e8d0)'
    control tgamma-exp-c-ulp tgamma_matches_core_math src/tgamma/asym_tables.rs 'b(0x3f462e42fefa39ef)' 'b(0x3f462e42fefa39f0)'
    control tgamma-asym-large-ulp tgamma_matches_core_math src/tgamma/asym_tables.rs 'b(0x3fb5555555555555)' 'b(0x3fb5555555555556)'
    control tgamma-asym-small-ulp tgamma_matches_core_math src/tgamma/asym_tables.rs 'b(0x3fb5555555555541)' 'b(0x3fb5555555555542)'
    # One fused multiply-add split into a multiplication and an addition: in the fast path, and in the accurate path's
    # exact product, its reciprocal and its quotient of products.
    control tgamma-split-fma tgamma_matches_core_math src/tgamma/mod.rs 'let fl = f(fma(fh.v(), -z, 1.0)) * fh;' 'let fl = f(fh.v() * -z + 1.0) * fh;'
    control tgamma-split-fma-central tgamma_matches_core_math src/tgamma/mod.rs 'let rl = (fm(rh, -wh, n(1.0)) - wl * rh) * rh;' 'let rl = ((rh * -wh + n(1.0)) - wl * rh) * rh;'
    control tgamma-split-fma-reflection tgamma_matches_core_math src/tgamma/mod.rs 'let mut rl = rcp * (pil - ll * rh - fm(rh, lh, n(-pih)));' 'let mut rl = rcp * (pil - ll * rh - (rh * lh + n(-pih)));'
    control tgamma-split-fma-accurate-product tgamma_matches_core_math src/tgamma/accurate.rs 'let z0l = fm(x, x0, -z0);' 'let z0l = x * x0 + -z0;'
    control tgamma-split-fma-accurate-reciprocal tgamma_matches_core_math src/tgamma/accurate.rs 'let dh = fm(fh, -x, f(1.0));' 'let dh = fh * -x + f(1.0);'
    control tgamma-split-fma-accurate-inverse tgamma_matches_core_math src/tgamma/accurate.rs 'let rl = (fm(rh, -wh, f(1.0)) - wl * rh) * rh;' 'let rl = ((rh * -wh + f(1.0)) - wl * rh) * rh;'
    # The rounding modes: each decision made wrong in one directed mode must be caught by tgamma_with in that mode
    # against the C run under fesetround.
    control tgamma-overflow-plain modes::tgamma::downward_matches_core_math src/tgamma/mod.rs 'return round_sum::<R>(b(0x7fef000000000000), b(0x7fef000000000000));' 'return f64::INFINITY;'
    control tgamma-two-pow-minus-1024-plain modes::tgamma::toward_zero_matches_core_math src/tgamma/mod.rs 'return round_sum::<R>(b(0x7fefffffffffffff), b(0x7c90000000000000));' 'return f64::INFINITY;'
    control tgamma-pole-quotient-plain modes::tgamma::upward_matches_core_math src/tgamma/mod.rs 'let mut r = f::<R>(1.0) / f(x);' 'let mut r = f::<R>(1.0 / x);'
    control tgamma-pole-power-of-two-plain modes::tgamma::downward_matches_core_math src/tgamma/mod.rs 'r = r - 0.5;' 'r = f(r.v() - 0.5);'
    control tgamma-factorial-sum-plain modes::tgamma::upward_matches_core_math src/tgamma/mod.rs 'return (t0h + t0l).v();' 'return t0h.v() + t0l.v();'
    control tgamma-underflow-away modes::tgamma::upward_matches_core_math src/tgamma/mod.rs 'return underflow::<R>(SGN[(k & 1) as usize] < 0.0);' 'return SGN[(k & 1) as usize] * 0.0;'
    control tgamma-fast-error-narrow modes::tgamma::toward_zero_matches_core_math src/tgamma/mod.rs 'let eps = fh * 1e-21;' 'let eps = fh * 1e-23;'
    control tgamma-fast-error-narrow-asymptotic modes::tgamma::upward_matches_core_math src/tgamma/mod.rs 'let eps = lh * (2e-21 + x * 1.84e-22);' 'let eps = lh * (2e-23 + x * 1.84e-24);'
    control tgamma-fast-error-narrow-small modes::tgamma::downward_matches_core_math src/tgamma/mod.rs 'let eps = fh * (3.5e-19 + (x2 * x4) * 4e-15);' 'let eps = fh * (3.5e-21 + (x2 * x4) * 4e-17);'
    control tgamma-fast-error-narrow-reflection modes::tgamma::upward_matches_core_math src/tgamma/mod.rs 'let eps = rh * (8.7e-21 - x * 1.46e-22);' 'let eps = rh * (8.7e-23 - x * 1.46e-24);'
    control tgamma-accurate-sum-plain modes::tgamma::upward_matches_core_math src/tgamma/accurate.rs 'let mut res = (fh + fl).v().to_bits();' 'let mut res = (fh.v() + fl.v()).to_bits();'
    control tgamma-accurate-small-sum-plain modes::tgamma::downward_matches_core_math src/tgamma/accurate.rs '    (fh + fl).v()' '    fh.v() + fl.v()'
    control tgamma-accurate-mode-probe-dropped modes::tgamma::downward_matches_core_math src/tgamma/accurate.rs 'crr = ((f(p54) + p107) - p54) + ((f(p53) - p107) - p53);' 'crr = f(0.0);'
    control tgamma-accurate-mode-probe-toward-zero modes::tgamma::toward_zero_matches_core_math src/tgamma/accurate.rs 'crr = p53 - op;' 'crr = f(0.0);'
    control tgamma-accurate-correction-scale modes::tgamma::toward_zero_matches_core_math src/tgamma/accurate.rs '* crr * 1.04);' '* crr * 1.0);'
    control tgamma-accurate-database-sum-plain modes::tgamma::downward_matches_core_math src/tgamma/accurate.rs 'return (f::<R>(row[1]) + row[2]).v();' 'return row[1] + row[2];'
    control tgamma-accurate-database-dropped tgamma_matches_core_math src/tgamma/accurate.rs 'if ub.v() != lb.v() {' 'if ub.v() != lb.v() && false {'
    control tgamma-accurate-error-narrow modes::tgamma::downward_matches_core_math src/tgamma/accurate.rs 'let eps = f::<R>(b(0x398e000000000000)) * fh;' 'let eps = f::<R>(b(0x3900000000000000)) * fh;'
    control tgamma-accurate-subnormal-sum-plain modes::tgamma::upward_matches_core_math src/tgamma/accurate.rs 'res = (fh2 + fl).v().to_bits();' 'res = (fh2.v() + fl.v()).to_bits();'
    # The rounding test of the fast paths, shared (src/modefloat.rs): the error bound dropped in each mode family.
    control tgamma-decide-nearest-eps-zero tgamma_matches_core_math src/modefloat.rs 'round_pair_scaled::<R>(fh, fl, eps)' 'round_pair_scaled::<R>(fh, fl, 0.0)'
    control tgamma-decide-directed-eps-zero modes::tgamma::upward_matches_core_math src/modefloat.rs 'rounding_decide::<R>(fh, fl, eps)' 'rounding_decide::<R>(fh, fl, 0.0)'
    control tgamma-accurate-plain-sums modes::tgamma::upward_matches_core_math src/modefloat.rs 'operator!(Add, add, |a, b| round_sum::<R>(a, b));' 'operator!(Add, add, |a, b| a + b);'
    control tgamma-accurate-plain-products modes::tgamma::upward_matches_core_math src/modefloat.rs 'operator!(Mul, mul, |a, b| round_product::<R>(a, b));' 'operator!(Mul, mul, |a, b| a * b);'
    control tgamma-accurate-plain-quotients modes::tgamma::downward_matches_core_math src/modefloat.rs 'operator!(Div, div, |a, b| round_div::<R>(a, b));' 'operator!(Div, div, |a, b| a / b);'
    unit_control tgamma-accurate-plain-fma modefloat::tests::operators_are_the_shared_helpers_for_every_range src/modefloat.rs 'f(round_fma::<R>(a.0, b.0, c.0))' 'f(crate::fma::fma(a.0, b.0, c.0))'
    # The operations of the mode (src/modefloat.rs), where the oracle cannot see a mistake: each operator made plain
    # (the oracle's inputs reach no product, quotient or fused multiply-add below 2^-969), and the sum of a tiny product.
    unit_control tgamma-operator-sum-plain modefloat::tests::operators_are_the_shared_helpers_for_every_range src/modefloat.rs 'operator!(Sub, sub, |a, b| round_sum::<R>(a, -b));' 'operator!(Sub, sub, |a, b| a - b);'
    unit_control tgamma-operator-product-plain modefloat::tests::operators_are_the_shared_helpers_for_every_range src/modefloat.rs 'operator!(Mul, mul, |a, b| round_product::<R>(a, b));' 'operator!(Mul, mul, |a, b| a * b);'
    unit_control tgamma-operator-quotient-plain modefloat::tests::operators_are_the_shared_helpers_for_every_range src/modefloat.rs 'operator!(Div, div, |a, b| round_div::<R>(a, b));' 'operator!(Div, div, |a, b| a / b);'
    unit_control tgamma-tiny-fused-plain modefloat::tests::tiny_operands_round_in_the_mode src/modefloat.rs 'f(round_fma::<R>(a.0, b.0, c.0))' 'f(crate::fma::fma(a.0, b.0, c.0))'
    unit_control tgamma-tiny-quotient-plain modefloat::tests::tiny_operands_round_in_the_mode src/modefloat.rs 'operator!(Div, div, |a, b| round_div::<R>(a, b));' 'operator!(Div, div, |a, b| a / b);'
    unit_control tgamma-tiny-product-plain modefloat::tests::a_product_that_underflows_is_the_least_subnormal_or_zero src/modefloat.rs 'operator!(Mul, mul, |a, b| round_product::<R>(a, b));' 'operator!(Mul, mul, |a, b| a * b);'
    # An entry of the table of exceptions, wrong in its result: the oracle compares the arguments of the table.
    control tgamma-db-result-ulp tgamma_matches_core_math src/tgamma/tables.rs 'b(0x79381a5fa517374f)' 'b(0x79381a5fa5173750)'
    # The special cases of every mode.
    control tgamma-minus-infinity-infinity modes::tgamma::nearest_matches_core_math src/tgamma/mod.rs 'return NAN; // -inf: invalid' 'return f64::INFINITY; // -inf: invalid'
    control tgamma-negative-integer-zero modes::tgamma::downward_matches_core_math src/tgamma/mod.rs 'return NAN; // a negative integer' 'return 0.0; // a negative integer'
    control tgamma-overflow-threshold modes::tgamma::upward_matches_core_math src/tgamma/mod.rs 'if x >= b(0x406573fae561f648) {' 'if x >= b(0x406573fae561f649) {'
    # The NaN rule (src/nan.rs), which the comparison with the C cannot see (it takes any NaN for any NaN): a NaN
    # argument returned as the default NaN (payload and sign dropped), and an invalid result of the wrong sign.
    control tgamma-nan-payload-dropped tgamma_matches_core_math src/tgamma/mod.rs 'return quieted(x);' 'return DEFAULT_NAN;' 'NAN BITS'
    unit_control tgamma-nan-unit-payload-dropped tgamma::tests::nans_follow_the_nan_rule_in_every_mode src/tgamma/mod.rs 'return quieted(x);' 'return x;'
    control tgamma-invalid-nan-negative tgamma_matches_core_math src/tgamma/mod.rs 'const NAN: f64 = DEFAULT_NAN;' 'const NAN: f64 = f64::from_bits(0xfff8_0000_0000_0000);' 'NAN BITS'
    # The exception flags: each decision made wrong in one mode must be caught by the comparison with the flags
    # the C raises.
    control tgamma-status-zero-invalid exception_status::tgamma::nearest_matches_core_math src/tgamma/status.rs 'return Status::DIVIDE_BY_ZERO;' 'return Status::INVALID;'

    control tgamma-status-negative-integer-silent exception_status::tgamma::downward_matches_core_math src/tgamma/status.rs 'return Status::INVALID;' 'return Status::NONE;'
    control tgamma-status-infinity-inexact exception_status::tgamma::toward_zero_matches_core_math src/tgamma/status.rs 'if bits == 0x7ff0_0000_0000_0000 {' 'if bits == 0x7ff0_0000_0000_0001 {'
    control tgamma-status-factorial-inexact exception_status::tgamma::nearest_matches_core_math src/tgamma/status.rs 'return if x <= 23.0 {' 'return if x <= 22.0 {'
    control tgamma-status-factorial-exact-too-far exception_status::tgamma::upward_matches_core_math src/tgamma/status.rs 'return if x <= 23.0 {' 'return if x <= 24.0 {'
    control tgamma-status-overflow-dropped exception_status::tgamma::downward_matches_core_math src/tgamma/status.rs 'if x >= OVERFLOW_FROM {' 'if x >= OVERFLOW_FROM && false {'
    control tgamma-status-overflow-threshold exception_status::tgamma::toward_zero_matches_core_math src/tgamma/status.rs 'if x >= OVERFLOW_FROM {' 'if x >= OVERFLOW_FROM * 1.0000001 {'
    control tgamma-status-pole-overflow-dropped exception_status::tgamma::nearest_matches_core_math src/tgamma/status.rs 'if magnitude < 0x0004_0000_0000_0000 || bits == 0x8004_0000_0000_0000 {' 'if false {'
    control tgamma-status-two-pow-minus-1024-always exception_status::tgamma::downward_matches_core_math src/tgamma/status.rs 'matches!(R::MODE, RoundingMode::Nearest | RoundingMode::Upward)' 'true'
    control tgamma-status-two-pow-minus-1024-never exception_status::tgamma::nearest_matches_core_math src/tgamma/status.rs 'matches!(R::MODE, RoundingMode::Nearest | RoundingMode::Upward)' 'false'
    control tgamma-status-underflow-dropped exception_status::tgamma::upward_matches_core_math src/tgamma/status.rs 'return Status::UNDERFLOW | Status::INEXACT;' 'return Status::INEXACT;'
    control tgamma-status-underflow-threshold exception_status::tgamma::nearest_matches_core_math src/tgamma/status.rs 'result.abs() < LEAST_NORMAL' 'result.abs() < LEAST_NORMAL * 4.0'
    control tgamma-status-invalid-dropped exception_status::tgamma::nearest_matches_core_math src/tgamma/status.rs 'if bits & (1 << 51) == 0 {' 'if bits & (1 << 51) == 2 {'
    control tgamma-status-wrong-result exception_status::tgamma::upward_matches_core_math src/tgamma/status.rs 'let result = tgamma_with::<R>(x);' 'let result = tgamma_with::<crate::Nearest>(x);'
    # The table of flags written from IEEE 754 (tests/support/tgamma_status.txt), wrong in one row: both the
    # port's test and the C's comparison with the table must fail.
    control tgamma-status-table-port tgamma::matches_the_table_in_upward_mode tests/support/tgamma_status.txt 'two-pow-minus-1024          0x0004000000000000  OX  OX  X   X' 'two-pow-minus-1024          0x0004000000000000  OX  X   X   X' "table entries differ from IEEE 754" status_tables
    control tgamma-status-table-c exception_status::tgamma::core_math_c_raises_the_flags_of_ieee_754_on_the_table tests/support/tgamma_status.txt 'twenty-three                0x4037000000000000  -   -   -   -' 'twenty-three                0x4037000000000000  -   X   -   -' "table entries differ from IEEE 754"
}
