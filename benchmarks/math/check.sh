#!/usr/bin/env bash
# Check timing and result collection without measuring performance in Nix.
set -euo pipefail
crate=$1 core=$2
work=$PWD
source "$crate/benchmarks/math/measure.sh"
die() { echo "$*" >&2; exit 1; }
# Reproduce two sparse masks from real runs. Use a fixed topology so
# the test also runs in sandboxes with one core or an unrestricted mask.
(
    taskset() { echo "pid 123's current affinity list: $mask"; }
    lscpu() {
        echo '# CPU,Core'
        awk 'BEGIN { for (i=0; i<128; i++) print i "," i%64 }'
    }
    mask=11,23,25-33:4,35,41,44,45,47,56,58
    [[ $(benchmark_cpus 12) == 11,23,25,29,33,35,41,44,45,47,56,58 ]]
    mask=1,20,23,25,26,28,29,31,36,59-63:2
    [[ $(benchmark_cpus 12) == 1,20,23,25,26,28,29,31,36,59,61,63 ]]
    mask=0-2,64-68
    [[ $(benchmark_cpus 4) == 0,1,2,67 ]]
    for mask in 0,64 2-8:0 4-2 1-3:bad; do
        if benchmark_cpus 2 > bad-cpus; then die "accepted affinity $mask"; fi
        test ! -s bad-cpus
    done
)
declare -A domain=([log]='3fd78b56362cef38 4005bf0a8b145769')
count=4096 repeat=2 samples=9
mkdir -p c-rm "$out"
cc -O3 -ffp-contract=off -fno-fast-math -frounding-math -DFUNCTION=cr_log '-DNAME="log"' \
    "$crate/benchmarks/math/perf.c" "$core/src/binary64/log/log.c" -lm -o c-rm/log
(
    cd "$crate"
    cargo test --offline --frozen --example perf
    cargo build --offline --frozen --example perf
)
cp "$CARGO_TARGET_DIR/debug/examples/perf" rust-fast
# No affinity assumption in the sandbox. Run the real timing programs
# first, then fail or truncate individual workers in both launch positions.
taskset() {
    local cpu=$2
    shift 2
    if [[ $cpu == "${broken-}" ]]; then
        case $fault in
            error) return 27 ;;
            empty) return 0 ;;
            duplicate) "$@" ;;
            short) "$@" | jq '.samples_ns |= .[1:]'; return ;;
        esac
    fi
    "$@"
}
for mode in throughput latency; do
    for impl in c-rm rust-fast; do
        measure log "$impl" "$mode" 0,1 upward > "$impl.json"
    done
    jq -se 'length == 2 and all(.[]; .copies | length == 2)
        and ([.[].copies[].digest] | unique | length == 1)' c-rm.json rust-fast.json
done
for fault in error empty duplicate short; do
    for broken in 0 1; do
        if (measure log c-rm throughput 0,1 upward) > bad.json 2> reason; then
            die "worker $broken $fault went undetected"
        fi
        test ! -s bad.json
        if [[ $fault == error ]]; then
            grep -F 'a timing program failed' reason
        else
            grep -F 'incomplete timing results' reason
        fi
    done
done
echo 'Thread CPU clock, C/Rust digests and worker failure controls passed' > "$out/benchmark.txt"
