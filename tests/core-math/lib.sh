# Helpers of check.sh, sourced by it (they use its $work, $out and die).

# run_tests DIR FLAGS TARGET LOG [CARGO_ARGUMENT...] [-- TEST_ARGUMENT...]:
# runs the crate's tests in DIR with RUSTFLAGS FLAGS and target directory
# TARGET, passing the arguments before a `--` to cargo and the rest to the
# tests; the output goes to LOG; the exit status is cargo's.
#
# How the output is read does not depend on how threads interleave. The tests
# run WITHOUT --nocapture: libtest captures what each test prints (also from
# threads the test starts) and prints it after the run, with --show-output,
# from its main thread, which is the only writer of the standard output.
# With --nocapture a test's println lands among libtest's own writes: libtest
# writes `test NAME ... ` and then `ok` separately, so a line a test prints can
# split them (`test a ... oracle-compare ...`, `ok` on the next line), and
# every grep for a line at its start, or for `test NAME ... ok`, misses
# spuriously (see check_output_reading in controls-general.sh).
# Standard output and error go to separate files, and LOG is the error output
# (cargo's lines) followed by the standard output (libtest's), so nothing a
# process writes to standard error can land inside a line of libtest's.
run_tests() {
    local dir=$1 flags=$2 target=$3 log=$4 status=0
    shift 4
    local cargo_arguments=()
    while (($#)) && [[ $1 != -- ]]; do cargo_arguments+=("$1"); shift; done
    if (($#)); then shift; fi
    (cd "$dir" && RUSTFLAGS="-C overflow-checks=on $flags" CARGO_TARGET_DIR="$target" \
        cargo test --offline --frozen --release "${cargo_arguments[@]}" -- --show-output --test-threads=16 "$@") \
        >"$log.stdout" 2>"$log.stderr" || status=$?
    cat "$log.stderr" "$log.stdout" >"$log"
    return "$status"
}
mkdir "$work/logs"

# keep_log LOG STORED [parallel]: LOG as the check's output keeps it, in
# STORED. The temporary directory becomes <work>, the durations cargo and
# libtest print become <time>, and thread numbers and libtest's notices of
# slow tests go. With `parallel`, for a run of several tests at once that
# passed, the lines between libtest's "running N tests" and its "test result"
# are sorted, since tests running in parallel print in a different order each
# time; a control runs one test, so its log keeps its order.
keep_log() {
    WORK=$work LC_ALL=C awk -v parallel="${3:-}" '
        function flush(   i, j, t) {
            for (i = 2; i <= n; i++) {
                t = held[i]
                for (j = i - 1; j >= 1 && held[j] > t; j--) held[j + 1] = held[j]
                held[j + 1] = t
            }
            for (i = 1; i <= n; i++) print held[i]
            n = 0
        }
        {
            line = $0 ""
            while ((i = index(line, ENVIRON["WORK"])) > 0)
                line = substr(line, 1, i - 1) "<work>" substr(line, i + length(ENVIRON["WORK"]))
            sub(/ in ([0-9]+m )?[0-9]+(\.[0-9]+)?s$/, " in <time>", line)
            if (line ~ /^thread /) sub(/ \([0-9]+\) panicked at /, " panicked at ", line)
            if (line ~ /^test .* has been running for over [0-9]+ seconds$/) next
            if (holding && line ~ /^test result: /) { flush(); holding = 0 }
            if (holding) { held[++n] = line; next }
            print line
            if (parallel == "parallel" && line ~ /^running [0-9]+ tests?$/) holding = 1
        }
        END { flush() }
    ' "$1" >"$2"
}
# unstable_lines PATH...: the lines of the files under PATH that would change
# from one run of this check to the next (what keep_log takes out), as
# FILE:LINE:TEXT.
unstable_lines() {
    grep -rnHF -e "$work" -- "$@" || true
    grep -rnHE -e ' in ([0-9]+m )?[0-9]+(\.[0-9]+)?s$' -e '^thread .* \([0-9]+\) panicked at ' \
        -e '^test .* has been running for over [0-9]+ seconds$' -- "$@" || true
}
# Their control: a log with one of each must have them all found, and be kept
# without them, with its parallel lines sorted.
mkdir "$work/control-unstable"
printf '%s\n' "   Compiling core_math_rs v0.1.0 ($work/crate)" \
    '    Finished `release` profile [optimized] target(s) in 1m 03s' 'running 2 tests' \
    "thread 'a' (4321) panicked at tests/oracle/main.rs:1:1:" 'test a has been running for over 60 seconds' \
    'test b ... ok' 'test result: ok. 2 passed; finished in 0.25s' >"$work/control-unstable/raw.txt"
printf '%s\n' '   Compiling core_math_rs v0.1.0 (<work>/crate)' \
    '    Finished `release` profile [optimized] target(s) in <time>' 'running 2 tests' \
    'test b ... ok' "thread 'a' panicked at tests/oracle/main.rs:1:1:" \
    'test result: ok. 2 passed; finished in <time>' >"$work/control-unstable/expected.txt"
found=$(unstable_lines "$work/control-unstable/raw.txt" | wc -l)
((found == 5)) || die "control unstable-log: $found of the 5 lines that change between runs were found"
keep_log "$work/control-unstable/raw.txt" "$work/control-unstable/kept.txt" parallel
cmp -s "$work/control-unstable/kept.txt" "$work/control-unstable/expected.txt" ||
    die "control unstable-log: the log was kept as $(cat "$work/control-unstable/kept.txt")"
printf 'control unstable-log fails as it should: %s lines that change between runs found\n' "$found"

# Controls. `control` and `unit_control` declare a control and queue it; check.sh declares every
# function's controls and the general ones, then run_controls runs the queue, several at a time
# (see there). Each control has its own copy of the crate (control-N, numbered in the order of
# declaration, or control-NAME for a unit control), its own log and its own kept output; a lane's
# controls share that lane's target directories.
control_number=0
control_queue=()
declare -gA control_names=()
# queue_control NAME COMMAND...: COMMAND queued as the control NAME, which must be new (two
# controls of one name would share a log and a kept output).
queue_control() {
    local name=$1
    shift
    [[ -z ${control_names[$name]:-} ]] || die "control $name is declared twice"
    control_names[$name]=1
    control_queue+=("$(printf '%q ' "$@")")
}

# Each lane builds a fresh source copy at a stable path so rustc can
# reuse incremental compilation work. Cargo could also run a stale test
# whose failure looks convincing. Require a new compiler invocation for
# this copy's test and, for an integration test, its library as well.
install -m 755 /dev/stdin "$work/control-rustc" <<'RUSTC'
#!/bin/sh
set -eu
compiler=$1
shift
crate=
prev=
kind=lib
for arg do
    if [ "$prev" = --crate-name ]; then crate=$arg; fi
    if [ "$arg" = --test ]; then kind=test; fi
    prev=$arg
done
case $crate in
    core_math_rs|"$CONTROL_TARGET") : > "$CONTROL_MARKERS/$kind-$crate" ;;
esac
exec "$compiler" "$@"
RUSTC

control_test() {
    local copy=$1 crate=$2 current=$work/mutant${lane:-} status=0
    shift 2
    mkdir "$copy.compiled" || die "cannot create marker directory for $copy"
    [[ ! -e $current ]] || die "previous mutation still present in $current"
    mv -T "$copy" "$current" || die "cannot stage $copy"
    CARGO_INCREMENTAL=1 RUSTC_WRAPPER="$work/control-rustc" \
        CONTROL_TARGET="$crate" CONTROL_MARKERS="$copy.compiled" \
        run_tests "$current" "$@" || status=$?
    mv -T "$current" "$copy" || die "cannot preserve $copy"
    [[ -f $copy.compiled/test-$crate ]] || die "control $copy did not rebuild test $crate"
    if [[ $crate != core_math_rs && ! -f $copy.compiled/lib-core_math_rs ]]; then
        die "control $copy did not rebuild library"
    fi
    return "$status"
}

# Exercise the real compiler wrapper and control_test in a subshell.
# Replay the same test failure for a full build and each kind of cache
# hit. Only the wrapper's per-copy records can distinguish the cases.
check_control_rebuilds() (
    local lane=-probe example target expected copy rc
    run_tests() {
        [[ $1 == "$work/mutant-probe" && $(cat "$1/id") == "$example" ]] ||
            die 'wrong mutation in rebuild check'
        [[ $CARGO_INCREMENTAL == 1 && $CONTROL_TARGET == "$target" ]] ||
            die 'missing incremental environment'
        # Dependencies and other test binaries cannot stand in for the
        # library or target under test.
        "$RUSTC_WRAPPER" true --crate-name dependency || exit 2
        "$RUSTC_WRAPPER" true --test --crate-name unrelated || exit 2
        case $example in
            integration|library-only)
                "$RUSTC_WRAPPER" true --crate-name core_math_rs --crate-type lib || exit 2 ;;
        esac
        case $example in
            integration|test-only|unit)
                "$RUSTC_WRAPPER" true --crate-name "$target" --test || exit 2 ;;
        esac
        return 101
    }
    for example in integration cached library-only test-only unit cached-unit; do
        target=oracle
        case $example in unit|cached-unit) target=core_math_rs ;; esac
        copy=$work/probe-$example
        mkdir "$copy"
        printf '%s\n' "$example" >"$copy/id"
        rc=0
        (control_test "$copy" "$target") >"$copy.log" 2>&1 || rc=$?
        [[ $(cat "$copy/id") == "$example" && ! -e $work/mutant-probe ]] ||
            die "control rebuilds: lost $example"
        case $example in
            integration|unit)
                [[ $rc == 101 ]] || die "control rebuilds: $example did not return the test failure"
                continue ;;
            test-only) expected=library ;;
            *) expected="test $target" ;;
        esac
        [[ $rc == 1 ]] && grep -qF "control $copy did not rebuild $expected" "$copy.log" ||
            die "control rebuilds: wrong verdict for $example"
    done
)
check_control_rebuilds
printf 'control rebuilds: fresh unit and integration failures retained, four stale or partial builds rejected\n'

