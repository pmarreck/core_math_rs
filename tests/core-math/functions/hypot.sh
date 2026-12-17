# The controls of hypot, sourced by check.sh (see tests/core-math/lib.sh for `control` and
# `unit_control`): each makes hypot wrong in one way and requires the tests to fail. hypot has no
# table of constants; its constants are the C's thresholds, which the controls below move.
controls_hypot() {
    # The two fused multiply-adds of the fast path (the errors of the squares, and of the root), split.
    control hypot-split-fma-square modes::hypot::nearest_matches_core_math src/hypot/mod.rs 'let dx2 = fma(x, x, -x2);' 'let dx2 = x * x - x2;'
    control hypot-split-fma-root hypot_matches_core_math src/hypot/mod.rs 'let dz = dr2 - fma(th, th, -r2);' 'let dz = dr2 - (th * th - r2);'
    # The harness pointed at a function that is not the port.
    control hypot-wrong-function hypot_matches_core_math tests/oracle/cases/round2.rs 'port: Port::Two(hypot),' 'port: Port::Two(libm::hypot),'
    # The two-argument path of the harness: the arguments swapped changes nothing (hypot is symmetric),
    # so the control makes the second argument the first one's copy instead.
    control hypot-second-argument-dropped hypot_matches_core_math tests/oracle/cases/round2.rs 'port: Port::Two(hypot),' 'port: Port::Two(|x, _| hypot(x, 0.0)),'
    # The rounding modes of hypot: each mode-dependent operation of the C, made wrong in one
    # directed mode, must be caught by hypot_with in that mode against the C run under fesetround.
    # The rounding of the fast path's sum in the mode (the pair test of `round_pair_scaled`, which gives the
    # result the mode's rounding of th + tl), taken to nearest.
    # Not controlled: the margin of that test (2^-99 th, the C's own bound being 2^-100 for th below 2) made
    # smaller. A margin the helper refuses (below 4 units in the last place of its inputs) sends every result to the
    # C's own test, which gives the same results; between that and 2^-99 th only a result within the margin of a
    # double but not on it could differ, and no input of the oracle is one. The margin is a bound of CORE-MATH's
    # analysis (round-to-nearest arithmetic), not something a test can see.
    control hypot-upward-pair modes::hypot::upward_matches_core_math src/hypot/mod.rs 'round_pair_scaled::<R>(th, tl,' 'round_pair_scaled::<Nearest>(th, tl,'
    control hypot-downward-pair modes::hypot::downward_matches_core_math src/hypot/mod.rs 'round_pair_scaled::<R>(th, tl,' 'round_pair_scaled::<Nearest>(th, tl,'
    # The far branch (a second argument below 2^-27 of the first: the sum is the first or, upward, the one after it).
    control hypot-far-upward modes::hypot::upward_matches_core_math src/hypot/mod.rs 'RoundingMode::Upward => next_up(u),' 'RoundingMode::Upward => u,'
    # Not controlled: the C's own test, where the fast test declines (in a directed mode): its fasttwosum rounded to
    # nearest, and its range test moved. Where that test passes the result is the sum rounded in the mode, and where it
    # does not the exact path rounds correctly, so the two agree on every input at which the C is correct, and a
    # mutant of the test changes no result a test can reach. The test is there to be the C's own, where the C's
    # decision matters (a result the C rounds wrongly would be MPFR's to adjudicate).
    # The NaN rule (src/nan.rs): a NaN argument returns itself, quieted, a signaling NaN before a quiet one, else the first
    # (only the comparison of NaN bits sees it); two infinities give +inf and an infinity beside a quiet NaN too.
    control hypot-nan-payload-dropped hypot_matches_core_math src/hypot/mod.rs 'quieted_of_two(x, y)' 'crate::nan::DEFAULT_NAN' 'NAN BITS'
    control hypot-nan-order modes::hypot::toward_zero_matches_core_math src/hypot/mod.rs 'quieted_of_two(x, y)' 'quieted_of_two(y, x)' 'NAN BITS'
    control hypot-infinity-beside-quiet-nan hypot_matches_core_math src/hypot/mod.rs 'return if wx == wm { x * x } else { y * y };' 'return crate::nan::DEFAULT_NAN;'
    # The overflow, giving infinity in every mode (the largest finite double downward).
    control hypot-overflow-downward-infinity modes::hypot::downward_matches_core_math src/hypot/mod.rs 'return overflow::<R>(false);' 'return f64::INFINITY;'
    # The exact path, rounded to nearest in every mode, and its candidate one too high or too low.
    control hypot-hard-upward-candidate modes::hypot::upward_matches_core_math src/hypot/accurate.rs '            RoundingMode::Upward => {}' '            RoundingMode::Upward => rm += 1,'
    control hypot-hard-downward-candidate modes::hypot::downward_matches_core_math src/hypot/accurate.rs 'rm -= 1u64 << u32::from(rm > 1 << 53);' 'rm -= 0;'
    # The exact path against exact integer arithmetic (unit tests; the oracle's hard cases rarely reach a
    # root just under a power of two, where the candidates of a directed mode have 54 bits).
    unit_control hypot-hard-binade-step hypot::accurate::tests::the_exact_path_is_exact_downward src/hypot/accurate.rs 'rm -= 1u64 << u32::from(rm > 1 << 53);' 'rm -= 2;'
    unit_control hypot-hard-nearest-correction hypot::accurate::tests::the_exact_path_is_exact_to_nearest src/hypot/accurate.rs 'rm = rm.wrapping_add((d >> 63) as u64);' 'rm = rm.wrapping_add(0);'
    unit_control hypot-hard-upward hypot::accurate::tests::the_exact_path_is_exact_upward src/hypot/accurate.rs '            RoundingMode::Upward => {}' '            RoundingMode::Upward => rm += 2,'
    # The two subnormal arguments' path: the upward increment, and the exactness decision.
    control hypot-subnormal-upward modes::hypot::upward_matches_core_math src/hypot/accurate.rs '                rm += 1;' '                rm += 0;'
    control hypot-subnormal-midpoint hypot_matches_core_math src/hypot/accurate.rs '    let rb = (tm & 1) as u64; // round bit for rm' '    let rb = 0u64; // round bit for rm'
    # The exception flags (src/hypot/mod.rs and hard.rs): each decision made wrong in one mode must be
    # caught by the comparison with the flags the C raises under fesetround of that mode. Invalid for the
    # second argument dropped, overflow of the far branch (upward) and of the result (downward), the
    # underflow of two subnormals dropped, the tininess after rounding (the largest subnormal rounded
    # up to 2^-1022, in nearest), and the exactness of the Pythagorean pairs.
    control hypot-status-invalid-second exception_status::hypot::nearest_matches_core_math src/hypot/mod.rs 'if F::ON && (is_signaling(xi) || is_signaling(yi)) {' 'if F::ON && is_signaling(xi) {'
    control hypot-status-far-overflow exception_status::hypot::upward_matches_core_math src/hypot/mod.rs '            if r.is_infinite() {' '            if false {'
    control hypot-status-overflow-dropped exception_status::hypot::downward_matches_core_math src/hypot/mod.rs '            flags.raise(Status::OVERFLOW | Status::INEXACT);' '            flags.raise(Status::INEXACT);'
    control hypot-status-underflow-dropped exception_status::hypot::nearest_matches_core_math src/hypot/accurate.rs '        if underflow && F::ON {' '        if false {'
    control hypot-status-tiny-after-rounding exception_status::hypot::nearest_matches_core_math src/hypot/accurate.rs '                if rm >> 52 != 0 && rb2 {' '                if rm >> 52 != 0 {'
    control hypot-status-inexact-always exception_status::hypot::downward_matches_core_math src/hypot/accurate.rs 'if F::ON && d != 0 {' 'if F::ON {'
    control hypot-status-wrong-result exception_status::hypot::upward_matches_core_math src/hypot/status.rs '    let result = hypot_in::<R, Status>(x, y, &mut flags);' '    let result = hypot_in::<Nearest, ()>(x, y, &mut ());'
    # The table of flags written from IEEE 754 (tests/support/hypot_status.txt), wrong in one row: both
    # the port's test and the C's comparison with the table must fail.
    control hypot-status-table-port hypot::matches_the_table_in_upward_mode tests/support/hypot_status.txt 'max-one                0x7fefffffffffffff  0x3ff0000000000000  X   OX  X   X' 'max-one                0x7fefffffffffffff  0x3ff0000000000000  X   X   X   X' "table entries differ from IEEE 754" status_tables
    control hypot-status-table-c exception_status::hypot::core_math_c_raises_the_flags_of_ieee_754_on_the_table tests/support/hypot_status.txt 'one-one                0x3ff0000000000000  0x3ff0000000000000  X   X   X   X' 'one-one                0x3ff0000000000000  0x3ff0000000000000  X   X   -   X' "table entries differ from IEEE 754"
}
