#!/usr/bin/env bash
# The core_math_rs crate against CORE-MATH's own C, run by the flake's check
# (./test).
# Usage: check.sh CRATE_DIR CORE_MATH_SOURCE OUT_DIR
#
# 1. The crate is formatted and clippy-clean, and src/fma.rs is its only
#    fused multiply-add (no other file calls mul_add).
# 2. CORE-MATH's C for every function in tests/oracle/functions.txt is built (tests only; no program
#    contains it) with -O2 -ffp-contract=off -fno-fast-math -frounding-math
#    (as upstream's Makefiles do, so that the compiler does not fold the C's
#    arithmetic for round-to-nearest) and the FMA instruction, and the crate's tests compare the ports with it bit for bit
#    on its worst cases, the special values and 12 million random inputs each
#    (tests/oracle/main.rs), twice: with the FMA instruction
#    and with libm::fma in its place. Both must pass, say which of the two
#    they ran, and produce the same digest of every result.
#    Each function with rounding modes and exception status (the functions of
#    tests/support/functions.rs, each with a table of its flags,
#    tests/support/NAME_status.txt) is also compared in each of the four
#    rounding modes (NAME_with, against the C run under fesetround of that
#    mode: oracle evalm), a required `oracle-compare-rounding` line per mode,
#    without mismatches and with the same digest in both runs. The same inputs
#    and modes compare NAME_status (result and the five exception flags) with
#    the flags the C raises (oracle evalf), a required `oracle-compare-status`
#    line per mode with a digest that includes the flags, and both the C and
#    the port are held to the table of the flags IEEE 754 requires. What each
#    function must reach and never raise is in the directives of its table
#    (verify.sh); the tests must be exactly those of the tables.
# 3. Controls: the same tests, run on a copy of the crate with one table
#    constant changed by one ulp, one fused multiply-add replaced by a
#    multiplication and a separate addition, or the libm crate's function in
#    place of the port, must fail with the harness's own message. Each control runs
#    only the test it targets, and its output is kept in OUT_DIR/controls. The
#    controls of each function are in tests/core-math/functions/NAME.sh. They
#    run sixteen at a time, in fixed lanes, and report in the order they are
#    declared (run_controls in lib.sh). Only these mutations use incremental
#    compilation. Each lane has its own Cargo home and target directories.
#    Controls must show that rustc rebuilt the test and any library under test.
# 4. OUT_DIR is the same from one run to the next (so `nix build --rebuild`
#    can confirm the check reproduces): its logs keep everything cargo and the
#    tests print except the temporary directory, durations, thread numbers and
#    libtest's notices of slow tests, and the lines of tests that run in
#    parallel are sorted (see keep_log).
#
# The parts: static-checks.sh (formatting, lints, package), oracle-build.sh
# (the C), lib.sh (running tests, keeping logs, controls), verify.sh (what the
# logs must show), functions/NAME.sh (each function's controls and its own
# checks) and controls-general.sh.
set -euo pipefail
crate=$1 core_math=$2 out=$3
die() { printf 'core_math_rs check failed: %s\n' "$*" >&2; exit 1; }

grep -qE '^flags[[:space:]]*:.* fma( |$)' /proc/cpuinfo ||
    die 'this host has no FMA instruction (the oracle is built for x86-64-v3)'

work=$(mktemp -d) || exit
trap 'rm -rf -- "$work"' EXIT
mkdir -p "$out/controls"
cp -r "$crate" "$work/crate"
chmod -R u+w "$work/crate"