# control NAME TEST FILE OLD NEW [MESSAGE [TARGET]]: FILE of a copy of the crate has OLD exactly
# once; with NEW in its place the test (of the integration test TARGET, `oracle` unless given)
# must fail with the harness's message (MESSAGE, "differ from CORE-MATH" unless given).
# The test compares on the worst cases, the special values and the first 20,000 random
# inputs of each kind (CORE_MATH_CONTROL_RANDOM, tests/oracle/inputs.rs): a subset of
# the full sweep, so a wrong result it finds is one the full sweep finds too, and a
# mutation it misses fails the control. TEST runs even when it is #[ignore]d, and a run in
# which it did not run at all fails the control, as in unit_control.
control() {
    queue_control "$1" control_run "$work/control-$((++control_number))" "$@"
}
# control_run DIR NAME TEST FILE OLD NEW [MESSAGE [TARGET]]: the control, in the copy DIR.
control_run() {
    local dir=$1
    shift
    local name=$1 test=$2 file=$3 old=$4 new=$5 message=${6:-differ from CORE-MATH} target=${7:-oracle}
    # The binary16 tests need the `f16` feature (and its gate): the targets whose name ends in 16.
    local features=()
    [[ $target == *16 ]] && features=(--features f16)
    cp -r "$work/crate" "$dir"
    [[ $(grep -cF -- "$old" "$dir/$file") == 1 ]] || die "control $name: '$old' is not exactly once in $file"
    local mutated
    mutated=$(OLD=$old NEW=$new awk '{ i = index($0, ENVIRON["OLD"]); if (i) $0 = substr($0, 1, i - 1) ENVIRON["NEW"] substr($0, i + length(ENVIRON["OLD"])); print }' "$dir/$file")
    printf '%s\n' "$mutated" >"$dir/$file"
    cmp -s "$dir/$file" "$work/crate/$file" && die "control $name changed nothing"
    local log=$work/logs/control-$name.txt
    if CORE_MATH_CONTROL_RANDOM=20000 control_test "$dir" "$target" '-C target-feature=+fma' "$work/target-fma${lane:-}" "$log" "${features[@]}" --test "$target" -- --exact --include-ignored "$test"; then
        grep -qxF "test $test ... ok" "$log" || { cat "$log" >&2; die "control $name: the test $test did not run"; }
        die "control $name: the check passed on a deliberately wrong crate"
    fi
    keep_log "$log" "$out/controls/$name.txt"
    grep -qxF "test $test ... FAILED" "$log" && grep -qF -- "$message" "$log" ||
        { cat "$log" >&2; die "control $name failed, but not by the comparison in $test"; }
    printf 'control %s fails as it should: %s\n' "$name" "$(grep -m1 -E '^[0-9]+ of [0-9]+ (results|table entries) differ' "$log")"
}

