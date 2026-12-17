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
