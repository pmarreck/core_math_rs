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
#    they ran, and produce the same digest of every result. exp_with, in each
#    of the four rounding modes, is compared the same way with the C run
#    under fesetround of that mode (oracle evalm): a line per mode, each
#    required, without mismatches, and with the same digest in both runs.
#    The same inputs and modes compare exp_status (result and the five
#    exception flags) with the flags the C raises (oracle evalf), a required
#    `oracle-compare-status` line per mode with a digest that includes the
#    flags, and both the C and the port are held to a table of the flags
#    IEEE 754 requires (tests/support/exp_status.txt).
# 3. Controls: the same tests, run on a copy of the crate with one table
#    constant changed by one ulp, one fused multiply-add replaced by a
#    multiplication and a separate addition, or the libm crate's exp in place
#    of the port, must fail with the harness's own message. Each control runs
#    only the test it targets, and its output is kept in OUT_DIR/controls.
# 4. OUT_DIR is the same from one run to the next (so `nix build --rebuild`
#    can confirm the check reproduces): its logs keep everything cargo and the
#    tests print except the temporary directory, durations, thread numbers and
#    libtest's notices of slow tests, and the lines of tests that run in
#    parallel are sorted (see keep_log).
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
cargo fmt --check
cargo clippy --offline --frozen --all-targets -- -D warnings
# fused_multiply_adds DIR: the files under DIR/src other than src/fma.rs that
# call mul_add, one per line (nothing when the crate keeps every fused
# multiply-add in src/fma.rs).
fused_multiply_adds() { grep -rlE '\bmul_add\b' "$1/src" | grep -vx "$1/src/fma.rs" || true; }
stray=$(fused_multiply_adds "$work/crate")
[[ -z $stray ]] || die "mul_add outside src/fma.rs: $stray"
# Its control: a mul_add added elsewhere must be found.
mkdir -p "$work/control-fma-scan/src"
printf 'fn f(a: f64) -> f64 { a.mul_add(a, a) }\n' >"$work/control-fma-scan/src/stray.rs"
stray=$(fused_multiply_adds "$work/control-fma-scan")
[[ -n $stray ]] || die 'control fma-scan: a stray mul_add went unnoticed'
printf 'control fma-scan fails as it should: %s\n' "${stray#"$work/control-fma-scan/"}"
# The crate's package carries LICENSE and NOTICE (the CORE-MATH notices,
# checked by notices.sh), which a program linking the crate must ship. Cargo
# packages top-level files unless the manifest's include or exclude drops them.
# unpackaged DIR: those of LICENSE and NOTICE that the package of the crate in
# DIR leaves out, one per line.
unpackaged() {
    local listed
    listed=$(cd "$1" && cargo package --list --offline --frozen --allow-dirty) || die "cargo package --list failed in $1"
    for file in LICENSE NOTICE; do grep -qxF "$file" <<<"$listed" || printf '%s\n' "$file"; done
}
missing=$(unpackaged "$work/crate")
[[ -z $missing ]] || die "the package leaves out $missing"
# Its control: a manifest that excludes NOTICE.
cp -r "$work/crate" "$work/control-package"
sed -i 's/^publish = false$/&\nexclude = ["NOTICE"]/' "$work/control-package/Cargo.toml"
cmp -s "$work/control-package/Cargo.toml" "$work/crate/Cargo.toml" && die 'control package-notice changed nothing'
missing=$(unpackaged "$work/control-package")
[[ $missing == NOTICE ]] || die "control package-notice: a manifest that excludes NOTICE left out '$missing'"
printf 'control package-notice fails as it should: the package leaves out %s\n' "$missing"
# libm keeps its `arch` feature: with it, libm::fma detects the FMA
# instruction at run time on x86-64, so a build without FMA (src/fma.rs) still
# computes fused multiply-adds in hardware where the processor has them.
# libm_features DIR: the features of libm that the crate in DIR enables, one
# per line.
libm_features() {
    (cd "$1" && cargo tree --offline --frozen -e features -i libm --prefix none) |
        sed -nE 's/^libm feature "([^"]+)".*/\1/p' | sort -u
}
features=$(libm_features "$work/crate")
grep -qx arch <<<"$features" || die "libm is built without its arch feature (features: ${features:-none})"
# Its control: libm without its default features.
cp -r "$work/crate" "$work/control-libm"
sed -i 's/^libm = "\(=[0-9.]*\)"$/libm = { version = "\1", default-features = false }/' "$work/control-libm/Cargo.toml"
cmp -s "$work/control-libm/Cargo.toml" "$work/crate/Cargo.toml" && die 'control libm-without-arch changed nothing'
features=$(libm_features "$work/control-libm")
grep -qx arch <<<"$features" && die 'control libm-without-arch: libm without its default features still has arch'
printf 'control libm-without-arch fails as it should: libm is built with %s\n' "${features:-no feature}"

# CORE-MATH's C, as an oracle.
# Fortified, as the Nix compiler builds C by default, wherever this runs: a
# fortified build turns the C's printf into puts and __printf_chk and so on.
cflags=(-O2 -ffp-contract=off -fno-fast-math -frounding-math -mfma -U_FORTIFY_SOURCE -D_FORTIFY_SOURCE=3)
mkdir "$work/oracle"
objects=()
while read -r f arity _; do
    printf 'FUNCTION%s(%s)\n' "$arity" "$f" >>"$work/oracle/functions.h"
    # exit is renamed so that a function that gives up on an input (atan2's
    # "Unexpected worst-case found") returns to the oracle instead of ending
    # it; the oracle writes its results to a file, never to the standard
    # output the C prints on; see tests/oracle/oracle.c.
    cc "${cflags[@]}" -Dexit=oracle_exit -I"$core_math/src/binary64/$f" -c "$core_math/src/binary64/$f/$f.c" -o "$work/oracle/$f.o"
    objects+=("$work/oracle/$f.o")
done <tests/oracle/functions.txt
cc "${cflags[@]}" -Wall -Wextra -Werror -I"$work/oracle" -o "$work/oracle/oracle" tests/oracle/oracle.c \
    "${objects[@]}" -lm