# (f) unit tests inside the crate, for paths the public functions reach on too few inputs (or none) for the
# oracle to see a mistake: the tables of exceptions of cos and tan, reached only when the fast path gives up on
# their few arguments, and the give-up of pow, which no known input reaches. unit_control NAME TEST FILE OLD NEW:
# FILE of a copy of the crate has OLD exactly once; with NEW in its place the unit test TEST must fail.
# TEST runs even when it is #[ignore]d (the tests that need the MPFR program are, so that a plain
# cargo test leaves them out), and a run in which it did not run at all fails the control: libtest
# counts a filter that matches nothing, or an ignored test it skipped, as a pass.
# With a sixth argument `baseline`, the unit test is built for baseline x86-64
# (without FMA or SSE4.1, as the libm::fma run), not with FMA.
unit_control() {
    queue_control "$1" unit_control_run "$work/control-$1" "$@"
}
# unit_control_run DIR NAME TEST FILE OLD NEW [baseline]: the unit control, in the copy DIR.
unit_control_run() {
    local dir=$1
    shift
    local name=$1 test=$2 file=$3 old=$4 new=$5 flags='-C target-feature=+fma' target=$work/target-fma${lane:-}
    if [[ ${6:-} == baseline ]]; then flags='' target=$work/target-libm${lane:-}; fi
    # The unit tests of the binary16 code (src/*f16, src/rounding/half) need the `f16` feature.
    local features=()
    [[ $test == *f16::* || $test == rounding::half::* ]] && features=(--features f16)
    cp -r "$work/crate" "$dir"
    [[ $(grep -cF -- "$old" "$dir/$file") == 1 ]] || die "control $name: '$old' is not exactly once in $file"
    local mutated
    mutated=$(OLD=$old NEW=$new awk '{ i = index($0, ENVIRON["OLD"]); if (i) $0 = substr($0, 1, i - 1) ENVIRON["NEW"] substr($0, i + length(ENVIRON["OLD"])); print }' "$dir/$file")
    printf '%s\n' "$mutated" >"$dir/$file"
    local log=$work/logs/control-$name.txt
    if control_test "$dir" core_math_rs "$flags" "$target" "$log" "${features[@]}" --lib -- --exact --include-ignored "$test"; then
        grep -qxF "test $test ... ok" "$log" || { cat "$log" >&2; die "control $name: the unit test $test did not run"; }
        die "control $name: the unit test $test passed on a deliberately wrong crate"
    fi
    keep_log "$log" "$out/controls/$name.txt"
    grep -qxF "test $test ... FAILED" "$log" || { cat "$log" >&2; die "control $name failed, but not by the unit test $test"; }
    printf 'control %s fails as it should: %s\n' "$name" "$(grep -m1 -E 'wrongly|left == right| is .*, not ' "$log")"
}

