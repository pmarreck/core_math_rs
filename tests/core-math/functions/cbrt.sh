# The controls of cbrt, sourced by check.sh (see tests/core-math/lib.sh for `control` and
# `unit_control`): each makes cbrt wrong in one way and requires the tests to fail.
controls_cbrt() {
    # A table constant wrong: 2^(1/3) and the polynomial's coefficient (the first approximation) by
    # enough that the Newton steps of the C no longer reach the correct rounding (a single ulp of
    # them is corrected, so a control of one ulp would pass), 1/3 as the multiplier of the correction,
    # the nearest-mode offset, and a value of the list of hard cases of the directed modes.
    control cbrt-escale-wrong cbrt_matches_core_math src/cbrt/mod.rs 'b(0x3ff428a2f98d728b)' 'b(0x3ff428a2f98e728b)'
    control cbrt-polynomial-wrong cbrt_matches_core_math src/cbrt/mod.rs 'b(0x3fe2c9a3e94d1da5)' 'b(0x3fe3c9a3e94d1da5)'
    control cbrt-correction-factor-wrong cbrt_matches_core_math src/cbrt/mod.rs 'const U0: f64 = b(0x3fd5555555555555);' 'const U0: f64 = b(0x3fd5555555555655);'
    control cbrt-offset-wrong modes::cbrt::nearest_matches_core_math src/cbrt/mod.rs 'b(0x3ca0000000000000),' 'b(0x3c90000000000000),'
    control cbrt-hard-case-ulp modes::cbrt::upward_matches_core_math src/cbrt/mod.rs 'b(0x3ff1236160ba9b93)' 'b(0x3ff1236160ba9b94)'
    control cbrt-split-fma cbrt_matches_core_math src/cbrt/mod.rs 'let mut y2l = fma(y, y, -y2);' 'let mut y2l = y * y - y2;'
    # The rounding modes of cbrt: each decision made wrong in one directed mode must be caught by
    # cbrt_with in that mode against the C run under fesetround.
    # The exact sum (round_sum, outside the biased sum's fast path) made plain, its step on the wrong
    # side upward and downward, toward zero for a positive sum, and its error of the wrong sign.
    control cbrt-sum-plain-in-directed-mode modes::cbrt::upward_matches_core_math src/rounding.rs 'directed::<R>(s, e)' 's'
    control cbrt-sum-upward-direction modes::cbrt::upward_matches_core_math src/rounding.rs 'RoundingMode::Upward => e > 0.0,' 'RoundingMode::Upward => e < 0.0,'
    control cbrt-sum-downward-direction modes::cbrt::downward_matches_core_math src/rounding.rs 'RoundingMode::Downward => e < 0.0,' 'RoundingMode::Downward => e > 0.0,'
    control cbrt-sum-toward-zero-side modes::cbrt::toward_zero_matches_core_math src/rounding.rs 'RoundingMode::TowardZero => (s > 0.0) & (e < 0.0),' 'RoundingMode::TowardZero => (s > 0.0) & (e > 0.0),'
    control cbrt-sum-error-wrong-sign modes::cbrt::downward_matches_core_math src/rounding.rs 'let e = small - (s - big);' 'let e = (s - big) - small;'
    # The biased sum of the first iteration (fast_sum) made plain, and its bias toward zero on the
    # wrong side. Its conditions (the margins of |y|, the bound on |dy|) and the redo where the C's
    # test fires have no control here: the oracle's inputs pass without each of them (checked
    # 2026-12-09: no argument of cbrt meets the pairs (y, dy) where they matter), so the lemma's
    # controls show that each is needed (tests/proofs/controls.nix).
    control cbrt-biased-sum-plain modes::cbrt::upward_matches_core_math src/cbrt/mod.rs 'round_sum_biased::<R>(y, -dy, b(0x3c9f_ffff_ffff_ffff))' 'y - dy'
    control cbrt-biased-toward-zero-side modes::cbrt::toward_zero_matches_core_math src/rounding/biased_sum.rs 'RoundingMode::TowardZero => -below_half_gap.copysign(a),' 'RoundingMode::TowardZero => below_half_gap.copysign(a),'
    control cbrt-mode-index-swapped modes::cbrt::downward_matches_core_math src/cbrt/mod.rs 'RoundingMode::Downward => 1,' 'RoundingMode::Downward => 2,'
    control cbrt-exact-case-not-rounded modes::cbrt::downward_matches_core_math src/cbrt/mod.rs 'cvt3 = cvt3.wrapping_add(1 << 15) & 0xffff_ffff_ffff_0000;' 'cvt3 &= 0xffff_ffff_ffff_0000;'
    control cbrt-hard-case-direction modes::cbrt::upward_matches_core_math src/cbrt/mod.rs 'if rm as u64 + sign == 2 {' 'if rm as u64 + sign == 3 {'
    control cbrt-hard-case-nearest-value cbrt_matches_core_math src/cbrt/mod.rs 'b(0x3ff79d15d0e8d59c).copysign(zz)' 'b(0x3ff79d15d0e8d59d).copysign(zz)'
    control cbrt-negative-scale-sign cbrt_matches_core_math src/cbrt/mod.rs 'let isc = ESCALE[it].to_bits() | (sign << 63);' 'let isc = ESCALE[it].to_bits();'
    # The exception flags: each decision made wrong in one mode must be caught by the comparison with
    # the flags the C raises: a perfect cube taken as inexact, a cube root that is not exact taken as
    # exact (the odd significand's size), the subnormal significand, invalid dropped for a signaling NaN, and a result that is not cbrt_with's.
    control cbrt-status-cube-inexact exception_status::cbrt::nearest_matches_core_math src/cbrt/status.rs '|| is_cube(x, result) {' '{'
    control cbrt-status-significand-size exception_status::cbrt::downward_matches_core_math src/cbrt/status.rs 'odd_root < 1 << 18 &&' 'odd_root < 1 << 17 &&'
    control cbrt-status-subnormal-significand exception_status::cbrt::toward_zero_matches_core_math src/cbrt/status.rs 'let significand = if bits >> 52 & 0x7ff == 0 {' 'let significand = if false {'
    control cbrt-status-invalid-dropped exception_status::cbrt::nearest_matches_core_math src/cbrt/status.rs 'if bits & (1 << 51) == 0 {' 'if bits & (1 << 51) == 2 {'
    control cbrt-status-wrong-result exception_status::cbrt::downward_matches_core_math src/cbrt/status.rs 'let result = cbrt_with::<R>(x);' 'let result = cbrt_with::<crate::Nearest>(x);'
    # The table of flags written from IEEE 754 (tests/support/cbrt_status.txt), wrong in one row: both
    # the port's test and the C's comparison with the table must fail.
    control cbrt-status-table-port cbrt::matches_the_table_in_upward_mode tests/support/cbrt_status.txt 'eight                0x4020000000000000  -   -   -   -' 'eight                0x4020000000000000  -   X   -   -' "table entries differ from IEEE 754" status_tables
    control cbrt-status-table-c exception_status::cbrt::core_math_c_raises_the_flags_of_ieee_754_on_the_table tests/support/cbrt_status.txt 'subnormal-cube       0x00000000000006c0  -   -   -   -' 'subnormal-cube       0x00000000000006c0  -   -   X   -' "table entries differ from IEEE 754"
    # The C's computation in the mode, operation by operation (src/cbrt/exact.rs, which the fast path hands over to
    # when its first test asks for the second iteration): each control makes one operation round to nearest, and the
    # digests of the C's y1, dy and result under fesetround must differ in some directed mode.
    unit_control cbrt-exact-div cbrt::exact::tests::the_digest_of_the_second_iteration_in_every_mode_is_the_c_s src/cbrt/exact.rs 'let r = round_div::<R>(1.0, d.z);' 'let r = round_div::<crate::rounding::Nearest>(1.0, d.z);'
    unit_control cbrt-exact-z2 cbrt::exact::tests::the_digest_of_the_c_s_computation_in_every_mode_is_the_c_s src/cbrt/exact.rs 'let z2 = mul::<R>(d.z, d.z);' 'let z2 = mul::<crate::rounding::Nearest>(d.z, d.z);'
    unit_control cbrt-exact-c0 cbrt::exact::tests::the_digest_of_the_c_s_computation_in_every_mode_is_the_c_s src/cbrt/exact.rs 'let c0 = add::<R>(d.c[0], mul::<R>(d.z, d.c[1]));' 'let c0 = add::<crate::rounding::Nearest>(d.c[0], mul::<R>(d.z, d.c[1]));'
    unit_control cbrt-exact-c2 cbrt::exact::tests::the_digest_of_the_c_s_computation_in_every_mode_is_the_c_s src/cbrt/exact.rs 'let c2 = add::<R>(d.c[2], mul::<R>(d.z, d.c[3]));' 'let c2 = add::<crate::rounding::Nearest>(d.c[2], mul::<R>(d.z, d.c[3]));'
    unit_control cbrt-exact-y-poly cbrt::exact::tests::the_digest_of_the_c_s_computation_in_every_mode_is_the_c_s src/cbrt/exact.rs 'let mut y = add::<R>(c0, mul::<R>(z2, c2));' 'let mut y = add::<crate::rounding::Nearest>(c0, mul::<R>(z2, c2));'
    unit_control cbrt-exact-y-square cbrt::exact::tests::the_digest_of_the_c_s_computation_in_every_mode_is_the_c_s src/cbrt/exact.rs 'let mut y2 = mul::<R>(y, y);' 'let mut y2 = mul::<crate::rounding::Nearest>(y, y);'
    unit_control cbrt-exact-y-correction cbrt::exact::tests::the_digest_of_the_c_s_computation_in_every_mode_is_the_c_s src/cbrt/exact.rs 'y = sub::<R>(y, mul::<R>(mul::<R>(h, y), sub::<R>(U0, mul::<R>(U1, h))));' 'y = sub::<crate::rounding::Nearest>(y, mul::<R>(mul::<R>(h, y), sub::<R>(U0, mul::<R>(U1, h))));'
    unit_control cbrt-exact-y-scale cbrt::exact::tests::the_digest_of_the_c_s_computation_in_every_mode_is_the_c_s src/cbrt/exact.rs 'y = mul::<R>(y, d.scale);' 'y = mul::<crate::rounding::Nearest>(y, d.scale);'
    unit_control cbrt-exact-y3 cbrt::exact::tests::the_digest_of_the_c_s_computation_in_every_mode_is_the_c_s src/cbrt/exact.rs 'let mut y3 = mul::<R>(y2, y);' 'let mut y3 = mul::<crate::rounding::Nearest>(y2, y);'
    unit_control cbrt-exact-y3l cbrt::exact::tests::the_digest_of_the_c_s_computation_in_every_mode_is_the_c_s src/cbrt/exact.rs 'let mut y3l = add::<R>(round_fma::<R>(y, y2, -y3), mul::<R>(y, y2l));' 'let mut y3l = add::<crate::rounding::Nearest>(round_fma::<R>(y, y2, -y3), mul::<R>(y, y2l));'
    unit_control cbrt-exact-dy cbrt::exact::tests::the_digest_of_the_c_s_computation_in_every_mode_is_the_c_s src/cbrt/exact.rs 'let mut dy = mul::<R>(h, mul::<R>(y, U0));' 'let mut dy = mul::<crate::rounding::Nearest>(h, mul::<R>(y, U0));'
    unit_control cbrt-exact-y1 cbrt::exact::tests::the_digest_of_the_second_iteration_in_every_mode_is_the_c_s src/cbrt/exact.rs 'let mut y1 = sub::<R>(y, dy);' 'let mut y1 = sub::<crate::rounding::Nearest>(y, dy);'
    unit_control cbrt-exact-dy-residual cbrt::exact::tests::the_digest_of_the_c_s_computation_in_every_mode_is_the_c_s src/cbrt/exact.rs 'dy = sub::<R>(sub::<R>(y, y1), dy);' 'dy = sub::<crate::rounding::Nearest>(sub::<R>(y, y1), dy);'
    unit_control cbrt-exact-second-y2 cbrt::exact::tests::the_digest_of_the_second_iteration_in_every_mode_is_the_c_s src/cbrt/exact.rs 'y2 = mul::<R>(y1, y1);' 'y2 = mul::<crate::rounding::Nearest>(y1, y1);'
    unit_control cbrt-exact-second-y3 cbrt::exact::tests::the_digest_of_the_second_iteration_in_every_mode_is_the_c_s src/cbrt/exact.rs 'y3 = mul::<R>(y2, y1);' 'y3 = mul::<crate::rounding::Nearest>(y2, y1);'
    unit_control cbrt-exact-second-y3l cbrt::exact::tests::the_digest_of_the_second_iteration_in_every_mode_is_the_c_s src/cbrt/exact.rs 'y3l = add::<R>(round_fma::<R>(y1, y2, -y3), mul::<R>(y1, y2l));' 'y3l = add::<crate::rounding::Nearest>(round_fma::<R>(y1, y2, -y3), mul::<R>(y1, y2l));'
    unit_control cbrt-exact-second-dy cbrt::exact::tests::the_digest_of_the_second_iteration_in_every_mode_is_the_c_s src/cbrt/exact.rs 'dy = mul::<R>(h, mul::<R>(y1, U0));' 'dy = mul::<crate::rounding::Nearest>(h, mul::<R>(y1, U0));'
    unit_control cbrt-exact-second-y cbrt::exact::tests::the_digest_of_the_second_iteration_in_every_mode_is_the_c_s src/cbrt/exact.rs 'y = sub::<R>(y1, dy);' 'y = sub::<crate::rounding::Nearest>(y1, dy);'
    unit_control cbrt-exact-h-first-product cbrt::exact::tests::the_digest_of_the_c_s_computation_in_every_mode_is_the_c_s src/cbrt/exact.rs 'sub::<R>(mul::<R>(y2, mul::<R>(y, r)), 1.0)' 'sub::<R>(mul::<crate::rounding::Nearest>(y2, mul::<R>(y, r)), 1.0)'
    unit_control cbrt-exact-h-first-inner cbrt::exact::tests::the_digest_of_the_c_s_computation_in_every_mode_is_the_c_s src/cbrt/exact.rs 'mul::<R>(y2, mul::<R>(y, r))' 'mul::<R>(y2, mul::<crate::rounding::Nearest>(y, r))'
    # No input shows the mode of these, which the C's arithmetic makes exact or leaves invisible: `r * rsc` (a power
    # of two), the subtraction of 1 from `y2 * (y * r)` (Sterbenz), the residual `(y1 - y) - dy` of the second iteration (exact), the comparison of `ady` with 2^-52 + off (a
    # threshold 2^-23 above the rounding error of the difference) and the perfect-cube test's residual.
}
