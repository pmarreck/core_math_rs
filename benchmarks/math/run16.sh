#!/usr/bin/env bash
# The binary16 math benchmark: each ported binary16 function of the core_math_rs
# crate against CORE-MATH's C at the pinned revision, on this host (not in the
# Nix sandbox: a cached derivation is not a measurement). Run it as `./bm16`.
# It is run16.sh's counterpart of run.sh: the same method and the same options
# (see there), with the binary16 functions of tests/support/functions16.rs.
# Usage: run16.sh CRATE_DIR CORE_MATH_SOURCE PERF16_C VENDOR_DIR [options]
#   --json FILE        write the raw samples, CPU sets, CPU model, flags and
#                      digests to FILE (default: core_math_rs-bench16.json)
#   --functions A,B    functions to measure (default: all of them)
#   --samples N        samples per case, at least 9 (default 11)
#   --count N --repeat M   inputs and passes per sample (default 100000, 100)
#   --jobs N           copies of the many-core case (default 12)
#   --rounding A,B     rounding modes to measure, among nearest, upward,
#                      downward and towardzero (default: nearest). The C runs
#                      under fesetround of the mode, built with -frounding-math,
#                      and the Rust calls NAMEf16_with::<mode>.
#   --status           also time NAMEf16_status::<mode> (with --rounding)
#
# C: -O3 -march=x86-64-v3 -ffp-contract=off -fno-fast-math. Rust: opt-level 3
# (codegen-units 1, fat LTO, target-cpu x86-64-v3) and opt-level s. Every case
# checks that C and Rust produce identical digests of the results on the timed
# inputs, and fails otherwise.
set -euo pipefail
[[ -n ${BM_TRACE-} ]] && set -x
crate=$1 core_math=$2 perf_c=$3 vendor=$4
shift 4
json=core_math_rs-bench16.json samples=11 count=100000 repeat=100 jobs=12 cpu=x86-64-v3
roundings=nearest rounding_given=0 status=0 functions=
while (($#)); do
    case $1 in
        --json) json=$2; shift 2 ;;
        --functions) functions=$2; shift 2 ;;
        --samples) samples=$2; shift 2 ;;
        --count) count=$2; shift 2 ;;
        --repeat) repeat=$2; shift 2 ;;
        --jobs) jobs=$2; shift 2 ;;
        --cpu) cpu=$2; shift 2 ;;
        --rounding) roundings=$2; rounding_given=1; shift 2 ;;
        --status) status=1; shift ;;
        *) echo "bm16: unknown option $1" >&2; exit 2 ;;
    esac
done
((samples >= 9)) || { echo 'bm16: at least 9 samples' >&2; exit 2; }
json=$(realpath -m -- "$json")
die() { printf 'bm16: %s\n' "$*" >&2; exit 1; }

# Domains (bits of the low and high end) of CORE-MATH's random_under_test.h.
declare -A domain=(
    [expf16]='c900 4900'
    [logf16]='35e3 4170'
    [log2f16]='35e3 4170'
    [log10f16]='35e3 4170'
    [sinf16]='c248 4248'
    [cosf16]='c248 4248'
    [tanf16]='c248 4248'
    [rsqrtf16]='3c00 4400'
    [sqrtf16]='3c00 4400'
)
# The directory of each function in the C (tests/oracle16/functions.txt).
declare -A dir=()
while read -r f d; do dir[$f]=$d; done <"$crate/tests/oracle16/functions.txt"
[[ -n $functions ]] || functions=$(IFS=,; echo "${!dir[*]}")

work=$(mktemp -d) || exit
trap 'rm -rf -- "$work"' EXIT
export HOME=$work CARGO_HOME=$work/cargo
mkdir -p "$CARGO_HOME"
cat >"$CARGO_HOME/config.toml" <<TOML
[source.crates-io]
replace-with = "vendored"
[source.vendored]
directory = "$vendor"
TOML

IFS=, read -ra names <<<"$functions"
for f in "${names[@]}"; do
    [[ -n ${domain[$f]-} ]] || die "no benchmark domain for $f"
    [[ -n ${dir[$f]-} ]] || die "$f is not in tests/oracle16/functions.txt"
done
IFS=, read -ra rounds <<<"$roundings"
for r in "${rounds[@]}"; do
    case $r in nearest | upward | downward | towardzero) ;; *) die "unknown rounding mode $r" ;; esac
