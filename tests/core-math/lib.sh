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
        cargo test --offline --frozen --release "${cargo_arguments[@]}" -- --show-output --test-threads=3 "$@") \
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

# Controls.
control_number=0
# control NAME TEST FILE OLD NEW [MESSAGE [TARGET]]: FILE of a copy of the crate has OLD exactly
# once; with NEW in its place the test (of the integration test TARGET, `oracle` unless given)
# must fail with the harness's message (MESSAGE, "differ from CORE-MATH" unless given).
# The test compares on the worst cases, the special values and the first 20,000 random
# inputs of each kind (CORE_MATH_CONTROL_RANDOM, tests/oracle/inputs.rs): a subset of
# the full sweep, so a wrong result it finds is one the full sweep finds too, and a
# mutation it misses fails the control. TEST runs even when it is #[ignore]d, and a run in
# which it did not run at all fails the control, as in unit_control.
control() {
    local name=$1 test=$2 file=$3 old=$4 new=$5 message=${6:-differ from CORE-MATH} target=${7:-oracle}
    local dir=$work/control-$((++control_number))
    cp -r "$work/crate" "$dir"
    [[ $(grep -cF -- "$old" "$dir/$file") == 1 ]] || die "control $name: '$old' is not exactly once in $file"
    local mutated
    mutated=$(OLD=$old NEW=$new awk '{ i = index($0, ENVIRON["OLD"]); if (i) $0 = substr($0, 1, i - 1) ENVIRON["NEW"] substr($0, i + length(ENVIRON["OLD"])); print }' "$dir/$file")
    printf '%s\n' "$mutated" >"$dir/$file"
    cmp -s "$dir/$file" "$work/crate/$file" && die "control $name changed nothing"
    local log=$work/logs/control-$name.txt
    if CORE_MATH_CONTROL_RANDOM=20000 run_tests "$dir" '-C target-feature=+fma' "$work/target-fma" "$log" --test "$target" -- --exact --include-ignored "$test"; then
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
    local name=$1 test=$2 file=$3 old=$4 new=$5 flags='-C target-feature=+fma' target=$work/target-fma
    if [[ ${6:-} == baseline ]]; then flags='' target=$work/target-libm; fi
    local dir=$work/control-$name
    cp -r "$work/crate" "$dir"
    [[ $(grep -cF -- "$old" "$dir/$file") == 1 ]] || die "control $name: '$old' is not exactly once in $file"
    local mutated
    mutated=$(OLD=$old NEW=$new awk '{ i = index($0, ENVIRON["OLD"]); if (i) $0 = substr($0, 1, i - 1) ENVIRON["NEW"] substr($0, i + length(ENVIRON["OLD"])); print }' "$dir/$file")
    printf '%s\n' "$mutated" >"$dir/$file"
    local log=$work/logs/control-$name.txt
    if run_tests "$dir" "$flags" "$target" "$log" --lib -- --exact --include-ignored "$test"; then
        grep -qxF "test $test ... ok" "$log" || { cat "$log" >&2; die "control $name: the unit test $test did not run"; }
        die "control $name: the unit test $test passed on a deliberately wrong crate"
    fi
    keep_log "$log" "$out/controls/$name.txt"
    grep -qxF "test $test ... FAILED" "$log" || { cat "$log" >&2; die "control $name failed, but not by the unit test $test"; }
    printf 'control %s fails as it should: %s\n' "$name" "$(grep -m1 -E 'wrongly|left == right| is .*, not ' "$log")"
}
