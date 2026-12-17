# The controls of atanpi, sourced by check.sh (see tests/core-math/lib.sh for `control` and
# `unit_control`): each makes atanpi wrong in one way and requires the tests to fail. The arithmetic of
# its accurate path is that of sinpi (src/sinpi/mod.rs) with the division of src/rounding/divide.rs, whose own
# controls cover it; the ones here are those that atanpi's inputs reach. The rounding decisions are those of the
# shared `decide` (src/rounding/decide.rs), whose controls are those of sin and cos.
controls_atanpi() {
    # A table constant one ulp off: the tangents and the arctangent corrections of the reduction, the
    # coefficients of the fast and accurate paths, the exceptions.
    control atanpi-a-table-ulp atanpi_matches_core_math src/atanpi/tables.rs 'b(0x3f992346247a91f0)' 'b(0x3f992346247a91f1)'
    control atanpi-a-table-correction-ulp atanpi_matches_core_math src/atanpi/tables.rs 'b(0x3c1a3ca6c727c59d)' 'b(0x3c1a3ca6c727c59e)'
    control atanpi-fast-poly-ulp atanpi_matches_core_math src/atanpi/mod.rs 'b(0xbfd555555555552b)' 'b(0xbfd5555555d5552b)'
    control atanpi-small-poly-ulp atanpi_matches_core_math src/atanpi/mod.rs 'b(0x3fc99999999998c1)' 'b(0x3fc9999999b998c1)'
    control atanpi-refine-ch-ulp atanpi_matches_core_math src/atanpi/refine.rs 'b(0x3fc999999999999a), b(0xbc6999999999bcb8)' 'b(0x3fc999999999999b), b(0xbc6999999999bcb8)'
    control atanpi-one-over-pi-low-ulp atanpi_matches_core_math src/atanpi/mod.rs 'b(0xbc76b01ec5417056)' 'b(0xbc76b01ec5417057)'
    control atanpi-exception-ulp modes::atanpi::upward_matches_core_math src/atanpi/exceptions.rs 'b(0x3fdb648e5b0804da)' 'b(0x3fdb648e5b0804db)'
    control atanpi-tiny-exception-ulp modes::atanpi::downward_matches_core_math src/atanpi/exceptions.rs 'b(0x3d905d3aa746e163)' 'b(0x3d905d3aa746e164)'
    # A fused multiply-add split into a multiplication and an addition.
    control atanpi-split-fma-refine atanpi_matches_core_math src/atanpi/refine.rs 'let ztal = fm::<R>(x, ta, -zta);' 'let ztal = x * ta - zta;'
    control atanpi-split-fma-small atanpi_matches_core_math src/atanpi/small.rs 'let corr = round_fma::<R>(sx, ONE_OVER_PIH, -h * b(0x4690000000000000));' 'let corr = sx * ONE_OVER_PIH - h * b(0x4690000000000000);'
    # The rounding decisions of the directed modes (`decide`, with each error bound of the three tests
    # narrowed to a thousandth: a result the bound does not settle is then taken as settled).
    control atanpi-decide-small-range-narrow modes::atanpi::upward_matches_core_math src/atanpi/mod.rs 'decide::<R>(h, l, x.abs() * b(0x3bb8d00000000000))' 'decide::<R>(h, l, x.abs() * b(0x3bb8d00000000000) * 0.001)'
    control atanpi-decide-table-range-narrow modes::atanpi::downward_matches_core_math src/atanpi/mod.rs 'decide::<R>(ah, al, e.abs())' 'decide::<R>(ah, al, e.abs() * 0.001)'
    control atanpi-decide-table-range-toward-zero modes::atanpi::toward_zero_matches_core_math src/atanpi/mod.rs 'decide::<R>(ah, al, e.abs())' 'decide::<R>(ah, al, e.abs() * 0.0001)'
    control atanpi-decide-small-range-toward-zero modes::atanpi::toward_zero_matches_core_math src/atanpi/mod.rs 'decide::<R>(h, l, x.abs() * b(0x3bb8d00000000000))' 'decide::<R>(h, l, x.abs() * b(0x3bb8d00000000000) * 0.0001)'
    # The accurate path in a directed mode runs the C's operations in the mode: a plain last sum, the
    # arithmetic of round-to-nearest in the mode's place, a table row chosen by a nearest sum and product.
    control atanpi-refine-plain-sum modes::atanpi::upward_matches_core_math src/atanpi/refine.rs '    round_sum::<R>(h, l)' '    h + l'
    control atanpi-refine-nearest-arithmetic modes::atanpi::downward_matches_core_math src/atanpi/refine.rs '    let (h, l) = refine_pair::<R>(x, a);' '    let (h, l) = refine_pair::<crate::rounding::Nearest>(x, a);'
    control atanpi-asympt-tie-hack modes::atanpi::nearest_matches_core_math src/atanpi/refine.rs 'if m * l > 0.0 {' 'if m * l < 0.0 {'
    control atanpi-refine-index-end modes::atanpi::nearest_matches_core_math src/atanpi/refine.rs 'let h = round_div::<R>(-1.0, x);' 'let h = round_div::<R>(1.0, x);'
    # The large and tiny ranges, where the result is a sum made by the mode.
    control atanpi-large-plain-sum modes::atanpi::upward_matches_core_math src/atanpi/mod.rs 'return round_sum::<R>(0.5f64.copysign(x), -b(0x3c70000000000000).copysign(x));' 'return 0.5f64.copysign(x) - b(0x3c70000000000000).copysign(x);'
    control atanpi-tail-nearest modes::atanpi::downward_matches_core_math src/atanpi/small.rs 'round_fma::<R>(if tail_negative { -p } else { p }, p, v)' 'v'
    unit_control atanpi-tail-sign-wrong atanpi::small::tests::tail_fma_moves_v_to_the_neighbor_the_mode_rounds_to src/atanpi/small.rs 'round_fma::<R>(if tail_negative { -p } else { p }, p, v)' 'round_fma::<R>(if tail_negative { p } else { -p }, p, v)'
    control atanpi-tail-first-sign modes::atanpi::upward_matches_core_math src/atanpi/small.rs 'return tail_fma::<R>(if negative { -c } else { c }, !negative);' 'return tail_fma::<R>(if negative { -c } else { c }, negative);'
    control atanpi-tail-generic-sign modes::atanpi::downward_matches_core_math src/atanpi/small.rs 'return tail_fma::<R>(v, negative);' 'return tail_fma::<R>(v, !negative);'
    control atanpi-pi-scaled-last-nearest modes::atanpi::downward_matches_core_math src/atanpi/small.rs 'round_fma::<R>(corr, b(0x3950000000000000), h)' 'crate::fma::fma(corr, b(0x3950000000000000), h)'
    # Not controlled: `h` of `pi_scaled` rounded to nearest instead of the mode. `corr` is computed from `h` exactly, so the
    # sum `h + corr 2^-106` is the same whatever `h` is, and no input can tell the two apart.
    # Not controlled either: the intermediate `corr` of `pi_scaled` (its two fused multiply-adds) in round-to-nearest instead of the
    # mode: it moves the sum by about 2^-53 of the tail, and no input tried is within that of a rounding boundary.
    unit_control atanpi-pi-scaled-bracket atanpi::small::tests::pi_scaled_is_bracketed_by_the_directed_modes src/atanpi/small.rs 'round_fma::<R>(corr, b(0x3950000000000000), h)' 'crate::fma::fma(corr, b(0x3950000000000000), h)'
    control atanpi-small-exception-ignored modes::atanpi::upward_matches_core_math src/atanpi/small.rs 'if bits & (!0u64 >> 1) == 0x0015cba89af1f855 {' 'if bits & (!0u64 >> 1) == 0x0015cba89af1f856 {'
    control atanpi-small-generic-worst-case modes::atanpi::nearest_matches_core_math src/atanpi/small.rs 'if bits & 0xfffffffffffff == 0x59af9a1194efe {' 'if bits & 0xfffffffffffff == 0x59af9a1194eff {'
    # The NaN rule: a NaN argument is returned quieted (src/nan.rs), an infinity is not a NaN.
    unit_control atanpi-nan-not-quieted atanpi::tests::a_nan_argument_returns_it_quieted_in_every_mode src/atanpi/mod.rs 'return quieted(x);' 'return x;'
    control atanpi-nan-not-quieted-oracle modes::atanpi::upward_matches_core_math src/atanpi/mod.rs 'return quieted(x);' 'return x;'
    # The exact results: +-1/4, the infinities, the zeros.
    control atanpi-one-wrong modes::atanpi::nearest_matches_core_math src/atanpi/mod.rs 'return b(0x3fd0000000000000).copysign(x);' 'return b(0x3fd0000000000001).copysign(x);'
    control atanpi-infinity-wrong modes::atanpi::upward_matches_core_math src/atanpi/mod.rs 'return 0.5f64.copysign(x);' 'return 0.5f64;'
    control atanpi-zero-sign modes::atanpi::downward_matches_core_math src/atanpi/small.rs '        return x;' '        return 0.0;'
    # The exception flags of atanpi (src/atanpi/status.rs): invalid dropped, the exact results taken as
    # inexact, the underflow condition dropped and its one extra argument, a result that is not atanpi_with's.
    control atanpi-status-invalid-dropped exception_status::atanpi::nearest_matches_core_math src/atanpi/status.rs 'if ix & (1 << 51) == 0 {' 'if ix & (1 << 51) == 2 {'
    control atanpi-status-zero-inexact exception_status::atanpi::nearest_matches_core_math src/atanpi/status.rs 'if aix == 0 || aix == 0x7ff0_0000_0000_0000 || aix == 0x3ff0_0000_0000_0000 {' 'if aix == 0x7ff0_0000_0000_0000 || aix == 0x3ff0_0000_0000_0000 {'
    control atanpi-status-infinity-inexact exception_status::atanpi::upward_matches_core_math src/atanpi/status.rs 'if aix == 0 || aix == 0x7ff0_0000_0000_0000 || aix == 0x3ff0_0000_0000_0000 {' 'if aix == 0 || aix == 0x3ff0_0000_0000_0000 {'
    control atanpi-status-one-inexact exception_status::atanpi::downward_matches_core_math src/atanpi/status.rs 'if aix == 0 || aix == 0x7ff0_0000_0000_0000 || aix == 0x3ff0_0000_0000_0000 {' 'if aix == 0 || aix == 0x7ff0_0000_0000_0000 {'
    control atanpi-status-underflow-dropped exception_status::atanpi::nearest_matches_core_math src/atanpi/status.rs 'if magnitude < 0x0010_0000_0000_0000' 'if false && magnitude < 0x0010_0000_0000_0000'
    control atanpi-status-pi-edge exception_status::atanpi::upward_matches_core_math src/atanpi/status.rs '|| (magnitude == 0x0010_0000_0000_0000 && aix == 0x0029_21fb_5444_2d17)' '|| (magnitude == 0x0010_0000_0000_0000 && aix == 0x0029_21fb_5444_2d18)'
    control atanpi-status-wrong-result exception_status::atanpi::upward_matches_core_math src/atanpi/status.rs 'let result = atanpi_with::<R>(x);' 'let result = atanpi_with::<crate::Nearest>(x);'
    # The table of flags written from IEEE 754 (tests/support/atanpi_status.txt), wrong in one row: the
    # port's test and the C's.
    control atanpi-status-table-port atanpi::matches_the_table_in_upward_mode tests/support/atanpi_status.txt 'two                  0x4000000000000000  X   X   X   X' 'two                  0x4000000000000000  X   -   X   X' "table entries differ from IEEE 754" status_tables
    control atanpi-status-table-c exception_status::atanpi::core_math_c_raises_the_flags_of_ieee_754_on_the_table tests/support/atanpi_status.txt 'signaling-nan        0x7ff4000000000000  I   I   I   I' 'signaling-nan        0x7ff4000000000000  I   I   -   I' "table entries differ from IEEE 754"
}
