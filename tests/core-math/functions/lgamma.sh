# The controls of lgamma, sourced by check.sh (see tests/core-math/lib.sh for `control` and
# `unit_control`): each makes lgamma wrong in one way and requires the tests to fail.

controls_lgamma() {
    unit_control lgamma-r-wrong-mode lgamma::sign::tests::sign_is_the_signgam_of_the_c src/lgamma/mod.rs '(lgamma_with::<R>(x), lgamma_sign(x))' '(lgamma(x), lgamma_sign(x))'
    unit_control lgamma-r-dropped-flags lgamma::sign::tests::sign_is_the_signgam_of_the_c src/lgamma/mod.rs '((value, lgamma_sign(x)), status)' '((value, lgamma_sign(x)), Status::NONE)'
    unit_control lgamma-r-wrong-sign lgamma::sign::tests::sign_is_the_signgam_of_the_c src/lgamma/mod.rs 'lgamma_r_with::<Nearest>(x)' '(lgamma(x), 1)'
    # A table constant off by one ulp (or more, where the next step corrects a smaller change): the
    # piecewise approximation of the fast path and its small-argument and asymptotic forms, the
    # tables of its logarithm and of sin(pi x), the accurate path's polynomials, logarithm, sine and
    # asymptotic expansion, its expansions around the roots, and an entry of the table of exceptions.
    control lgamma-offs-ulp lgamma_matches_core_math src/lgamma/tables.rs 'b(0x3fe3fe8980000000)' 'b(0x3fe3fe8980000001)'
    control lgamma-cl-ulp lgamma_matches_core_math src/lgamma/tables.rs 'b(0xc0118ad63ca097e9)' 'b(0xc0118ad67ca097e9)'
    control lgamma-c0-small-ulp lgamma_matches_core_math src/lgamma/tables.rs 'b(0x3c56cb9a4ff7c53b)' 'b(0x3c58cb9a4ff7c53b)'
    control lgamma-q-small-ulp lgamma_matches_core_math src/lgamma/tables.rs 'b(0x3fc5b40cb100b9bf)' 'b(0x3fc5b40cf100b9bf)'
    control lgamma-asym-c-ulp lgamma_matches_core_math src/lgamma/tables.rs 'b(0x3fb55555555554c1)' 'b(0x3fb55555555554c2)'
    control lgamma-asym-q-ulp lgamma_matches_core_math src/lgamma/tables.rs 'b(0x3f4a019f47b230fd)' 'b(0x3f4a019f87b230fd)'
    control lgamma-ch-ulp lgamma_matches_core_math src/lgamma/ch_tables.rs 'b(0xbffc771ed8981f3e)' 'b(0xbffc771ed8981f3f)'
    control lgamma-r1-ulp lgamma_matches_core_math src/lgamma/log_tables.rs 'b(0x3fef508000000000)' 'b(0x3fef508000000001)'
    control lgamma-l1-ulp lgamma_matches_core_math src/lgamma/log_tables.rs 'b(0x3f962d07ab000000)' 'b(0x3f962d07ab000001)'
    control lgamma-log-c-ulp lgamma_matches_core_math src/lgamma/log_tables.rs 'b(0x3fd55555555543d5)' 'b(0x3fd55555955543d5)'
    control lgamma-c0-ulp lgamma_matches_core_math src/lgamma/accurate_tables.rs 'b(0x3c71873d891220df)' 'b(0x3c73873d891220df)'
    control lgamma-b-ulp lgamma_matches_core_math src/lgamma/accurate_tables.rs 'b(0x3fa2aed059bd608a)' 'b(0x3fa2aed059bd608b)'
    control lgamma-db-ulp modes::lgamma::downward_matches_core_math src/lgamma/accurate_tables.rs 'b(0xc021b649eb4316fb)' 'b(0xc021b649eb4316fc)'
    control lgamma-r1-acc-ulp lgamma_matches_core_math src/lgamma/log_acc_tables.rs 'b(0x3fef508000000000)' 'b(0x3fef508000000001)'
    control lgamma-loga-c-ulp lgamma_matches_core_math src/lgamma/log_acc_tables.rs 'b(0xbfe0000000000000)' 'b(0xbfe0000000000001)'
    control lgamma-stpi-ulp lgamma_matches_core_math src/lgamma/sinpi_tables.rs 'b(0x3f7fff2d746c8895)' 'b(0x3f7fff2d746c8896)'
    control lgamma-sp-c-ulp lgamma_matches_core_math src/lgamma/sinpi_tables.rs 'b(0xbd555d3c7e3bd8bf)' 'b(0xbd555d7c7e3bd8bf)'
    control lgamma-sp-s-ulp lgamma_matches_core_math src/lgamma/sinpi_tables.rs 'b(0x3dd466bc67748efc)' 'b(0x3dd466bca7748efc)'
    control lgamma-spa-c-ulp lgamma_matches_core_math src/lgamma/sinpi_tables.rs 'b(0xbbd692b71366c792)' 'b(0xbbd892b71366c792)'
    control lgamma-spa-s-ulp lgamma_matches_core_math src/lgamma/sinpi_tables.rs 'b(0x3c31a62633145c07)' 'b(0x3c33a62633145c07)'
    control lgamma-aa-large-ulp lgamma_matches_core_math src/lgamma/asym_tables.rs 'b(0x3c73494bc9001766)' 'b(0x3c75494bc9001766)'
    control lgamma-aa-medium-ulp lgamma_matches_core_math src/lgamma/asym_tables.rs 'b(0x3c73494bc9007f28)' 'b(0x3c73594bc9007f28)'
    control lgamma-aa-small-ulp lgamma_matches_core_math src/lgamma/asym_tables.rs 'b(0x3c73494bce9b5c50)' 'b(0x3c73594bce9b5c50)'
    control lgamma-root-x0-ulp lgamma_matches_core_math src/lgamma/root_tables_a.rs 'b(0x3c855f64f98af8d0)' 'b(0x3c855f64f98af8d1)'
    control lgamma-root-c1-ulp lgamma_matches_core_math src/lgamma/root_tables_a.rs 'b(0xbc8775909a36a68c)' 'b(0xbc8775a09a36a68c)'
    control lgamma-root-c5-ulp lgamma_matches_core_math src/lgamma/root_tables_a.rs 'b(0x403aca5cf4921642)' 'b(0x403aca5cf4921643)'
    control lgamma-root-c17-ulp lgamma_matches_core_math src/lgamma/root_tables_b.rs 'b(0x414baf825a0c63b2)' 'b(0x414baf825a0c63b3)'
    # One fused multiply-add split into a multiplication and an addition: in the fast path, its
    # logarithm, and the accurate path's logarithm, sine and asymptotic expansion.
    control lgamma-split-fma lgamma_matches_core_math src/lgamma/mod.rs 'let zl = n(fma(zh.v(), -ax.v(), 1.0)) * zh;' 'let zl = n(zh.v() * -ax.v() + 1.0) * zh;'
    control lgamma-split-fma-log lgamma_matches_core_math src/lgamma/helpers.rs 'let dx = f::<Nearest>(fma(r, tf.v(), -1.0));' 'let dx = f::<Nearest>(r * tf.v() - 1.0);'
    control lgamma-split-fma-log-low lgamma_matches_core_math src/lgamma/helpers.rs 'let dxl = fma(r, tf.v(), -o.v());' 'let dxl = r * tf.v() - o.v();'
    control lgamma-split-fma-sinpi lgamma_matches_core_math src/lgamma/helpers.rs 'let z2l = f(fma(z.v(), z.v(), -z2.v()));' 'let z2l = f(z.v() * z.v() - z2.v());'
    control lgamma-split-fma-accurate-log lgamma_matches_core_math src/lgamma/accurate_helpers.rs 'let dxl = fm(r, tf, -o);' 'let dxl = r * tf + -o;'
    control lgamma-split-fma-accurate-sinpi lgamma_matches_core_math src/lgamma/accurate_helpers.rs 'let d2l = fm(d, d, -d2h);' 'let d2l = d * d + -d2h;'
    control lgamma-split-fma-accurate-asym lgamma_matches_core_math src/lgamma/accurate_helpers.rs 'let l0xl = fm(l0, wh, -l0x);' 'let l0xl = l0 * wh + -l0x;'
    control lgamma-split-fma-accurate-reciprocal lgamma_matches_core_math src/lgamma/accurate_helpers.rs 'let zl = (fm(zh, -xh, f(1.0)) - dz) * zh;' 'let zl = ((zh * -xh + f(1.0)) - dz) * zh;'
    # The rounding modes: each decision made wrong in one directed mode must be caught by lgamma_with
    # in that mode against the C run under fesetround.
    control lgamma-overflow-plain modes::lgamma::downward_matches_core_math src/lgamma/mod.rs 'return round_product::<R>(b(0x7fef000000000000), b(0x7fef000000000000));' 'return f64::INFINITY;'
    control lgamma-special-argument-plain modes::lgamma::downward_matches_core_math src/lgamma/mod.rs 'return round_sum::<R>(b(0x7feffffffffffffe), -b(0x7c80000000000000));' 'return b(0x7feffffffffffffe) - b(0x7c80000000000000);'
    control lgamma-special-argument-plain-second modes::lgamma::downward_matches_core_math src/lgamma/mod.rs 'return round_sum::<R>(b(0x7fefffffffffffff), -b(0x7c80000000000000));' 'return b(0x7fefffffffffffff) - b(0x7c80000000000000);'
    control lgamma-huge-negative-zero modes::lgamma::nearest_matches_core_math src/lgamma/mod.rs 'return f64::INFINITY; // huge negative integer' 'return 0.0; // huge negative integer'
    control lgamma-pole-negative modes::lgamma::upward_matches_core_math src/lgamma/mod.rs '        if x <= 0.0 {' '        if x < 0.0 {'
    control lgamma-one-negative-zero modes::lgamma::downward_matches_core_math src/lgamma/mod.rs '            return 0.0;' '            return -0.0;'
    control lgamma-infinity-signed modes::lgamma::nearest_matches_core_math src/lgamma/mod.rs 'return x.abs();' 'return x;'
    control lgamma-nan-zero modes::lgamma::toward_zero_matches_core_math src/lgamma/mod.rs 'return quieted(x);' 'return 0.0;'
    # The NaN rule (src/nan.rs): a NaN argument returned as the default NaN (payload and sign dropped).
    control lgamma-nan-payload-dropped lgamma_matches_core_math src/lgamma/mod.rs 'return quieted(x);' 'return crate::nan::DEFAULT_NAN;' 'NAN BITS'
    unit_control lgamma-nan-unit-payload-dropped lgamma::tests::a_nan_argument_returns_it_quieted_in_every_mode src/lgamma/mod.rs 'return quieted(x);' 'return x;'
    control lgamma-error-narrow modes::lgamma::toward_zero_matches_core_math src/lgamma/mod.rs 'eps = h.v().abs() * 8.3e-20;' 'eps = h.v().abs() * 8.3e-23;'
    control lgamma-error-narrow-asymptotic modes::lgamma::downward_matches_core_math src/lgamma/mod.rs 'eps = fh.v().abs() * 4.5e-20;' 'eps = fh.v().abs() * 4.5e-23;'
    control lgamma-error-narrow-central modes::lgamma::upward_matches_core_math src/lgamma/mod.rs 'eps = h.v().abs() * b(0x3bfc600000000000) + b(0x3af3600000000000);' 'eps = h.v().abs() * 8.7e-23 + 1e-27;'
    unit_control lgamma-old-central-bound lgamma::tests::central_interval_dispatch src/lgamma/mod.rs 'eps = h.v().abs() * b(0x3bfc600000000000) + b(0x3af3600000000000);' 'eps = h.v().abs() * 8.7e-20 + 1e-24;'
    control lgamma-error-narrow-reflection modes::lgamma::toward_zero_matches_core_math src/lgamma/mod.rs 'eps += lh.v().abs() * 8e-22;' 'eps += lh.v().abs() * 8e-25;'
    control lgamma-reflection-sign modes::lgamma::downward_matches_core_math src/lgamma/mod.rs '(fh, fl) = (-h, -l);' '(fh, fl) = (-h, l);'
    control lgamma-accurate-final-sum-plain modes::lgamma::upward_matches_core_math src/lgamma/accurate.rs '    (fh + fl).v()' '    fh.v() + fl.v()'
    control lgamma-accurate-database-sum-plain modes::lgamma::upward_matches_core_math src/lgamma/accurate.rs 'return (f::<R>(row[1]) + row[2]).v();' 'return row[1] + row[2];'
    control lgamma-accurate-database-argument-sum-plain modes::lgamma::upward_matches_core_math src/lgamma/accurate.rs 'return database::<R>(sx0, (fh + fl).v());' 'return database::<R>(sx0, fh.v() + fl.v());'
    control lgamma-accurate-database-test-wide modes::lgamma::upward_matches_core_math src/lgamma/accurate.rs '& (!0u64 >> 12)) as u32;' '& (!0u64 >> 12));'
    control lgamma-accurate-root-low-dropped lgamma_matches_core_math src/lgamma/accurate.rs 'zl = zl + root.x0[2];' 'zl = zl;'
    control lgamma-accurate-root-scale lgamma_matches_core_math src/lgamma/accurate.rs 'scale: 8.0,' 'scale: 16.0,'
    control lgamma-accurate-reflection-floor modes::lgamma::downward_matches_core_math src/lgamma/accurate.rs 'let phi = if sx0 < -0.5 { sx - f(sx0.floor()) } else { -sx };' 'let phi = if sx0 < -0.5 { sx - f(sx0.floor()) } else { f(0.5) - sx };'
    # The rounding test of the fast paths, shared (src/modefloat.rs): the error bound dropped in each mode family.
    control lgamma-decide-nearest-eps-zero lgamma_matches_core_math src/modefloat.rs 'round_pair_scaled::<R>(fh, fl, eps)' 'round_pair_scaled::<R>(fh, fl, 0.0)'
    control lgamma-decide-directed-eps-zero modes::lgamma::downward_matches_core_math src/modefloat.rs 'rounding_decide::<R>(fh, fl, eps)' 'rounding_decide::<R>(fh, fl, 0.0)'
    control lgamma-accurate-plain-sums modes::lgamma::upward_matches_core_math src/modefloat.rs 'operator!(Add, add, |a, b| round_sum::<R>(a, b));' 'operator!(Add, add, |a, b| a + b);'
    control lgamma-accurate-plain-products modes::lgamma::downward_matches_core_math src/modefloat.rs 'operator!(Mul, mul, |a, b| round_product::<R>(a, b));' 'operator!(Mul, mul, |a, b| a * b);'
    # The exception flags: each decision made wrong in one mode must be caught by the comparison with
    # the flags the C raises.
    control lgamma-status-pole-invalid exception_status::lgamma::nearest_matches_core_math src/lgamma/status.rs 'return Status::DIVIDE_BY_ZERO;' 'return Status::INVALID;'
    control lgamma-status-two-inexact exception_status::lgamma::upward_matches_core_math src/lgamma/status.rs 'if magnitude == 0x7ff0_0000_0000_0000 || x == 1.0 || x == 2.0 {' 'if magnitude == 0x7ff0_0000_0000_0000 || x == 1.0 {'
    control lgamma-status-one-inexact exception_status::lgamma::downward_matches_core_math src/lgamma/status.rs 'if magnitude == 0x7ff0_0000_0000_0000 || x == 1.0 || x == 2.0 {' 'if magnitude == 0x7ff0_0000_0000_0000 || x == 2.0 {'
    control lgamma-status-infinity-inexact exception_status::lgamma::toward_zero_matches_core_math src/lgamma/status.rs 'if magnitude == 0x7ff0_0000_0000_0000 || x == 1.0 || x == 2.0 {' 'if x == 1.0 || x == 2.0 {'
    control lgamma-status-zero-silent exception_status::lgamma::nearest_matches_core_math src/lgamma/status.rs 'if x == x.floor() && x <= 0.0 {' 'if x == x.floor() && x < 0.0 {'
    control lgamma-status-negative-integer-silent exception_status::lgamma::upward_matches_core_math src/lgamma/status.rs 'if x == x.floor() && x <= 0.0 {' 'if x == 0.0 {'
    control lgamma-status-overflow-dropped exception_status::lgamma::downward_matches_core_math src/lgamma/status.rs 'return Status::OVERFLOW | Status::INEXACT;' 'return Status::INEXACT;'
    control lgamma-status-overflow-threshold exception_status::lgamma::toward_zero_matches_core_math src/lgamma/status.rs 'if bits >= 0x7f57_54d9_278b_51a8 && bits >> 63 == 0 {' 'if bits >= 0x7f57_54d9_278b_51aa && bits >> 63 == 0 {'
    control lgamma-status-negative-overflow exception_status::lgamma::upward_matches_core_math src/lgamma/status.rs 'if bits >= 0x7f57_54d9_278b_51a8 && bits >> 63 == 0 {' 'if bits >= 0x7f57_54d9_278b_51a8 {'
    control lgamma-status-invalid-dropped exception_status::lgamma::nearest_matches_core_math src/lgamma/status.rs 'if bits & (1 << 51) == 0 {' 'if bits & (1 << 51) == 2 {'
    control lgamma-status-wrong-result exception_status::lgamma::upward_matches_core_math src/lgamma/status.rs '(lgamma_with::<R>(x), flags(x))' '(lgamma_with::<crate::Nearest>(x), flags(x))'
    # The sign of the gamma function (crate-private: held to the C's signgam by a unit test).
    unit_control lgamma-sign-odd-integer-part lgamma::sign::tests::sign_is_the_signgam_of_the_c src/lgamma/sign.rs 'return 1 - 2 * ((fx as i64) & 1) as i32;' 'return 1 - 2 * (((fx as i64) + 1) & 1) as i32;'
    unit_control lgamma-sign-negative-zero lgamma::sign::tests::sign_is_the_signgam_of_the_c src/lgamma/sign.rs 'let negative = i32::from(t >> 63 != 0);' 'let negative = i32::from(x < 0.0);'
    # The table of flags written from IEEE 754 (tests/support/lgamma_status.txt), wrong in one row: both
    # the port's test and the C's comparison with the table must fail.
    control lgamma-status-table-port lgamma::matches_the_table_in_upward_mode tests/support/lgamma_status.txt 'minus-one                   0xbff0000000000000  Z   Z   Z   Z' 'minus-one                   0xbff0000000000000  Z   X   Z   Z' "table entries differ from IEEE 754" status_tables
    control lgamma-status-table-c exception_status::lgamma::core_math_c_raises_the_flags_of_ieee_754_on_the_table tests/support/lgamma_status.txt 'two                         0x4000000000000000  -   -   -   -' 'two                         0x4000000000000000  -   X   -   -' "table entries differ from IEEE 754"
}
