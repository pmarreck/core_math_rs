#!/usr/bin/env bash
# The math benchmark: each ported function of the core_math_rs crate against
# CORE-MATH's C at the pinned revision, on this host (not in the Nix sandbox:
# a cached derivation is not a measurement). Run it as ./bm.
# Usage: run.sh CRATE_DIR CORE_MATH_SOURCE PERF_C VENDOR_DIR [options]
#   --json FILE        write the raw samples, CPU sets, CPU model, flags and
#                      digests to FILE (default: core_math_rs-bench.json)
#   --functions A,B    functions to measure (default: all)
#   --samples N        samples per case, at least 9 (default 11)
#   --count N --repeat M   inputs and passes per sample (default 100000, 100;
#                      CORE-MATH's perf.sh uses 100000 and 500)
#   --jobs N           copies of the many-core case (default 12)
#   --rounding A,B     rounding modes to measure, among nearest, upward,
#                      downward and towardzero (default: nearest; the others
#                      for the functions of tests/support/functions.rs, the
#                      registry of those with rounding modes, only). The C runs under fesetround of the mode,
#                      built with -frounding-math (as the oracle builds it:
#                      without the flag GCC folds constants for round-to-nearest
#                      and the C's results are wrong in another mode), and the
#                      Rust calls NAME_with::<mode>. With this option the C is
#                      also built without that flag ("c") and the table shows
#                      both ("c-rm" is the one with it); the reference of a
#                      ratio is c-rm in a directed mode and c at nearest.
#   --status           also time NAME_status::<mode> (the registry's functions only, with --rounding)
#
# The method is CORE-MATH's perf.sh: fixed-seed random inputs of a function's
# usual domain generated before timing (src/generic/NAME/random_under_test.h),
# reciprocal throughput (independent calls) and latency (each call's input
# depends on the previous result, accu = f(x + 0 * accu)), after a warm-up.
# C: -O3 -march=x86-64-v3 -ffp-contract=off -fno-fast-math. Rust: opt-level 3
# (codegen-units 1, fat LTO, target-cpu x86-64-v3) and opt-level s (the same
# otherwise; ExNative's default profile for the programs it builds).
# --cpu LEVEL builds both for another x86-64 level instead of x86-64-v3; at
# x86-64 (no FMA instruction) the Rust calls libm::fma, a software fused
# multiply-add, and the C calls the C library's fma.
# Every case checks that C and Rust produce identical digests of the results
# on the timed inputs, and fails otherwise.
set -euo pipefail
[[ -n ${BM_TRACE-} ]] && set -x
crate=$1 core_math=$2 perf_c=$3 vendor=$4
shift 4
json=core_math_rs-bench.json functions=acos,asin,atan,atan2,exp,log2,sinh,cosh,tanh,atanh,asinh,acosh,log,log10,erf,erfc,sin,cos,tan,pow samples=11 count=100000 repeat=100 jobs=12 cpu=x86-64-v3
roundings=nearest rounding_given=0 status=0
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
        *) echo "bm: unknown option $1" >&2; exit 2 ;;
    esac
done
((samples >= 9)) || { echo 'bm: at least 9 samples' >&2; exit 2; }
json=$(realpath -m -- "$json")
die() { printf 'bm: %s\n' "$*" >&2; exit 1; }

