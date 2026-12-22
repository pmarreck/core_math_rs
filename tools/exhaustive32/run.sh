#!/usr/bin/env bash
# The exhaustive campaign of the binary32 functions: every one of the 2^32 inputs
# of each function, in each of the four rounding modes, with the result and the
# five exception flags, compared with CORE-MATH's C. It is not part of ./test
# (the C and the port each take minutes of one core per function and mode); the
# results supplement exact emulation or a proof (docs/plan_context/binary32.md).
#
# Usage: tools/exhaustive32/run.sh [--functions "expf logf sinf"] [--modes "nearest ..."]
#                                  [--threads N] [--chunks-per-job N] OUT_DIR
#
# The inputs are 256 chunks of 2^24. The C (tests/oracle32/oracle32.c, built by
# tests/core-math/oracle-build.sh, which this script sources) and the port
# (examples/exhaustive32.rs, built twice: with the hardware fused multiply-add
# and with libm::fma) each print one line per chunk: a FNV-1a digest of the
# results (every NaN counted as one) and flags of its inputs in order, the number
# of NaN results and the number of inputs that raised each flag. The outputs
# must be equal line for line. For a chunk where they differ, the C's results
# are dumped and the inputs that differ are listed with MPFR's verdict
# (tests/mpfr/univariate32.c): `c-wrong` where the port is MPFR's, `port-wrong`
# where the C is, `both-wrong` where neither. The summary prints, per function
# and mode, the counts and the sha256 of the 256 lines of digests, to be
# recorded with the report. The port also checks the NaN rule of src/nan.rs on
# every NaN result (`rule=`, which must be 0).
#
# Run at nice 19 and idle I/O, with at most --threads processes at once
# (default 8, at most 16 by day).
set -uo pipefail
tree=$(cd -- "$(dirname -- "$0")/../.." && pwd)
# The arguments are read after this: the shell of the flake keeps them whole.
if [[ -z ${IN_NIX_SHELL:-} ]]; then exec nix develop "$tree" -c "$0" "$@"; fi
core_math=${CORE_MATH_SRC:?run in the project Nix development shell}
functions="expf logf sinf" modes="nearest upward downward towardzero" threads=8 per_job=4
while (($#)); do
    case $1 in
        --functions) functions=$2; shift 2 ;;
        --modes) modes=$2; shift 2 ;;
        --threads) threads=$2; shift 2 ;;
        --chunks-per-job) per_job=$2; shift 2 ;;
        -*) echo "run.sh: unknown option $1" >&2; exit 2 ;;
        *) break ;;
    esac
done
out=${1:?usage: run.sh [options] OUT_DIR}
((threads >= 1 && threads <= 16)) || { echo 'run.sh: between 1 and 16 threads' >&2; exit 2; }
mkdir -p "$out"
out=$(cd -- "$out" && pwd)
die() { printf 'exhaustive32: %s\n' "$*" >&2; exit 1; }
log() { printf '%s %s\n' "$(date '+%F %T')" "$*" | tee -a "$out/log.txt"; }
low() { nice -n 19 ionice -c 3 "$@"; }

# The oracles and the MPFR programs, built as the check builds them.
work=$out/oracles
if [[ ! -x $work/oracle32/oracle32 ]]; then
    [[ ! -e $work ]] || die "$work is incomplete; move it aside"
    mkdir -p "$work"
    (
        set -e
        cd "$tree"
        # shellcheck disable=SC1091
        source tests/core-math/oracle-build.sh
    ) >"$out/oracle-build.log" 2>&1 || { cat "$out/oracle-build.log" >&2; die 'the oracles did not build'; }
fi
oracle=$work/oracle32/oracle32

# The port, with the hardware fused multiply-add and with libm::fma.
cd "$tree" || exit 1
build() { # BUILD FLAGS
    RUSTFLAGS="-C overflow-checks=on $2" CARGO_TARGET_DIR=$out/target-$1 low cargo build -j 8 --offline --frozen --release --example exhaustive32 >"$out/build-$1.log" 2>&1 ||
        { cat "$out/build-$1.log" >&2; die "the $1 build failed"; }
}
build fma '-C target-feature=+fma'
build libm ''
declare -A program=([c]=$oracle [fma]=$out/target-fma/release/examples/exhaustive32 [libm]=$out/target-libm/release/examples/exhaustive32)

