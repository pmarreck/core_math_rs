# Use one allowed logical CPU per physical core. taskset can compress
# 25,29,33 to 25-33:4. Binding a worker to 26 would silently widen the
# inherited mask, so reject unknown list syntax before starting workers.
benchmark_cpus() {
    local list
    list=$(LC_ALL=C taskset -pc "$$") || return 1
    local allowed=${list##*: }
    [[ $1 =~ ^[1-9][0-9]*$ ]] || { echo "invalid job count: $1" >&2; return 1; }
    lscpu -p=CPU,CORE | awk -F, -v allowed="$allowed" -v jobs="$1" '
        BEGIN {
            n = split(allowed, parts, ",")
            for (i = 1; i <= n; i++) {
                if (parts[i] !~ /^[0-9]+(-[0-9]+(:[1-9][0-9]*)?)?$/) exit 1
                fields = split(parts[i], r, /[-:]/)
                lo[i] = r[1]+0
                hi[i] = fields > 1 ? r[2]+0 : lo[i]
                step[i] = fields > 2 ? r[3]+0 : 1
                if (lo[i] > hi[i]) exit 1
            }
        }
        function permitted(cpu, i) {
            for (i = 1; i <= n; i++)
                if (cpu >= lo[i] && cpu <= hi[i] && (cpu-lo[i]) % step[i] == 0)
                    return 1
            return 0
        }
        /^#/ { next }
        $1 ~ /^[0-9]+$/ && $2 ~ /^[0-9]+$/ && permitted($1) && !seen[$2]++ {
            if (++count <= jobs) chosen = chosen (count == 1 ? "" : ",") $1
        }
        END {
            if (count < jobs) exit 1
            print chosen
        }
    ' || { echo "cannot select $1 distinct physical cores (allowed: $allowed)" >&2; return 1; }
}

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
    # wait with several arguments only reports the last child's status.
    local pid failed=0
    for pid in "${pids[@]}"; do
        wait "$pid" || failed=1
    done
    ((failed == 0)) || die "a timing program failed ($f $impl $mode)"
    jq -en --arg cpus "$set" --argjson n "$n" --argjson samples "$samples" \
        --argjson count "$count" --argjson repeat "$repeat" --arg f "$f" --arg mode "$mode" '
        [inputs | {file: input_filename, data: .}] |
        if length == $n and (unique_by(.file) | length) == $n and all(.[].data;
            .function == $f and .mode == $mode and .count == $count and .repeat == $repeat
            and (.digest | test("^[0-9a-f]{16}$"))
            and (.samples_ns | type == "array" and length == $samples
                 and all(.[]; type == "number" and isfinite and . > 0)))
        then {cpus: $cpus, copies: map(.data)}
        else error("incomplete timing results") end' "$out"/*.json
}