# run_controls JOBS LANES [VENDOR_CONFIG]: runs the queued controls in LANES lanes at once, with JOBS (a new
# directory) for their output. Lane K runs the controls K, K + LANES, K + 2 LANES, ... in that
# order, each in its own subshell with `set -e` (as check.sh runs) and its output kept in JOBS;
# a lane has its own target directories (target-fma-lane-K, target-libm-lane-K), so that no two
# cargo runs share one. The lanes are a fixed number, not the number of cores, so that the kept
# logs, which name the target directory, are the same from one run to the next. A control that
# fails stops every lane before its next control; then the first failed control in the order of
# declaration is reported with what it printed, and run_controls returns 1. Otherwise it prints
# each control's line in the order of declaration, and every control must have run.
control_lanes=16
run_controls() {
    local jobs=$1 lanes=$2 k i pids=() pid
    mkdir "$jobs"
    for ((k = 0; k < lanes; k++)); do
        (
            lane=-lane-$k
            # Concurrent Cargo processes sharing a package cache can print
            # lock waits in any subset of the saved logs. The Nix check uses
            # read-only vendored sources, so only its config needs copying.
            # A focused run without a vendor config needs its offline cache.
            if (( $# == 3 )); then
                export CARGO_HOME="$jobs/cargo-$k"
                mkdir "$CARGO_HOME" && cp "$3" "$CARGO_HOME/config.toml" || exit 1
            fi
            for ((i = k; i < ${#control_queue[@]}; i += lanes)); do
                [[ ! -e $jobs/stop ]] || exit 0
                set +e
                (
                    set -e
                    eval "${control_queue[i]}"
                ) >"$jobs/$i.out" 2>"$jobs/$i.err"
                local status=$?
                set -e
                if ((status != 0)); then
                    : >"$jobs/$i.failed"
                    : >"$jobs/stop"
                    exit 0
                fi
                : >"$jobs/$i.ok"
            done
        ) &
        pids+=("$!")
    done
    for pid in "${pids[@]}"; do wait "$pid" || die "a lane of controls ended abnormally"; done
    for ((i = 0; i < ${#control_queue[@]}; i++)); do
        if [[ -e $jobs/$i.failed ]]; then
            cat "$jobs/$i.out"
            cat "$jobs/$i.err" >&2
            return 1
        fi
    done
    for ((i = 0; i < ${#control_queue[@]}; i++)); do
        [[ -e $jobs/$i.ok ]] || die "the control queued as number $i did not run"
        cat "$jobs/$i.out"
    done
}
# Its control: queued commands that end in another order come out in the order of declaration,
# and a queued command that fails is reported, fails the run and stops its lane, so that the
# command after it in that lane does not run.
printf '# vendor config\n' > "$work/control-config.toml"
check_lane() {
    local job=$1
    local home=$work/control-lanes-order/cargo-$((job % 3))
    [[ $(printenv CARGO_HOME) == "$home" ]] || die "job $job has the wrong package cache"
    cmp "$work/control-config.toml" "$home/config.toml" || die "job $job lost the vendor config"
    sleep "0.$((7 - job))"
    printf 'job %s\n' "$job"
}
control_queue=("check_lane "{0..6})
run_controls "$work/control-lanes-order" 3 "$work/control-config.toml" >"$work/control-lanes-order.txt" ||
    die 'control lanes: commands that succeed were reported as failed'
printf 'job %s\n' 0 1 2 3 4 5 6 | cmp -s - "$work/control-lanes-order.txt" ||
    die "control lanes: the lines came out as $(tr '\n' ' ' <"$work/control-lanes-order.txt")"
control_queue=("printf 'job 0\\n'" "printf 'job 1\\n'; die 'job 1 fails'" "sleep 0.5; printf 'job 2\\n'" "printf 'job 3\\n'")
if run_controls "$work/control-lanes-failure" 2 >"$work/control-lanes-failure.txt" 2>"$work/control-lanes-failure.err"; then
    die 'control lanes: a failing command was not reported'
fi
grep -qF 'job 1 fails' "$work/control-lanes-failure.err" || die 'control lanes: the failure was reported without its message'
[[ ! -e $work/control-lanes-failure/3.ok ]] || die 'control lanes: the lane went on after its failure'
control_queue=()
printf 'control lanes: 7 commands in 3 lanes came out in order; a failure was reported and stopped its lane\n'