# digests IMPL FUNCTION MODE: runs the program in jobs of per_job chunks, threads at a time, and
# collects the lines in order in digests/IMPL-FUNCTION-MODE.txt.
digests() {
    local impl=$1 f=$2 m=$3 first dir=$out/parts/$1-$2-$3 file=$out/digests/$1-$2-$3.txt
    mkdir -p "$dir" "$out/digests"
    for ((first = 0; first < 256; first += per_job)); do
        echo "${program[$impl]} $m $f $first $((first + per_job - 1)) $dir/part-$(printf %03d "$first").txt"
    done | xargs -P "$threads" -L 1 bash -c 'nice -n 19 ionice -c 3 "$1" digest "$2" "$3" "$4" "$5" >"$6"' _ ||
        die "a job of $impl $f $m failed"
    cat "$dir"/part-*.txt | sort -k4,4n >"$file"
    [[ $(wc -l <"$file") == 256 ]] || die "$file does not have 256 lines"
}

summary=$out/summary.txt
: >"$summary"
status=0
for f in $functions; do
    for m in $modes; do
        log "$f $m: C"
        digests c "$f" "$m"
        for impl in fma libm; do
            log "$f $m: port ($impl)"
            digests "$impl" "$f" "$m"
        done
        c_file=$out/digests/c-$f-$m.txt
        sum=$(sha256sum <"$c_file" | cut -d' ' -f1)
        totals=$(awk '{ split($6, a, "="); nan += a[2]; split($7, b, "="); split(b[2], c, ","); for (k = 1; k <= 5; k++) flag[k] += c[k] } END { printf "nan=%d invalid=%d divide_by_zero=%d overflow=%d underflow=%d inexact=%d", nan, flag[1], flag[2], flag[3], flag[4], flag[5] }' "$c_file")
        for impl in fma libm; do
            p_file=$out/digests/$impl-$f-$m.txt
            rule=$(awk '{ split($8, r, "="); n += r[2] } END { print n + 0 }' "$p_file")
            differing=$(paste -d'\n' <(cut -d' ' -f1-7 "$c_file") <(cut -d' ' -f1-7 "$p_file") | awk 'NR % 2 == 1 { c = $0; next } $0 != c { n++ } END { print n + 0 }')
            printf '%s %s %s: inputs=4294967296 chunks=256 chunks_differing=%s nan_rule_violations=%s c_digest_sha256=%s %s\n' \
                "$f" "$m" "$impl" "$differing" "$rule" "$sum" "$totals" | tee -a "$summary"
            ((differing == 0 && rule == 0)) || status=1
            # The inputs that differ, with MPFR's verdict.
            if ((differing > 0)); then
                diffs=$out/differences/$impl-$f-$m.txt
                mkdir -p "$out/differences" "$out/dump"
                : >"$diffs"
                while read -r chunk; do
                    low "$oracle" dump "$m" "$f" "$chunk" "$out/dump/chunk.bin" || die 'the C dump failed'
                    low "${program[$impl]}" diff "$m" "$f" "$chunk" "$out/dump/chunk.bin" "$work/mpfr/$f" >>"$diffs"
                done < <(paste -d'\n' <(cut -d' ' -f1-7 "$c_file") <(cut -d' ' -f1-7 "$p_file") | awk 'NR % 2 == 1 { c = $0; next } $0 != c { split(c, w, " "); print w[4] }')
                tail -n 3 "$diffs"
                grep -h '^diffs ' "$diffs" | tee -a "$summary"
            fi
        done
        # The two builds must agree with each other too (they are both equal to the C, or listed above).
        cmp -s "$out/digests/fma-$f-$m.txt" "$out/digests/libm-$f-$m.txt" || { log "$f $m: the fma and libm builds differ"; status=1; }
    done
done
log "done, status=$status"
exit "$status"
