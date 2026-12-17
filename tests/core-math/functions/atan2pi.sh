# The controls of atan2pi, sourced by check.sh (see tests/core-math/lib.sh for `control` and
# `unit_control`): each makes atan2pi wrong in one way and requires the tests to fail. The rounding test
# is the shared `decide` (src/rounding/decide.rs), whose own controls (sin's and cos's) cover it.
controls_atan2pi() {
    # A table constant changed: the rows of the fast path, their centers and error bounds, the rational
    # approximation of the accurate path (numerator and denominator), 1/pi in 192 bits.
    control atan2pi-pfast-table atan2pi_matches_core_math src/atan2pi/tables_pfast_1.rs 'b(0xbf97f9416c3bb28a)' 'b(0xbf97a9416c3bb28a)'
    control atan2pi-xfast-table atan2pi_matches_core_math src/atan2pi/tables.rs 'b(0x3fb2000000000000)' 'b(0x3fb2000000000001)'
    control atan2pi-err-fast-table modes::atan2pi::upward_matches_core_math src/atan2pi/tables.rs 'b(0x3beae00000000000)' 'b(0x0000000000000000)'
    control atan2pi-p-table atan2pi_matches_core_math src/atan2pi/refine_tables.rs '0xa556ac9eee25e867' '0xa556ac9eee25e868'
    control atan2pi-one-over-pi atan2pi_matches_core_math src/atan2pi/tint.rs '0xfc2757d1f534ddc0' '0xfc27000000000000'
    control atan2pi-one-over-pi-fast atan2pi_matches_core_math src/atan2pi/mod.rs 'b(0xbc76b01ec5417056)' 'b(0xbcb6b01ec5417056)'
    control atan2pi-p9 atan2pi_matches_core_math src/atan2pi/mod.rs 'b(0x3fbc6e5d41706f0d)' 'b(0x3fbd6e5d41706f0d)'
    control atan2pi-split-fma-fast-div atan2pi_matches_core_math src/atan2pi/mod.rs 'let eh = fma(ah, -h, bh);' 'let eh = bh - ah * h;'
    # The rounding decisions of the directed modes in the fast path (`decide`, its error bound narrowed) and
    # the accurate path's conversion (the C's operations in the mode: the fused multiply-add, the last
    # product that rounds a subnormal result, the product of a result below the least subnormal, the sum
    # that overflows).
    control atan2pi-decide-narrow modes::atan2pi::upward_matches_core_math src/atan2pi/mod.rs 'decide::<R>(h, l, (h * err).abs())' 'decide::<R>(h, l, (h * err).abs() * 0.001)'
    control atan2pi-decide-narrow-downward modes::atan2pi::downward_matches_core_math src/atan2pi/mod.rs 'decide::<R>(h, l, (h * err).abs())' 'decide::<R>(h, l, (h * err).abs() * 0.0001)'
    control atan2pi-decide-narrow-toward-zero modes::atan2pi::toward_zero_matches_core_math src/atan2pi/mod.rs 'decide::<R>(h, l, (h * err).abs())' 'decide::<R>(h, l, (h * err).abs() * 0.0001)'
    control atan2pi-tod-product-upward modes::atan2pi::upward_matches_core_math src/atan2pi/tint.rs 'let r = round_product::<R>(h, ldexp_one(i64::from(ex - 1)));' 'let r = h * ldexp_one(i64::from(ex - 1));'
    control atan2pi-tod-product-downward modes::atan2pi::downward_matches_core_math src/atan2pi/tint.rs 'let r = round_product::<R>(h, ldexp_one(i64::from(ex - 1)));' 'let r = h * ldexp_one(i64::from(ex - 1));'
    control atan2pi-tod-product-toward-zero modes::atan2pi::toward_zero_matches_core_math src/atan2pi/tint.rs 'let r = round_product::<R>(h, ldexp_one(i64::from(ex - 1)));' 'let r = h * ldexp_one(i64::from(ex - 1));'
    unit_control atan2pi-tod-product-plain atan2pi::tint::tests::tint_tod_rounds_in_the_mode src/atan2pi/tint.rs 'let r = round_product::<R>(h, ldexp_one(i64::from(ex - 1)));' 'let r = h * ldexp_one(i64::from(ex - 1));'
    control atan2pi-tiny-product-upward modes::atan2pi::upward_matches_core_math src/atan2pi/tint.rs 'round_product::<R>(least, if three_quarters { 0.75 } else { 0.5 })' 'least * if three_quarters { 0.75 } else { 0.5 }'
    control atan2pi-tiny-product-downward modes::atan2pi::downward_matches_core_math src/atan2pi/tint.rs 'round_product::<R>(least, if three_quarters { 0.75 } else { 0.5 })' 'least * if three_quarters { 0.75 } else { 0.5 }'
    control atan2pi-tiny-three-quarters modes::atan2pi::nearest_matches_core_math src/atan2pi/tint.rs 'round_product::<R>(least, if three_quarters { 0.75 } else { 0.5 })' 'round_product::<R>(least, if three_quarters { 0.5 } else { 0.75 })'
    # Not controlled: the overflow of `tint_tod` (`m + m`, in the mode): no result of atan2pi is above 1, so it is never reached.
    control atan2pi-tod-fma-plain modes::atan2pi::upward_matches_core_math src/atan2pi/tint.rs 'round_fma::<R>(l, s, s * h)' 'crate::fma::fma(l, s, s * h)'
    # The accurate path: the shortcuts for huge and tiny quotients, the quadrants, the inversion scale.
    control atan2pi-big-quotient modes::atan2pi::downward_matches_core_math src/atan2pi/refine.rs 'round_sum::<R>(half, -b(0x3c80000000000000))' 'half - b(0x3c80000000000000)'
    control atan2pi-big-quotient-negative-x modes::atan2pi::downward_matches_core_math src/atan2pi/refine.rs 'round_sum::<R>(-half, -b(0x3c90000000000000))' '-half - b(0x3c90000000000000)'
    control atan2pi-small-quotient modes::atan2pi::downward_matches_core_math src/atan2pi/refine.rs 'round_sum::<R>(1.0, -b(0x3c90000000000000))' '1.0 - b(0x3c90000000000000)'
    control atan2pi-inv-scale atan2pi_matches_core_math src/atan2pi/tint.rs 'const LSCALE: [i64; 2] = [-2, 53];' 'const LSCALE: [i64; 2] = [-1, 53];'
    # The fast path: the exact quadrant points, the restoring of the sign, the folding by quadrant.
    control atan2pi-exact-quadrant modes::atan2pi::nearest_matches_core_math src/atan2pi/mod.rs 'if x > 0.0 { 0.25 } else { -0.75 }' 'if x > 0.0 { 0.25 } else { 0.75 }'
    control atan2pi-fold-inv modes::atan2pi::nearest_matches_core_math src/atan2pi/mod.rs '(h, l) = dd_sum1(if !negz { 0.5 } else { -0.5 }, -h, -l);' '(h, l) = dd_sum1(if !negz { 0.5 } else { 0.5 }, -h, -l);'
    control atan2pi-fold-negx modes::atan2pi::nearest_matches_core_math src/atan2pi/mod.rs '(h, l) = dd_sum1(if !negz { -1.0 } else { 1.0 }, h, l);' '(h, l) = dd_sum1(if !negz { -1.0 } else { -1.0 }, h, l);'
    # The NaN rule for two arguments.
    unit_control atan2pi-nan-first-only atan2pi::tests::the_nan_rule src/atan2pi/mod.rs 'return Ok(quieted_of_two(y, x));' 'return Ok(quieted_of_two(y, y));'
    unit_control atan2pi-nan-not-quieted atan2pi::tests::the_nan_rule src/atan2pi/mod.rs 'return Ok(quieted_of_two(y, x));' 'return Ok(y + x);'
    control atan2pi-nan-order-oracle modes::atan2pi::nearest_matches_core_math src/atan2pi/mod.rs 'return Ok(quieted_of_two(y, x));' 'return Ok(quieted_of_two(x, y));'
    # The special cases.
    control atan2pi-zero-zero modes::atan2pi::nearest_matches_core_math src/atan2pi/mod.rs 'if ay == 0 && ax == 0 {' 'if false && ay == 0 && ax == 0 {'
    control atan2pi-inf-inf modes::atan2pi::upward_matches_core_math src/atan2pi/mod.rs 'return Ok(if y > 0.0 { 0.75 } else { -0.75 });' 'return Ok(if y > 0.0 { 0.75 } else { 0.75 });'
    control atan2pi-inf-x modes::atan2pi::downward_matches_core_math src/atan2pi/mod.rs 'return Ok(if uy >> 63 != 0 { -1.0 } else { 1.0 });' 'return Ok(1.0);'
    # The exception flags of atan2pi (src/atan2pi/status.rs).
    control atan2pi-status-invalid-dropped exception_status::atan2pi::nearest_matches_core_math src/atan2pi/status.rs 'return if signaling(iy, ay) || signaling(ix, ax) {' 'return if signaling(iy, ay) {'
    control atan2pi-status-zero-inexact exception_status::atan2pi::upward_matches_core_math src/atan2pi/status.rs 'if ay == EXPONENT || ax == EXPONENT || ay == 0 || ax == 0 || ay == ax {' 'if ay == EXPONENT || ax == EXPONENT || ay == 0 || ay == ax {'
    control atan2pi-status-equal-inexact exception_status::atan2pi::downward_matches_core_math src/atan2pi/status.rs 'if ay == EXPONENT || ax == EXPONENT || ay == 0 || ax == 0 || ay == ax {' 'if ay == EXPONENT || ax == EXPONENT || ay == 0 || ax == 0 {'
    control atan2pi-status-underflow-dropped exception_status::atan2pi::nearest_matches_core_math src/atan2pi/status.rs 'if result.to_bits() & (!0u64 >> 1) < 0x0010_0000_0000_0000 {' 'if false {'
    control atan2pi-status-wrong-result exception_status::atan2pi::upward_matches_core_math src/atan2pi/status.rs 'let result = atan2pi_in::<R>(y, x).map_err(RoundingUnproven::new)?;' 'let result = atan2pi_in::<crate::Nearest>(y, x).map_err(RoundingUnproven::new)?;'
    # The table of flags written from IEEE 754 (tests/support/atan2pi_status.txt), wrong in one row: the port's
    # test and the C's.
    control atan2pi-status-table-port atan2pi::matches_the_table_in_upward_mode tests/support/atan2pi_status.txt 'one-two                   0x3ff0000000000000  0x4000000000000000  X   X   X   X' 'one-two                   0x3ff0000000000000  0x4000000000000000  X   -   X   X' "table entries differ from IEEE 754" status_tables
    control atan2pi-status-table-c exception_status::atan2pi::core_math_c_raises_the_flags_of_ieee_754_on_the_table tests/support/atan2pi_status.txt 'snan-one                  0x7ff4000000000000  0x3ff0000000000000  I   I   I   I' 'snan-one                  0x7ff4000000000000  0x3ff0000000000000  I   I   -   I' "table entries differ from IEEE 754"
    unit_control atan2pi-tint-tod-give-up atan2pi::tint::tests::tint_tod_gives_up_where_the_rounding_cannot_be_established src/atan2pi/tint.rs 'let undecided = (mm == 0 || !mm == 0)' 'let undecided = false && (mm == 0 || !mm == 0)'
}