cd "$work/crate"
parts=tests/core-math
# shellcheck source=/dev/null
source "$parts/static-checks.sh"
source "$parts/oracle-build.sh"
source "$parts/lib.sh"
source "$parts/verify.sh"
source "$parts/verify32.sh"
source "$parts/verify16.sh"
source "$parts/controls32.sh"
source "$parts/controls16.sh"
source "$parts/controls-general.sh"
mapfile -t function_names < <(awk '{ print $1 }' tests/oracle/functions.txt)
# Each function of tests/oracle/functions.txt has its file of controls (and its checks, if any),
# and each file is a function's.
while read -r f _; do
    [[ -f $parts/functions/$f.sh ]] || die "$parts/functions/$f.sh (the controls of $f) does not exist"
    source "$parts/functions/$f.sh"
    declare -F "controls_$f" >/dev/null || die "$parts/functions/$f.sh does not define controls_$f"
done <tests/oracle/functions.txt
while read -r file; do
    f=$(basename "$file" .sh)
    grep -q "^$f " tests/oracle/functions.txt || die "$file is the file of a function that is not in tests/oracle/functions.txt"
done < <(find "$parts/functions" -name '*.sh')
for f in "${registered[@]}"; do
    grep -q "^$f " tests/oracle/functions.txt || die "$f has a table of exception flags but is not in tests/oracle/functions.txt"
done
# The binary32 functions (tests/oracle32/functions.txt) have their own files of controls.
while read -r f _; do
    [[ -f $parts/functions32/$f.sh ]] || die "$parts/functions32/$f.sh (the controls of $f) does not exist"
    source "$parts/functions32/$f.sh"
    declare -F "controls_$f" >/dev/null || die "$parts/functions32/$f.sh does not define controls_$f"
done <tests/oracle32/functions.txt
while read -r file; do
    f=$(basename "$file" .sh)
    grep -q "^$f " tests/oracle32/functions.txt || die "$file is the file of a function that is not in tests/oracle32/functions.txt"
done < <(find "$parts/functions32" -name '*.sh')
# The binary16 functions (tests/oracle16/functions.txt) have their own files of controls.
while read -r f _; do
    [[ -f $parts/functions16/$f.sh ]] || die "$parts/functions16/$f.sh (the controls of $f) does not exist"
    source "$parts/functions16/$f.sh"
    declare -F "controls_$f" >/dev/null || die "$parts/functions16/$f.sh does not define controls_$f"
done <tests/oracle16/functions.txt
while read -r file; do
    f=$(basename "$file" .sh)
    grep -q "^$f " tests/oracle16/functions.txt || die "$file is the file of a function that is not in tests/oracle16/functions.txt"
done < <(find "$parts" -path "$parts/functions16/*" -name '*.sh')