done
((status == 0 || rounding_given == 1)) || die '--status needs --rounding'

# CPUs: one per physical core among those this process may use.
allowed=$(taskset -pc $$ | sed 's/.*: //' | tr -d ' ')
mapfile -t cpus < <(lscpu -p=CPU,CORE | grep -v '^#' | awk -F, -v allowed="$allowed" '
    function ok(c,   n, parts, i, r) { n = split(allowed, parts, ","); for (i = 1; i <= n; i++) { if (split(parts[i], r, "-") == 2) { if (c >= r[1] && c <= r[2]) return 1 } else if (c == parts[i]) return 1 } return 0 }
    ok($1) && !seen[$2]++ { print $1 }')
((${#cpus[@]} >= jobs)) || die "need $jobs distinct physical cores, have ${#cpus[@]} (allowed: $allowed)"
many=$(IFS=,; echo "${cpus[*]:0:jobs}")
one=${cpus[0]}

# C, one program per function, as CORE-MATH's perf builds it.
cflags=(-O3 -march="$cpu" -ffp-contract=off -fno-fast-math)
mkdir "$work/c" "$work/c-rm"
for f in "${names[@]}"; do
    d=$core_math/src/binary16/${dir[$f]}
    cc "${cflags[@]}" -I"$d" -DFUNCTION="cr_$f" -DNAME="\"$f\"" -o "$work/c/$f" "$perf_c" "$d/$f.c" -lm
    ((rounding_given)) && cc "${cflags[@]}" -frounding-math -I"$d" -DFUNCTION="cr_$f" -DNAME="\"$f\"" -o "$work/c-rm/$f" "$perf_c" "$d/$f.c" -lm
done

# Rust, in the two profiles.
build_rust() {
    local name=$1 level=$2
    (cd "$crate" && RUSTFLAGS="-C target-cpu=$cpu" CARGO_PROFILE_RELEASE_OPT_LEVEL=$level \
        CARGO_PROFILE_RELEASE_LTO=fat CARGO_PROFILE_RELEASE_CODEGEN_UNITS=1 CARGO_TARGET_DIR="$work/target-$name" \
        cargo build --offline --frozen --release --features f16 --example perf16) >&2
    cp "$work/target-$name/release/examples/perf16" "$work/rust-$name"
}
build_rust fast 3
build_rust default s

# measure FUNCTION IMPL MODE CPUS ROUNDING: one timing program per CPU, run together;
# prints {cpus, copies: [their JSON lines]}.
measure() {
    local f=$1 impl=$2 mode=$3 set=$4 rounding=$5 cpu out n=0
    local -a pids=() prog args lohi
    case $impl in
        c) prog=("$work/c/$f") ;;
        c-rm) prog=("$work/c-rm/$f") ;;
        rust-fast-status) prog=("$work/rust-fast" "$f"); rounding+=+status ;;
        *) prog=("$work/$impl" "$f") ;;
    esac
    read -ra lohi <<<"${domain[$f]}"
    args=("$mode" "${lohi[@]}" "$count" "$repeat" "$samples" "$rounding")
    out=$(mktemp -d -p "$work")
    for cpu in ${set//,/ }; do
        taskset -c "$cpu" "${prog[@]}" "${args[@]}" >"$out/$n.json" &
        pids+=($!)
        n=$((n + 1))
    done
    wait "${pids[@]}" || die "a timing program failed ($f $impl $mode)"
    jq -s --arg cpus "$set" '{cpus: $cpus, copies: .}' "$out"/*.json
}

: >"$work/cases.jsonl"
impls=(c rust-fast rust-default)
((rounding_given)) && impls+=(c-rm)
((status)) && impls+=(rust-fast-status)
for f in "${names[@]}"; do
    for rounding in "${rounds[@]}"; do
        for config in one many; do
            [[ $config == one ]] && set=$one || set=$many
            for mode in throughput latency; do
                for impl in "${impls[@]}"; do
                    # Outside round-to-nearest the C is only meaningful built with -frounding-math.
                    [[ $rounding != nearest && $impl == c ]] && continue
                    printf 'measuring %s %s %s %s %s (uptime:%s)\n' "$f" "$rounding" "$config" "$mode" "$impl" "$(uptime | sed 's/.*load average//')" >&2
                    measure "$f" "$impl" "$mode" "$set" "$rounding" |
                        jq -c --arg f "$f" --arg config "$config" --arg mode "$mode" --arg impl "$impl" --arg rounding "$rounding" \
                            '{function: $f, rounding: $rounding, config: $config, mode: $mode, impl: $impl} + .' >>"$work/cases.jsonl"
                done
            done
        done
    done
done

# The digests of C and Rust must be identical, in every copy and every case.
jq -s -e '
    group_by([.function, .rounding, .config, .mode]) | all(
        ([.[].copies[].digest] | unique | length) == 1)' "$work/cases.jsonl" >/dev/null ||
    die 'the results of C and Rust differ on the timed inputs'

model=$(lscpu | sed -n 's/^Model name:[[:space:]]*//p')
flags=$(grep -m1 '^flags' /proc/cpuinfo | sed 's/^flags[[:space:]]*:[[:space:]]*//')
load=$(cat /proc/loadavg)
jq -s --arg load "$load" --arg uptime "$(uptime)" --arg model "$model" --arg flags "$flags" --arg one "$one" --arg many "$many" \
    --arg count "$count" --arg repeat "$repeat" --arg kernel "$(uname -sr)" --arg cpu "$cpu" '
    def med: sort | if length % 2 == 1 then .[length / 2 | floor] else (.[length / 2 - 1] + .[length / 2]) / 2 end;
    {host: {cpu_model: $model, cpu_flags: $flags, kernel: $kernel, loadavg_at_end: $load, uptime_at_end: $uptime},
     cpu_sets: {one: $one, many: $many},
     inputs: {count: ($count | tonumber), repeat: ($repeat | tonumber), seed: "0x434f52454d415448 (splitmix64)"},
     build: {c: "-O3 -march=\($cpu) -ffp-contract=off -fno-fast-math (c-rm: and -frounding-math)",
             rust_fast: "opt-level=3 codegen-units=1 lto=fat -C target-cpu=\($cpu)",
             rust_default: "opt-level=s codegen-units=1 lto=fat -C target-cpu=\($cpu)"},
     cases: map(. + {
        digest: .copies[0].digest,
        per_sample_ns: ([.copies[].samples_ns] | transpose | map(add / length))
     } | . + {median_ns: (.per_sample_ns | med), min_ns: (.per_sample_ns | min), max_ns: (.per_sample_ns | max)})}' \
    "$work/cases.jsonl" >"$json"

echo
echo "CPU: $model"
echo "1 core: cpu $one; $jobs cores: cpus $many (per-call ns, median of $samples samples; spread = (max-min)/median)"
jq -r '
    [.cases[] | {function, rounding, config, mode, impl, median_ns, spread: ((.max_ns - .min_ns) / .median_ns * 100)}] |
    group_by([.config, .mode, .rounding, .function]) |
    (["config", "mode", "rounding", "function", "C_ns", "C_rm_ns", "Rust_fast_ns", "ratio", "Rust_default_ns", "ratio", "status_ns", "status/fast", "spread_%_C/fast/default"] | @tsv),
    (.[] | . as $g | ($g | map({(.impl): .}) | add) as $m |
     ($m["c-rm"] // null) as $rm | ($m.c // $rm) as $ref |
     def r: . * 100 | round / 100;
     [$g[0].config, $g[0].mode, $g[0].rounding, $g[0].function,
      ($m.c.median_ns // "-" | if type == "number" then r else . end),
      ($rm.median_ns // "-" | if type == "number" then r else . end),
      ($m["rust-fast"].median_ns | r), ($m["rust-fast"].median_ns / $ref.median_ns | r),
      ($m["rust-default"].median_ns | r), ($m["rust-default"].median_ns / $ref.median_ns | r),
      ($m["rust-fast-status"].median_ns // "-" | if type == "number" then r else . end),
      (if $m["rust-fast-status"] then ($m["rust-fast-status"].median_ns / $m["rust-fast"].median_ns | r) else "-" end),
      "\($ref.spread | round)/\($m["rust-fast"].spread | round)/\($m["rust-default"].spread | round)"] | @tsv)' "$json" | column -t -s $'\t'
echo "raw samples, CPU sets, flags and digests: $json"