# Domains (bits of the low and high end) of CORE-MATH's random_under_test.h; a
# function of two arguments has two (the first and the second argument).
declare -A domain=(
    [acos]='bff0000000000000 3ff0000000000000'
    [asin]='bff0000000000000 3ff0000000000000'
    [atan]='c024000000000000 4024000000000000'
    [atan2]='c024000000000000 4024000000000000 c024000000000000 4024000000000000'
    [exp]='c024000000000000 4024000000000000'
    [exp2]='c024000000000000 4024000000000000'
    [exp10]='c024000000000000 4024000000000000'
    [expm1]='bfe0000000000000 3fe0000000000000'
    [sinh]='c024000000000000 4024000000000000'
    [cosh]='c024000000000000 4024000000000000'
    [tanh]='c010000000000000 4010000000000000'
    [atanh]='bff0000000000000 3ff0000000000000'
    [asinh]='c024000000000000 4024000000000000'
    [acosh]='3ff0000000000000 4035000000000000'
    [log]='3fd78b56362cef38 4005bf0a8b145769'
    [log10]='3fd78b56362cef38 4005bf0a8b145769'
    [erf]='c010a3d70a3d70a4 4010a3d70a3d70a4'
    [erfc]='c014000000000000 4014000000000000'
    [sin]='c00921fb54442d18 400921fb54442d18'
    [cos]='c00921fb54442d18 400921fb54442d18'
    [tan]='c00921fb54442d18 400921fb54442d18'
    [pow]='0000000000000000 4018000000000000 c028000000000000 c018000000000000'
    [sinpi]='c010000000000000 4010000000000000'
    [cospi]='c010000000000000 4010000000000000'
    [tanpi]='c010000000000000 4010000000000000'
    [atanpi]='c024000000000000 4024000000000000'
    [asinpi]='bff0000000000000 3ff0000000000000'
    [acospi]='bff0000000000000 3ff0000000000000'
    [atan2pi]='c024000000000000 4024000000000000 c024000000000000 4024000000000000'
    [hypot]='c024000000000000 4024000000000000 c024000000000000 4024000000000000'
    [exp2m1]='c024000000000000 4024000000000000'
    [exp10m1]='c024000000000000 4024000000000000'
    [sincos]='c00921fb54442d18 400921fb54442d18'
    [tgamma]='c034000000000000 4034000000000000'
    [lgamma]='c034000000000000 4034000000000000'
    [log2]='3fd78b56362cef38 4005bf0a8b145769'
    [cbrt]='c024000000000000 4024000000000000'
    [rsqrt]='3ff0000000000000 4010000000000000'
    [log1p]='bfd92e9a0720d3ec 3fe4c2531c3c0d38'
    [log2p1]='bfd92e9a0720d3ec 3fe4c2531c3c0d38'
    [log10p1]='bfd92e9a0720d3ec 3fe4c2531c3c0d38'
)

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
for f in "${names[@]}"; do [[ -n ${domain[$f]-} ]] || die "no benchmark domain for $f"; done
# The functions that take a rounding mode: the lines `NAME: ...;` of the registry
# (also read by the oracle and by examples/perf.rs), so registering a function
# there is all it takes to benchmark it in every mode.
mapfile -t with_modes < <(sed -n 's/^ *\([a-z][a-z0-9_]*\): [A-Z][A-Za-z]*(.*;$/\1/p' "$crate/tests/support/functions.rs")
((${#with_modes[@]} > 0)) || die "no function with rounding modes in $crate/tests/support/functions.rs"
only_with_modes() {
    local f
    for f in "${names[@]}"; do
        [[ " ${with_modes[*]} " == *" $f "* ]] || die "$1: only $(IFS=,; echo "${with_modes[*]}") take one, not $f"
    done
}
IFS=, read -ra rounds <<<"$roundings"
for r in "${rounds[@]}"; do
    case $r in
        nearest) ;;
        upward | downward | towardzero) only_with_modes "rounding mode $r" ;;
        *) die "unknown rounding mode $r" ;;
    esac
done
((status == 0 || rounding_given == 1)) || die '--status needs --rounding'
((status == 0)) || only_with_modes '--status'

# CPUs: one per physical core among those this process may use.
allowed=$(taskset -pc $$ | sed 's/.*: //' | tr -d ' ')
mapfile -t cpus < <(lscpu -p=CPU,CORE | grep -v '^#' | awk -F, -v allowed="$allowed" '
    function ok(c,   n, parts, i, r) { n = split(allowed, parts, ","); for (i = 1; i <= n; i++) { if (split(parts[i], r, "-") == 2) { if (c >= r[1] && c <= r[2]) return 1 } else if (c == parts[i]) return 1 } return 0 }
    ok($1) && !seen[$2]++ { print $1 }')
((${#cpus[@]} >= jobs)) || die "need $jobs distinct physical cores, have ${#cpus[@]} (allowed: $allowed)"
many=$(IFS=,; echo "${cpus[*]:0:jobs}")
one=${cpus[0]}

# A function with two results through pointers (marked 1P in the oracle's table of functions) is
# timed through its sum (-DPAIR in perf.c).
pair_flag() { awk -v f="$1" '$1 == f && $2 == "1P" { print "-DPAIR" }' "$crate/tests/oracle/functions.txt"; }

# C, one program per function, as CORE-MATH's perf builds it.
cflags=(-O3 -march="$cpu" -ffp-contract=off -fno-fast-math)
mkdir "$work/c"
for f in "${names[@]}"; do
    read -ra lohi <<<"${domain[$f]}"
    cc "${cflags[@]}" -I"$core_math/src/binary64/$f" -DFUNCTION="cr_$f" -DNAME="\"$f\"" -DARITY=$((${#lohi[@]} / 2)) $(pair_flag "$f") \
        -o "$work/c/$f" "$perf_c" "$core_math/src/binary64/$f/$f.c" -lm
done
# With -frounding-math, for the C under fesetround.
if ((rounding_given)); then
    mkdir "$work/c-rm"
    for f in "${names[@]}"; do
        read -ra lohi <<<"${domain[$f]}"
        cc "${cflags[@]}" -frounding-math -I"$core_math/src/binary64/$f" -DFUNCTION="cr_$f" -DNAME="\"$f\"" -DARITY=$((${#lohi[@]} / 2)) $(pair_flag "$f") \
            -o "$work/c-rm/$f" "$perf_c" "$core_math/src/binary64/$f/$f.c" -lm
    done
fi

# Rust, in the two profiles.
build_rust() {
    local name=$1 level=$2
    (cd "$crate" && RUSTFLAGS="-C target-cpu=$cpu" CARGO_PROFILE_RELEASE_OPT_LEVEL=$level \
        CARGO_PROFILE_RELEASE_LTO=fat CARGO_PROFILE_RELEASE_CODEGEN_UNITS=1 CARGO_TARGET_DIR="$work/target-$name" \
        cargo build --offline --frozen --release --example perf) >&2
    cp "$work/target-$name/release/examples/perf" "$work/rust-$name"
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