digests=()
for mode in fma libm; do
    if [[ $mode == fma ]]; then flags='-C target-feature=+fma' hardware=true
    else flags='' hardware=false; fi
    log=$work/logs/tests-$mode.txt
    run_tests "$work/crate" "$flags" "$work/target-$mode" "$log" || { cat "$log" >&2; die "the tests failed with fma=$mode"; }
    # The unit tests that need the MPFR program, which a plain cargo test leaves
    # out (ignored) so that the unit tests run alone: all four by name, all must pass,
    # and their lines join the log (verify_atan2 reads them).
    mpfr_log=$work/logs/tests-$mode-mpfr.txt
    run_tests "$work/crate" "$flags" "$work/target-$mode" "$mpfr_log" --lib -- --ignored --exact \
        atan2::known::tests::the_table_matches_mpfr atan2::known::tests::upstreams_exceptional_families_give_mpfrs_result \
        atan2::modes::tests::atan2_matches_mpfr_in_every_mode atan2::modes::tests::the_give_ups_are_the_cs_in_every_mode ||
        { cat "$mpfr_log" >&2; die "the unit tests that need MPFR failed with fma=$mode"; }
    grep -qE '^test result: ok\. 4 passed; 0 failed; 0 ignored' "$mpfr_log" ||
        die "the unit tests that need MPFR or the C did not all run with fma=$mode: $(grep -E '^test result' "$mpfr_log")"
    cat "$mpfr_log" >>"$log"
    keep_log "$log" "$out/tests-$mode.txt" parallel
    # The binary16 functions need Rust's `f16`, behind the cargo feature of that name: the unit tests
    # with it, and the binary16 oracle and tables of flags (whose targets require it), both with the
    # FMA instruction and with libm::fma. The run above is the crate without the feature.
    log16=$work/logs/tests16-$mode.txt
    run_tests "$work/crate" "$flags" "$work/target-$mode" "$log16" --features f16 --lib --test oracle16 --test status_tables16 ||
        { cat "$log16" >&2; die "the binary16 tests failed with fma=$mode"; }
    keep_log "$log16" "$out/tests16-$mode.txt" parallel
    grep -qE '^test chatty_c_does_not_disturb_the_results \.\.\. ok$' "$log" || die "the chatty-C control did not pass with fma=$mode"
    # lgamma's sign test passes without a word when CORE_MATH_ORACLE is unset: here it must have run.
    grep -qE '^lgamma-sign distinct_inputs=[1-9][0-9]* mismatches=0$' "$log" ||
        die "lgamma's sign was not compared with the C's signgam with fma=$mode"
    verify_registry "$log" "fma=$mode"
    while read -r f _ mark; do
        line=$(grep -E "^oracle-compare $f " "$log") || die "no comparison of $f ran with fma=$mode"
        printf '  %s\n' "$line"
        [[ $line == *" hardware_fma=$hardware "* ]] || die "$f ran with the wrong FMA: $line"
        [[ $line == *' mismatches=0 '* ]] || die "$f has mismatches: $line"
        total=$(sed -E 's/.* random=([0-9]+) .*/\1/' <<<"$line")
        ((total >= 10000000)) || die "$f compared fewer than 10 million random inputs: $line"
        # Every input a continuing function's C gave up on was held to MPFR's correctly rounded
        # result (the port must answer it). The C at the pin answers the 25 inputs of atan2.wc it
        # gave up on before (its exceptional cases), so none is known; the unit tests of verify_atan2
        # hold those answers to MPFR's.
        if [[ $mark == continues ]]; then
            aborts=$(sed -E 's/.* aborts=([0-9]+) .*/\1/' <<<"$line")
            [[ $line == *" mpfr_checked=$aborts "* ]] ||
                die "$f did not compare each input the C gave up on with MPFR: $line"
        fi
        digests+=("$mode $f ${line##* digest=}")
    done <tests/oracle/functions.txt
    # The checks particular to a function (verify_NAME, in its file), after the comparisons.
    for f in "${function_names[@]}"; do
        if declare -F "verify_$f" >/dev/null; then "verify_$f"; fi
    done
    for f in "${registered[@]}"; do
        verify_modes "$f"
        verify_status "$f"
        verify_table "$f"
    done
    verify_binary32
    verify_binary16
done
verify_agreement
printf '%s\n' "${digests[@]}" >"$out/digests.txt"

# Controls: each function's and the general ones are declared (the general ones that are not a
# `control` or `unit_control` run as they are declared), then run, control_lanes at a time.
control_number=0
for f in "${function_names[@]}"; do "controls_$f"; done
while read -r f _; do "controls_$f"; done <tests/oracle32/functions.txt
controls_binary32_helpers
while read -r f _; do "controls_$f"; done <tests/oracle16/functions.txt
controls_binary16_helpers
controls_general
printf 'controls: %s declared, run in %s lanes\n' "${#control_queue[@]}" "$control_lanes"
run_controls "$work/control-jobs" "$control_lanes" "${CARGO_HOME:?}/config.toml" ||
    die 'a control did not fail as it should (above)'
# Nothing in the output may change from one run to the next.
if grep -rF 'Blocking waiting for file lock' "$out"; then
    die 'Cargo builds shared a lock'
fi
unstable=$(unstable_lines "$out")
[[ -z $unstable ]] || die "these lines of the output would change from one run to the next: $unstable"
printf 'core_math_rs: all comparisons and controls passed\n'