export CORE_MATH_ORACLE=$work/oracle/oracle
# The continuing oracle: the functions marked `continues`, with an exit that
# returns (tests/oracle/continue.h), so that each finishes the conversion it
# gave up on. The tests require the port to approximate with that result.
mkdir "$work/continue"
objects=()
while read -r f arity mark; do
    [[ $mark == continues ]] || continue
    printf 'FUNCTION%s(%s)\n' "$arity" "$f" >>"$work/continue/functions.h"
    cc "${cflags[@]}" -include tests/oracle/continue.h -I"$core_math/src/binary64/$f" -c "$core_math/src/binary64/$f/$f.c" -o "$work/continue/$f.o"
    objects+=("$work/continue/$f.o")
done <tests/oracle/functions.txt
((${#objects[@]})) || die 'no function is marked continues in tests/oracle/functions.txt'
cc "${cflags[@]}" -Wall -Wextra -Werror -I"$work/continue" -o "$work/continue/oracle" tests/oracle/oracle.c \
    "${objects[@]}" -lm
export CORE_MATH_CONTINUE_ORACLE=$work/continue/oracle
# The test-only MPFR program (tests/mpfr/atan2.c): atan2 correctly rounded to binary64 in each
# rounding mode, the independent reference for atan2's table of the inputs the C gives up on.
mkdir "$work/mpfr"
cc -O2 -Wall -Wextra -Werror -o "$work/mpfr/atan2" tests/mpfr/atan2.c -lmpfr -lgmp
export CORE_MATH_MPFR_ATAN2=$work/mpfr/atan2
# A second oracle whose C prints on standard output and error in every way and
# gives up on one argument (tests/oracle/chatty.c): the results must be the same.
mkdir "$work/chatty"
printf 'FUNCTION1(chatty)\n' >"$work/chatty/functions.h"
cc "${cflags[@]}" -Dexit=oracle_exit -c tests/oracle/chatty.c -o "$work/chatty/chatty.o"
cc "${cflags[@]}" -Wall -Wextra -Werror -I"$work/chatty" -o "$work/chatty/oracle" tests/oracle/oracle.c \
    "$work/chatty/chatty.o" -lm
export CORE_MATH_CHATTY_ORACLE=$work/chatty/oracle
export CORE_MATH_WORST_CASES=$core_math/src/binary64

# run_tests DIR FLAGS TARGET LOG [CARGO_ARGUMENT...] [-- TEST_ARGUMENT...]:
# runs the crate's tests in DIR with RUSTFLAGS FLAGS and target directory
# TARGET, passing the arguments before a `--` to cargo and the rest to the
# tests; the output goes to LOG; the exit status is cargo's.
run_tests() {
    local dir=$1 flags=$2 target=$3 log=$4
    shift 4
    local cargo_arguments=()
    while (($#)) && [[ $1 != -- ]]; do cargo_arguments+=("$1"); shift; done
    if (($#)); then shift; fi
    (cd "$dir" && RUSTFLAGS="-C overflow-checks=on $flags" CARGO_TARGET_DIR="$target" \
        cargo test --offline --frozen --release "${cargo_arguments[@]}" -- --nocapture --test-threads=3 "$@") >"$log" 2>&1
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

digests=()
rounding_modes=(nearest upward downward towardzero)
for mode in fma libm; do
    if [[ $mode == fma ]]; then flags='-C target-feature=+fma' hardware=true
    else flags='' hardware=false; fi
    log=$work/logs/tests-$mode.txt
    run_tests "$work/crate" "$flags" "$work/target-$mode" "$log" || { cat "$log" >&2; die "the tests failed with fma=$mode"; }
    keep_log "$log" "$out/tests-$mode.txt" parallel
    grep -qE '^test chatty_c_does_not_disturb_the_results \.\.\. ok$' "$log" || die "the chatty-C control did not pass with fma=$mode"
    while read -r f _ mark; do
        line=$(grep -E "^oracle-compare $f " "$log") || die "no comparison of $f ran with fma=$mode"
        printf '  %s\n' "$line"
        [[ $line == *" hardware_fma=$hardware "* ]] || die "$f ran with the wrong FMA: $line"
        [[ $line == *' mismatches=0 '* ]] || die "$f has mismatches: $line"
        total=$(sed -E 's/.* random=([0-9]+) .*/\1/' <<<"$line")
        ((total >= 10000000)) || die "$f compared fewer than 10 million random inputs: $line"
        # Every input a continuing function's C gave up on was held to MPFR's correctly rounded
        # result (the port must answer it), and 25 distinct inputs are known (26 lines of atan2.wc).
        if [[ $mark == continues ]]; then
            aborts=$(sed -E 's/.* aborts=([0-9]+) .*/\1/' <<<"$line")
            [[ $line == *" mpfr_checked=$aborts "* ]] ||
                die "$f did not compare each input the C gave up on with MPFR: $line"
            ((aborts >= 25)) || die "$f: the C gave up on only $aborts inputs, not the 25 known: $line"
        fi
        digests+=("$mode $f ${line##* digest=}")
    done <tests/oracle/functions.txt
    # atan2's table against MPFR (unit test): all 25 inputs, with y positive and negated, in all
    # four rounding modes, without a mismatch; and the give-up path reached directly.
    mpfr_line=$(grep -E '^mpfr-compare atan2 ' "$log") || die "no comparison of the atan2 table with MPFR ran with fma=$mode"
    printf '  %s\n' "$mpfr_line"
    [[ $mpfr_line == 'mpfr-compare atan2 inputs=25 negated_inputs=25 modes=4 results=200 mismatches=0' ]] ||
        die "the atan2 table and MPFR disagree, or the comparison is short: $mpfr_line"
    giveup_line=$(grep -E '^atan2 give-up: ' "$log") || die "the atan2 give-up test did not run with fma=$mode"
    printf '  %s\n' "$giveup_line"
    [[ $giveup_line == 'atan2 give-up: 50 pairs report the continuing C'*"'s approximation" ]] ||
        die "the atan2 give-up test is short: $giveup_line"
    # exp in each rounding mode against the C run under fesetround of that
    # mode: every mode ran, on 10 million random inputs and more, without a
    # mismatch.
    for rounding in "${rounding_modes[@]}"; do
        line=$(grep -E "^oracle-compare-rounding exp mode=$rounding " "$log") || die "no comparison of exp in the $rounding mode ran with fma=$mode"
        printf '  %s\n' "$line"
        [[ $line == *" hardware_fma=$hardware "* ]] || die "exp in the $rounding mode ran with the wrong FMA: $line"
        [[ $line == *' mismatches=0 '* ]] || die "exp in the $rounding mode has mismatches: $line"
        total=$(sed -E 's/.* random=([0-9]+) .*/\1/' <<<"$line")
        ((total >= 10000000)) || die "exp in the $rounding mode compared fewer than 10 million random inputs: $line"
        digests+=("$mode exp-$rounding ${line##* digest=}")
    done
    # In round-to-nearest the mode-generic exp is the plain one: the same digest.
    nearest=${digests[-4]}
    plain=$(printf '%s\n' "${digests[@]}" | sed -n "s/^$mode exp //p")
    [[ $nearest == "$mode exp-nearest $plain" ]] || die "exp_with::<Nearest> and exp differ in digest with fma=$mode: $nearest, $plain"
    # exp_status in each rounding mode against the result and the exception flags the C raises
    # under fesetround of that mode: every mode ran, on 10 million random inputs and more, without
    # a mismatch, and the inputs reached each flag exp can raise (never division by zero).
    for rounding in "${rounding_modes[@]}"; do
        line=$(grep -E "^oracle-compare-status exp mode=$rounding " "$log") || die "no comparison of the exception flags of exp in the $rounding mode ran with fma=$mode"
        printf '  %s\n' "$line"
        [[ $line == *" hardware_fma=$hardware "* ]] || die "the flags of exp in the $rounding mode ran with the wrong FMA: $line"
        [[ $line == *' mismatches=0 '* ]] || die "the flags of exp in the $rounding mode have mismatches: $line"
        total=$(sed -E 's/.* random=([0-9]+) .*/\1/' <<<"$line")
        ((total >= 10000000)) || die "the flags of exp in the $rounding mode compared fewer than 10 million random inputs: $line"
        [[ $line == *' divide_by_zero=0 '* ]] || die "the C raised division by zero in exp in the $rounding mode: $line"
        for flag in invalid overflow underflow inexact; do
            raised=$(sed -E "s/.* $flag=([0-9]+) .*/\1/" <<<"$line")
            ((raised > 0)) || die "no input raised $flag in the flags of exp in the $rounding mode: $line"
        done
        digests+=("$mode exp-status-$rounding ${line##* digest=}")
    done
    # The C's flags on the table of IEEE 754's (all four modes), and the port's, which a test of
    # the crate holds to the same table.
    line=$(grep -E '^oracle-table exp ' "$log") || die "the C was not compared with the table of IEEE 754's flags with fma=$mode"
    printf '  %s\n' "$line"
    [[ $line =~ ^oracle-table\ exp\ rows=([0-9]+)\ modes=4\ mismatches=0$ ]] && ((BASH_REMATCH[1] >= 30)) ||
        die "the C and the table of IEEE 754's flags disagree, or the table is short: $line"
    for test in nearest upward downward toward_zero; do
        grep -qE "^test exp_status_matches_the_table_in_${test}_mode \.\.\. ok$" "$log" || die "exp_status was not held to the table in the $test mode with fma=$mode"
    done
done
while read -r f _; do
    a=$(printf '%s\n' "${digests[@]}" | sed -n "s/^fma $f //p")
    b=$(printf '%s\n' "${digests[@]}" | sed -n "s/^libm $f //p")
    [[ -n $a && $a == "$b" ]] || die "$f: the FMA and libm::fma builds disagree ($a, $b)"
done <tests/oracle/functions.txt
for rounding in "${rounding_modes[@]}"; do
    a=$(printf '%s\n' "${digests[@]}" | sed -n "s/^fma exp-$rounding //p")
    b=$(printf '%s\n' "${digests[@]}" | sed -n "s/^libm exp-$rounding //p")
    [[ -n $a && $a == "$b" ]] || die "exp in the $rounding mode: the FMA and libm::fma builds disagree ($a, $b)"
    a=$(printf '%s\n' "${digests[@]}" | sed -n "s/^fma exp-status-$rounding //p")
    b=$(printf '%s\n' "${digests[@]}" | sed -n "s/^libm exp-status-$rounding //p")
    [[ -n $a && $a == "$b" ]] || die "the flags of exp in the $rounding mode: the FMA and libm::fma builds disagree ($a, $b)"
done
printf '%s\n' "${digests[@]}" >"$out/digests.txt"

# Controls.
control_number=0
# control NAME TEST FILE OLD NEW [MESSAGE [TARGET]]: FILE of a copy of the crate has OLD exactly
# once; with NEW in its place the test (of the integration test TARGET, `oracle` unless given)
# must fail with the harness's message (MESSAGE, "differ from CORE-MATH" unless given).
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
    if run_tests "$dir" '-C target-feature=+fma' "$work/target-fma" "$log" --test "$target" -- --exact "$test"; then
        die "control $name: the check passed on a deliberately wrong crate"
    fi
    keep_log "$log" "$out/controls/$name.txt"
    grep -qxF "test $test ... FAILED" "$log" && grep -qF -- "$message" "$log" ||
        { cat "$log" >&2; die "control $name failed, but not by the comparison in $test"; }
    printf 'control %s fails as it should: %s\n' "$name" "$(grep -m1 -E '^[0-9]+ of [0-9]+ (results|table entries) differ' "$log")"
}

# (a) one table constant, one ulp off.
control atan-table-ulp atan_matches_core_math src/atan/tables.rs b\(0x3f89224e047e368e\) b\(0x3f89224e047e368f\)
control log2-table-ulp log2_matches_core_math src/log2/tables.rs b\(0x3f9ffe3800000000\) b\(0x3f9ffe3800000001\)
control exp-table-ulp exp_matches_core_math src/exp/tables.rs b\(0x3ff02c9a3e778061\) b\(0x3ff02c9a3e778062\)
# (b) one fused multiply-add replaced by a multiplication and an addition.
control atan-split-fma atan_matches_core_math src/atan/mod.rs 'let mut ahhl = fma(ch, xh, -ahhh);' 'let mut ahhl = ch * xh - ahhh;'
control log2-split-fma log2_matches_core_math src/log2/mod.rs 'let dxl = fma(r, tf, -o);' 'let dxl = r * tf - o;'
control exp-split-fma exp_matches_core_math src/exp/mod.rs 'fma(ch, xh, -ahhh)' '(ch * xh - ahhh)'
control acos-table-ulp acos_matches_core_math src/acos/tables.rs b\(0x3ff0055a27e0d033\) b\(0x3ff0055a27e0d034\)
control acos-split-fma acos_matches_core_math src/acos/mod.rs 't = fma(x, x, -b(0x3f80000000000000) * jd);' 't = x * x - b(0x3f80000000000000) * jd;'
control asin-table-ulp asin_matches_core_math src/asin/tables.rs b\(0x3ff0055a27e0d033\) b\(0x3ff0055a27e0d034\)
control asin-split-fma asin_matches_core_math src/asin/mod.rs 't = fma(x, x, -b(0x3f80000000000000) * jd);' 't = x * x - b(0x3f80000000000000) * jd;'
control atan2-table-ulp atan2_matches_core_math src/atan2/tables.rs b\(0x3f8fff555bbb7300\) b\(0x3f8fff555bbb7301\)
control atan2-refine-table-ulp atan2_matches_core_math src/atan2/refine_tables.rs 0xb08498b17b88c39a, 0xb08498b17b88c39b,
control atan2-split-fma atan2_matches_core_math src/atan2/mod.rs 'let zn = fma(-t0, x, y);' 'let zn = -t0 * x + y;'
# (b2) atan2's table of the inputs the C gives up on, bypassed: the port gives up again, which
# the harness reports as unproven against MPFR's result. (The controls of the give-up path itself
# are unit controls below: no known input reaches it through the public functions.)
control atan2-table-bypassed atan2_matches_core_math src/atan2/mod.rs 'known::correctly_rounded(y0, x0, Nearest::MODE)' 'None'
control sinh-table-ulp sinh_matches_core_math src/sinh/tables.rs b\(0x3ff02c9a3e778061\) b\(0x3ff02c9a3e778062\)
control sinh-split-fma sinh_matches_core_math src/sinh/mod.rs 'let mut tl = t0h * t1l + t1h * t0l + fma(t0h, t1h, -th);' 'let mut tl = t0h * t1l + t1h * t0l + (t0h * t1h - th);'
control cosh-table-ulp cosh_matches_core_math src/cosh/tables.rs b\(0x3ff02c9a3e778061\) b\(0x3ff02c9a3e778062\)
control cosh-split-fma cosh_matches_core_math src/cosh/mod.rs 'let mut tl = t0h * t1l + t1h * t0l + fma(t0h, t1h, -th);' 'let mut tl = t0h * t1l + t1h * t0l + (t0h * t1h - th);'
control tanh-table-ulp tanh_matches_core_math src/tanh/tables.rs b\(0x3ff02c9a3e778061\) b\(0x3ff02c9a3e778062\)
control tanh-split-fma tanh_matches_core_math src/tanh/mod.rs 'let mut phh_rest = fma(xh, ch, -phh);' 'let mut phh_rest = xh * ch - phh;'
control atanh-table-ulp atanh_matches_core_math src/atanh/tables.rs b\(0x3feea4b000000000\) b\(0x3feea4b000000001\)
control atanh-refine-table-ulp atanh_matches_core_math src/atanh/refine_tables.rs b\(0x3fd3687a98aac000\) b\(0x3fd3687a98aac001\)
control atanh-split-fma atanh_matches_core_math src/atanh/mod.rs 'let dx = fma(r, tf, -0.5);' 'let dx = r * tf - 0.5;'
control asinh-table-ulp asinh_matches_core_math src/asinh/tables.rs b\(0x3feea4b000000000\) b\(0x3feea4b000000001\)
control asinh-refine-table-ulp asinh_matches_core_math src/asinh/log_tables.rs b\(0x3fc62e42faba0000\) b\(0x3fc62e42faba0001\)
control asinh-split-fma asinh_matches_core_math src/asinh/mod.rs 'let dx = fma(r, tf, -1.0);' 'let dx = r * tf - 1.0;'
control acosh-table-ulp acosh_matches_core_math src/acosh/tables.rs b\(0x3feea4b000000000\) b\(0x3feea4b000000001\)
control acosh-refine-table-ulp acosh_matches_core_math src/acosh/refine_tables.rs b\(0x3fce7f9c11f08000\) b\(0x3fce7f9c11f08001\)
control acosh-split-fma acosh_matches_core_math src/acosh/mod.rs 'let dx = fma(r, tf, -1.0);' 'let dx = r * tf - 1.0;'
control log-table-ulp log_matches_core_math src/log/log_tables.rs 'b(0xbfd615ddb4bec000)' 'b(0xbfd615ddb4bec001)'
control log-accurate-table-ulp log_matches_core_math src/log/dint_log_tables.rs 'd(0xed393b1c22351281' 'd(0xed393b1c22351282'
control log-accurate-inverse-ulp log_matches_core_math src/log/dint_tables.rs 'd(0x8fb823ee08fb823f' 'd(0x8fb823ee08fb8240'
control log-accurate-poly-ulp log_matches_core_math src/log/dint_tables.rs 'd(0xaaaaaaaaaaaaaaaa, 0xaaaaaaaaa5c48b54' 'd(0xaaaaaaaaaaaaaaab, 0xaaaaaaaaa5c48b54'
control log-split-fma log_matches_core_math src/log/mod.rs 'let z = fma(r, y, -1.0); // exact' 'let z = r * y - 1.0;'
control log10-table-ulp log10_matches_core_math src/log10/log_tables.rs 'b(0xbfd615ddb4bec000)' 'b(0xbfd615ddb4bec001)'
control log10-accurate-table-ulp log10_matches_core_math src/log10/dint_log_tables.rs 'd(0xed393b1c22351281' 'd(0xed393b1c22351282'
control log10-accurate-inverse-ulp log10_matches_core_math src/log10/dint_tables.rs 'd(0x8fb823ee08fb823f' 'd(0x8fb823ee08fb8240'
control log10-accurate-constant-ulp log10_matches_core_math src/log10/dint_tables.rs 'd(0xde5bd8a937287195' 'd(0xde5bd8a937287196'
control log10-split-fma log10_matches_core_math src/log10/mod.rs 'let z = fma(r, y, -1.0); // exact' 'let z = r * y - 1.0;'
control erf-table-ulp erf_matches_core_math src/erf/tables_c_2.rs 'b(0xbfc2274b86833f6e)' 'b(0xbfc2274b86833f6f)'
control erf-accurate-table-ulp erf_matches_core_math src/erf/tables_c2_2.rs 'b(0x3fa5a08e85af27e0)' 'b(0x3fa5a08e85af27e1)'
control erf-exception-ulp erf_matches_core_math src/erf/tables_exceptions_1.rs 'b(0x3cecb7727228d5e1)' 'b(0x3cecb7727228d5e2)'
control erf-split-fma erf_matches_core_math src/erf/mod.rs '(hi, fma(a, b, -hi))' '(hi, a * b - hi)'
control erfc-table-ulp erfc_matches_core_math src/erfc/tables_c_2.rs 'b(0x3fefc67bcf2d7b8f' 'b(0x3fefc67bcf2d7b90'
control erfc-accurate-table-ulp erfc_matches_core_math src/erfc/tables_c2_3.rs 'b(0x3fefffff9d446ccc' 'b(0x3fefffff9d446ccd'
control erfc-exp-table-ulp erfc_matches_core_math src/erfc/tables_t1.rs 'b(0x3ff0e3ec32d3d1a2' 'b(0x3ff0e3ec32d3d1a3'
control erfc-exp2-table-ulp erfc_matches_core_math src/erfc/tables_t2.rs 'b(0x3ff003779a95f959' 'b(0x3ff003779a95f95a'
control erfc-asympt-table-ulp erfc_matches_core_math src/erfc/tables_t.rs 'b(0x3fe20dd75041e3fc' 'b(0x3fe20dd75041e3fd'
control erfc-asympt-accurate-table-ulp erfc_matches_core_math src/erfc/tables_tacc.rs 'b(0x3fe20dd7503e730d' 'b(0x3fe20dd7503e730e'
control erfc-exception-positive-ulp erfc_matches_core_math src/erfc/tables_exceptions_positive.rs 'b(0x3fefffffffffffef' 'b(0x3feffffffffffff0'
control erfc-exception-negative-ulp erfc_matches_core_math src/erfc/tables_exceptions_negative.rs 'b(0x3ff000000000000b' 'b(0x3ff000000000000c'
control erfc-exception-asympt-ulp erfc_matches_core_math src/erfc/tables_exceptions_asympt.rs 'b(0x22f5c4d8d179be8c' 'b(0x22f5c4d8d179be8d'
control erfc-split-fma erfc_matches_core_math src/erfc/erf.rs '(hi, fma(a, b, -hi))' '(hi, a * b - hi)'
control erfc-split-fma-exp-accurate erfc_matches_core_math src/erfc/exp_accurate.rs 'let mut yh = fma(-k as f64, LOG2HACC, xh);' 'let mut yh = -k as f64 * LOG2HACC + xh;'
control sin-table-ulp sin_matches_core_math src/sin/tables_u1_2.rs 'b(0x3feed740e7684963)' 'b(0x3feed740e7684964)'
control sin-u2-table-ulp sin_matches_core_math src/sin/tables_u2_2.rs 'b(0x3f8d738ffeab52ec)' 'b(0x3f8d738ffeab52ed)'
control sin-accurate-table-ulp sin_matches_core_math src/sin/accurate_tables.rs '0x0c8fb2f886ec09f3_76a17954b2b7c517' '0x0c8fb2f886ec09f3_76a17954b2c7c517'
control sin-reduction-table-ulp sin_matches_core_math src/sin/tables.rs '0x6dc91b8e909374b8' '0x6dc91b8e909374b9'
control sin-split-fma sin_matches_core_math src/sin/mod.rs '(xh * cl + xl * ch) + fma(xh, ch, -ahhh)' '(xh * cl + xl * ch) + (xh * ch - ahhh)'
control sin-split-fma-reduction sin_matches_core_math src/sin/mod.rs 'let rh = fma(k, PIH, ax);' 'let rh = k * PIH + ax;'
control sin-split-fma-small sin_matches_core_math src/sin/accurate.rs 'let x2l = fma(x, x, -x2h);' 'let x2l = x * x - x2h;'
control cos-table-ulp cos_matches_core_math src/cos/tables_u1_2.rs 'b(0x3feed740e7684963)' 'b(0x3feed740e7684964)'
control cos-u2-table-ulp cos_matches_core_math src/cos/tables_u2_2.rs 'b(0x3f8d738ffeab52ec)' 'b(0x3f8d738ffeab52ed)'
control cos-accurate-table-ulp cos_matches_core_math src/cos/accurate_tables.rs '0xfffffb10b0d19f76_491a703231e0a12e' '0xfffffb10b0d19f76_491a703331e0a12e'
control cos-reduction-table-ulp cos_matches_core_math src/cos/tables.rs '0x6dc91b8e909374b8' '0x6dc91b8e909374b9'
control cos-split-fma cos_matches_core_math src/cos/mod.rs '(xh * cl + xl * ch) + fma(xh, ch, -ahhh)' '(xh * cl + xl * ch) + (xh * ch - ahhh)'
control cos-split-fma-reduction cos_matches_core_math src/cos/mod.rs 'let rh = fma(k, PIH, x);' 'let rh = k * PIH + x;'
control tan-table-ulp tan_matches_core_math src/tan/tables_sc_2.rs 'b(0x3fcdf5164301377a)' 'b(0x3fcdf5164301377b)'
control tan-sin-table-ulp tan_matches_core_math src/tan/tables_s.rs 'd(0x8402702f5b30f2a9, 0xcb07b25a7b0372a7, -1, 0)' 'd(0x8402702f5b30f2aa, 0xcb07b25a7b0372a7, -1, 0)'
control tan-cos-table-ulp tan_matches_core_math src/tan/tables_c.rs 'd(0xf7241712d4edde49, 0xf99107e50d631330, 0, 0)' 'd(0xf7241712d4edde4a, 0xf99107e50d631330, 0, 0)'
control tan-reduction-table-ulp tan_matches_core_math src/tan/tables.rs '0x6dc91b8e909374b8' '0x6dc91b8e909374b9'
control tan-inverse-table-ulp tan_matches_core_math src/tan/dint_tables.rs '0xfd08e5500fd08e56' '0xed08e5500fd08e56'
control tan-psfast-ulp tan_matches_core_math src/tan/tables.rs 'b(0x401921fb54442d18)' 'b(0x401921fb54442d19)'
control tan-pcfast-ulp tan_matches_core_math src/tan/tables.rs 'b(0x3ff0000000000000)' 'b(0x3ff0000000000001)'
control tan-accurate-ps-ulp tan_matches_core_math src/tan/tables.rs 'd(0xc90fdaa22168c234, 0xc4c6628b80dc1cd1, 3, 0)' 'd(0xc90fdaa22168c235, 0xc4c6628b80dc1cd1, 3, 0)'
control tan-accurate-pc-ulp tan_matches_core_math src/tan/tables.rs 'd(0x9de9e64df22ef2d2, 0x56e26cd9808c1949, 5, 1)' 'd(0x9de9e64df22ef2d3, 0x56e26cd9808c1949, 5, 1)'
control tan-exception-ulp tan_matches_core_math src/tan/accurate.rs 'b(0x3e9e000000000151), // 0x1.e000000000151p-22' 'b(0x3e9e000000000152), // 0x1.e000000000151p-22'
control tan-split-fma tan_matches_core_math src/tan/mod.rs '(hi, fma(a, b, -hi))' '(hi, a * b - hi)'
control tan-split-fma-div tan_matches_core_math src/tan/mod.rs 'let eh = fma(ah, -h, bh);' 'let eh = ah * -h + bh;'
control pow-table-ulp pow_matches_core_math src/pow/tables.rs 'b(0x3ff02c9a3e778061)' 'b(0x3ff02c9a3e778062)'
control pow-log-table-ulp pow_matches_core_math src/pow/log_tables.rs 'b(0xbfcc2968558c2000)' 'b(0xbfcc2968558c2001)'
control pow-accurate-t1-ulp pow_matches_core_math src/pow/dint_tables.rs 'd(0x8164d1f3bc030773, 0x7be56527bd14def5, 0, 0x0)' 'd(0x8164d1f3bc030774, 0x7be56527bd14def5, 0, 0x0)'
control pow-accurate-log-ulp pow_matches_core_math src/pow/dint_log_tables.rs 'd(0x914a0fde7bcb2d12, 0x1429ed3aea197a5d, -2, 0x1)' 'd(0x914a0fde7bcb2d13, 0x1429ed3aea197a5d, -2, 0x1)'
control pow-accurate-inverse-ulp pow_matches_core_math src/pow/dint_inverse_tables.rs 'd(0xaa00000000000000, 0x0, 0, 0x0)' 'd(0xaa00000000000001, 0x0, 0, 0x0)'
control pow-last-log2-ulp pow_matches_core_math src/pow/qint_tables.rs '0xc9e3b39803f2f6af,' '0xc9e3b39813f2f6af,'
control pow-last-q3-ulp pow_matches_core_math src/pow/qint_tables.rs 'q(0x8000000000000000, 0x0, 0x0, 0x262ce809, 0, 0x0)' 'q(0x8000000000000000, 0x1000000000, 0x0, 0x262ce809, 0, 0x0)'
control pow-last-inverse-ulp pow_matches_core_math src/pow/qint_inverse_1.rs 'q(0xaf00000000000000, 0x0, 0x0, 0x0, 0, 0x0)' 'q(0xaf00000000000000, 0x10000000, 0x0, 0x0, 0, 0x0)'
control pow-last-log-inv-ulp pow_matches_core_math src/pow/qint_log_inv_1_1.rs '        0xd5b6506cc17a01f1,' '        0xd5b6506cd17a01f1,'
control pow-last-t1-ulp pow_matches_core_math src/pow/qint_t1_1.rs '        0x7be56527bd14def4,' '        0x7be56527cd14def4,'
control pow-exact-low pow_matches_core_math src/pow/exact.rs 'if g_f <= -1075.0 {' 'if g_f <= -1074.0 {'
control pow-exact-value pow_matches_core_math src/pow/exact.rs 'let r = (k * s) as f64;' 'let r = (k * s + 1) as f64;'
control pow-split-fma pow_matches_core_math src/pow/pow_h.rs '(hi, fma(a, b, -hi))' '(hi, a * b - hi)'
control pow-split-fma-exp pow_matches_core_math src/pow/fast.rs 'let zh = fma(LOG2H, -k, rh);' 'let zh = LOG2H * -k + rh;'
control pow-split-fma-log pow_matches_core_math src/pow/fast.rs 'let z = fma(r, t, -1.0); // exact' 'let z = r * t - 1.0;'
# (c) the harness pointed at a function that is not the port.
control exp-wrong-function exp_matches_core_math tests/oracle/cases.rs 'port: Port::One(exp),' 'port: Port::One(libm::exp),'
# (c2) the rounding modes of exp: each mode-dependent operation of the C, made wrong in one
# directed mode, must be caught by exp_with in that mode against the C run under fesetround.
# A rounding helper that moves the wrong way in downward mode.
control rounding-downward-wrong-way exp_downward_matches_core_math_in_its_rounding_mode src/rounding.rs 'RoundingMode::Downward => e < 0.0,' 'RoundingMode::Downward => e > 0.0,'
# Overflow giving infinity downward (the largest finite double), underflow giving zero upward (the
# least subnormal), and 1 + x for tiny x as the plain sum (upward gives the double after 1).
control exp-overflow-downward-infinity exp_downward_matches_core_math_in_its_rounding_mode src/exp/mod.rs 'return overflow::<R>(false);' 'return f64::INFINITY;'
control exp-underflow-upward-zero exp_upward_matches_core_math_in_its_rounding_mode src/exp/mod.rs 'return underflow::<R>(false);' 'return 0.0;'
control exp-tiny-upward-plain-sum exp_upward_matches_core_math_in_its_rounding_mode src/exp/mod.rs 'return round_sum::<R>(1.0, x);' 'return 1.0 + x;'
# The exceptional cases of the accurate path, rounded as a plain sum instead of in the mode.
control exp-database-plain-sum exp_downward_matches_core_math_in_its_rounding_mode src/exp/accurate.rs 'return round_sum::<R>(DB[lo][1], DB[lo][2]);' 'return DB[lo][1] + DB[lo][2];'
# The fused multiply-add emulation, without the low part of the product.
control rounding-fma-without-low-part exp_upward_matches_core_math_in_its_rounding_mode src/rounding.rs 'let v = sum_to_odd(tl, ul);' 'let v = tl;'
# (c3) the exception flags of exp (src/exp/status.rs): each decision made wrong in one mode must be
# caught by the comparison with the flags the C raises under fesetround of that mode. The inexact
# decision (the tiny arguments taken as exact), the underflow decision (the threshold for a tiny
# result moved up, and a zero result taken as not tiny), the overflow decision (the threshold one
# ulp up), invalid dropped for a signaling NaN, and a result that is not exp_with's.
control exp-status-inexact-tiny exp_nearest_status_matches_core_math src/exp/status.rs 'if aix == 0x7ff0_0000_0000_0000 || aix == 0 {' 'if aix == 0x7ff0_0000_0000_0000 || aix <= 0x3c90_0000_0000_0000 {'
control exp-status-underflow-threshold exp_upward_status_matches_core_math src/exp/status.rs '< 0x0010_0000_0000_0000 {' '< 0x0020_0000_0000_0000 {'
control exp-status-underflow-zero-result exp_toward_zero_status_matches_core_math src/exp/status.rs 'if result.to_bits() & (!0u64 >> 1) < 0x0010_0000_0000_0000 {' 'if (1..0x0010_0000_0000_0000).contains(&(result.to_bits() & (!0u64 >> 1))) {'
control exp-status-overflow-threshold exp_downward_status_matches_core_math src/exp/status.rs 'if ix >= 0x4086_2e42_fefa_39f0 && ix >> 63 == 0 {' 'if ix >= 0x4086_2e42_fefa_39f1 && ix >> 63 == 0 {'
control exp-status-invalid-dropped exp_nearest_status_matches_core_math src/exp/status.rs 'if ix & (1 << 51) == 0 {' 'if ix & (1 << 51) == 2 {'
control exp-status-wrong-result exp_upward_status_matches_core_math src/exp/status.rs 'let result = exp_with::<R>(x);' 'let result = exp_with::<crate::Nearest>(x);'
# The table of flags written from IEEE 754 (tests/support/exp_status.txt), wrong in one row: both
# the port's test and the C's comparison with the table must fail.
control exp-status-table-port exp_status_matches_the_table_in_upward_mode tests/support/exp_status.txt 'one-thousand         0x408f400000000000  OX  OX  OX  OX' 'one-thousand         0x408f400000000000  OX  X   OX  OX' "table entries differ from IEEE 754" exp_status
control exp-status-table-c status::core_math_c_raises_the_flags_of_ieee_754_on_the_table tests/support/exp_status.txt 'signaling-nan        0x7ff4000000000000  I   I   I   I' 'signaling-nan        0x7ff4000000000000  I   I   -   I' "table entries differ from IEEE 754"
# A C whose flags are not read (oracle.c's evalf writes none): the table shows it.
flags_dir=$work/control-evalf-flags-dropped
cp -r "$work/crate" "$flags_dir"
sed -i 's|int f = fetestexcept(FE_ALL_EXCEPT);|int f = 0;|' "$flags_dir/tests/oracle/oracle.c"
cmp -s "$flags_dir/tests/oracle/oracle.c" "$work/crate/tests/oracle/oracle.c" && die 'control evalf-flags-dropped changed nothing in oracle.c'
mkdir "$work/flags-dropped"
cc "${cflags[@]}" -Wall -Wextra -Werror -I"$work/oracle" -o "$work/flags-dropped/oracle" "$flags_dir/tests/oracle/oracle.c" "$work"/oracle/*.o -lm
log=$work/logs/control-evalf-flags-dropped.txt
if CORE_MATH_ORACLE=$work/flags-dropped/oracle run_tests "$flags_dir" '-C target-feature=+fma' "$work/target-fma" "$log" \
    --test oracle -- --exact status::core_math_c_raises_the_flags_of_ieee_754_on_the_table; then
    die 'control evalf-flags-dropped: the table test passed although the C'"'"'s flags are not read'
fi
keep_log "$log" "$out/controls/evalf-flags-dropped.txt"
grep -qxF 'test status::core_math_c_raises_the_flags_of_ieee_754_on_the_table ... FAILED' "$log" && grep -qF 'table entries differ from IEEE 754' "$log" ||
    { cat "$log" >&2; die 'control evalf-flags-dropped failed, but not by the table of IEEE 754'"'"'s flags'; }
printf 'control evalf-flags-dropped fails as it should: %s\n' "$(grep -m1 -E '^[0-9]+ of [0-9]+ table entries differ' "$log")"
# (d) the two-argument path of the harness: the arguments swapped.
control atan2-swapped-arguments atan2_matches_core_math tests/oracle/cases.rs 'port: Port::TryTwo(try_atan2, atan2),' 'port: Port::TryTwo(|y, x| try_atan2(x, y), |y, x| atan2(x, y)),'
# (e) the harness of the old design, which read the C's standard output: the
# oracle writes its results there, the harness reads them there, and the chatty
# C's own output lands among them. The chatty-C test must fail.
chatty_dir=$work/control-chatty-stdout
cp -r "$work/crate" "$chatty_dir"
sed -i 's|results = fopen(argv\[argc - 1\], "wb");|results = stdout;|' "$chatty_dir/tests/oracle/oracle.c"
sed -i 's|bits_of(&fs::read(results).unwrap())|bits_of(\&output.stdout)|' "$chatty_dir/tests/oracle/run.rs"
cmp -s "$chatty_dir/tests/oracle/oracle.c" "$work/crate/tests/oracle/oracle.c" && die 'control chatty-stdout changed nothing in oracle.c'
cmp -s "$chatty_dir/tests/oracle/run.rs" "$work/crate/tests/oracle/run.rs" && die 'control chatty-stdout changed nothing in run.rs'
mkdir "$work/chatty-stdout"
cc "${cflags[@]}" -Dexit=oracle_exit -I"$work/chatty" -Wall -Wextra -Werror -o "$work/chatty-stdout/oracle" \
    "$chatty_dir/tests/oracle/oracle.c" "$work/chatty/chatty.o" -lm
log=$work/logs/control-chatty-stdout.txt
if CORE_MATH_CHATTY_ORACLE=$work/chatty-stdout/oracle run_tests "$chatty_dir" '-C target-feature=+fma' "$work/target-fma" "$log" \
    --test oracle -- --exact chatty_c_does_not_disturb_the_results; then
    die 'control chatty-stdout: the chatty-C test passed although the results travel on standard output'
fi
keep_log "$log" "$out/controls/chatty-stdout.txt"
grep -qE '^test chatty_c_does_not_disturb_the_results \.\.\. FAILED$' "$log" || { cat "$log" >&2; die 'control chatty-stdout failed, but not in the chatty-C test'; }
printf 'control chatty-stdout fails as it should: %s\n' "$(grep -m1 -E 'partial word|changed the result|left == right' "$log")"
# (f) unit tests inside the crate, for paths the public functions reach on too few inputs (or none) for the
# oracle to see a mistake: the tables of exceptions of cos and tan, reached only when the fast path gives up on
# their few arguments, and the give-up of pow, which no known input reaches. unit_control NAME TEST FILE OLD NEW:
# FILE of a copy of the crate has OLD exactly once; with NEW in its place the unit test TEST must fail.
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
    if run_tests "$dir" "$flags" "$target" "$log" --lib -- --exact "$test"; then
        die "control $name: the unit test $test passed on a deliberately wrong crate"
    fi
    keep_log "$log" "$out/controls/$name.txt"
    grep -qxF "test $test ... FAILED" "$log" || { cat "$log" >&2; die "control $name failed, but not by the unit test $test"; }
    printf 'control %s fails as it should: %s\n' "$name" "$(grep -m1 -E 'wrongly|left == right| is .*, not ' "$log")"
}
# The rounding helpers against the exact sum and product as integers: a helper that moves the wrong way
# downward, an emulated fused multiply-add without the low part of the product, and a sum rounded to
# odd that is even.
unit_control rounding-helper-wrong-way rounding::tests::sums_round_as_the_exact_sum_does src/rounding.rs 'RoundingMode::Downward => e < 0.0,' 'RoundingMode::Downward => e > 0.0,'
unit_control rounding-fma-without-low-part-unit rounding::tests::fused_multiply_adds_round_as_the_exact_value_does src/rounding.rs 'let v = sum_to_odd(tl, ul);' 'let v = tl;'
unit_control rounding-odd-sum-even rounding::tests::a_sum_rounded_to_odd_is_the_odd_neighbor src/rounding.rs 'if e == 0.0 || s.to_bits() & 1 == 1 {' 'if e == 0.0 || s.to_bits() & 1 == 0 {'
unit_control cos-exception-ulp cos::accurate::tests::exceptions_are_rounded_correctly src/cos/accurate.rs 'b(0x3fefffffffffff70) + b(0x370b56666666666c)' 'b(0x3fefffffffffff71) + b(0x370b56666666666c)'
unit_control tan-exception-unit-ulp tan::accurate::tests::exceptions_are_rounded_correctly src/tan/accurate.rs 'b(0x3eae000000000546), // 0x1.e000000000546p-21' 'b(0x3eae000000000547), // 0x1.e000000000546p-21'
unit_control pow-unproven-unreported pow::tests::the_give_up_returns_the_closest_result src/pow/mod.rs 'Err(qint_tod(&qz))' 'Ok(qint_tod(&qz))'
unit_control pow-unproven-approximation pow::tests::the_give_up_returns_the_closest_result src/pow/mod.rs 'Err(qint_tod(&qz))' 'Err(-qint_tod(&qz))'
# atan2's give-up path, reached directly (bypassing the table): it must report the input, and
# approximate with the C's own conversion (the continuing oracle).
unit_control atan2-unproven-unreported atan2::known::tests::the_give_up_returns_the_continuing_approximation src/atan2/tint.rs 'if undecided { Err(r) }' 'if undecided { Ok(r) }'
unit_control atan2-unproven-approximation atan2::known::tests::the_give_up_returns_the_continuing_approximation src/atan2/tint.rs '{ Err(r) }' '{ Err(-r) }'
# atan2's table, one ulp off, caught by the comparison with MPFR: a nearest result, and a result
# of a directed mode.
unit_control atan2-known-nearest-ulp atan2::known::tests::the_table_matches_mpfr src/atan2/known.rs 'nearest: 0x3d0e000000000026,' 'nearest: 0x3d0e000000000027,'
unit_control atan2-known-directed-ulp atan2::known::tests::the_table_matches_mpfr src/atan2/known.rs 'downward: 0x3d0e000000000025,' 'downward: 0x3d0e000000000024,'
# The inline round_ties_even of builds without SSE4.1 (FMA implies SSE4.1, so
# this control builds for baseline x86-64): without its sign, -0.3 rounds to +0.
unit_control round-ties-even-sign tests::round_ties_even_is_the_standard_librarys src/lib.rs '- b(0x4330000000000000)).copysign(y)' '- b(0x4330000000000000))' baseline
# Nothing in the output may change from one run to the next.
unstable=$(unstable_lines "$out")
[[ -z $unstable ]] || die "these lines of the output would change from one run to the next: $unstable"
printf 'core_math_rs: all comparisons and controls passed\n'
