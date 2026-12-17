#!/usr/bin/env bash
# vectors.sh OUT_DIR FAMILY VECTORS MODE=LEMMA...: the vectors of one family
# (tests/proofs/vectors/FAMILY.txt, whose text is the file VECTORS) against
# its lemmas, one for each mode a line can have: the directed modes for the
# lemmas FAMILY_MODE.smt2, or "any" for a lemma of no mode, FAMILY.smt2.
#
# A line is the mode, the arguments' bits, and the values the Rust code
# computes on them (NAME=VALUE), which src/proof_vectors.rs holds to the
# code. For each line, the lemma's definitions (the part before "; claim")
# with the arguments fixed and the negation of the values must be unsat in
# both solvers, so that every value the lemma's definitions give there is the
# code's; and with the values themselves, sat, so that they give one (a check
# no input can pass by having been dropped from the definitions). Each is an
# incremental file per lemma: push, assert, check, pop. A line gives every
# argument of the lemma, the constants form.lua names (which also checks the
# lemma's form); its helpers are bound by its definitions.
#
# Control: the first line with a value of 16 hex digits, that value's last
# bit flipped, must be refuted (sat) by both solvers, so that the check can
# see a lemma that computes something else than the code.
#
# Writes OUT_DIR/vectors.txt (a line per lemma) and OUT_DIR/control.txt.
source "$(dirname "$0")/solve.sh"
out=$1 family=$2 vectors=$3
shift 3
mkdir -p "$out"
declare -A lemmas=()
for pair in "$@"; do lemmas[${pair%%=*}]=${pair#*=}; done
((${#lemmas[@]} > 0)) || die "vectors $family: no lemma"

# expectation VALUE...: the values as an SMT-LIB conjunction
expectation() {
    local term value conjunction=""
    for pair in "$@"; do
        term=${pair%%=*} value=${pair#*=}
        case $value in
            true) conjunction+=" $term" ;;
            false) conjunction+=" (not $term)" ;;
            # a NaN: SMT-LIB has one, and the code's NaN bits are not part of any claim
            nan) conjunction+=" (fp.isNaN $term)" ;;
            *) conjunction+=" (= $term ((_ to_fp 11 53) #x$value))" ;;
        esac
    done
    printf '(and true%s)' "$conjunction"
}

# key MODE: the lemma's name
key() { if [[ $1 == any ]]; then printf '%s' "$family"; else printf '%s_%s' "$family" "$1"; fi; }

# split FIELDS: the arguments (words without '=') into arguments, the values
# into values
split() {
    local word
    arguments=() values=()
    for word in $1; do
        if [[ $word == *=* ]]; then values+=("$word"); else arguments+=("$word"); fi
    done
}

# names_of LEMMA: the lemma's arguments, in order, into names
names_of() {
    local parts
    parts=$(luajit "$(dirname "$0")/form.lua" "$1") || die "vectors $family: a lemma not in the form form.lua checks"
    read -ra names <<<"$(sed -n 's/^arguments //p' <<<"$parts")"
}

# fix: an assertion fixing each argument of names
fix() {
    local i
    ((${#arguments[@]} == ${#names[@]})) ||
        die "vectors $family: ${#arguments[@]} arguments for the ${#names[@]} arguments of a lemma (${names[*]})"
    for i in "${!arguments[@]}"; do
        printf '(assert (= %s #x%s))\n' "${names[$i]}" "${arguments[$i]}"
    done
}

declare -A counts=()
queries=() witnesses=()
seen=0
for mode in $(printf '%s\n' "${!lemmas[@]}" | sort); do
    lemma=${lemmas[$mode]}
    query=$work/$(key "$mode").smt2
    definitions "$lemma" >"$query"
    cp "$query" "$query.witness.smt2"
    names_of "$lemma"
    count=0
    while read -r line_mode fields; do
        [[ $line_mode == "$mode" ]] || continue
        split "$fields"
        { printf '(push 1)\n'; fix; printf '(assert (not %s))\n(check-sat)\n(pop 1)\n' "$(expectation "${values[@]}")"; } >>"$query"
        { printf '(push 1)\n'; fix; printf '(assert %s)\n(check-sat)\n(pop 1)\n' "$(expectation "${values[@]}")"; } >>"$query.witness.smt2"
        count=$((count + 1))
    done < <(grep -v '^#' "$vectors")
    ((count > 0)) || die "vectors $family: no line in mode $mode"
    counts[$mode]=$count
    seen=$((seen + count))
    queries+=("$query")
    witnesses+=("$query.witness.smt2")
done
# Every line is of a mode with a lemma.
[[ $seen == $(grep -vc '^#' "$vectors") ]] || die "vectors $family: a line of a mode without a lemma (${!lemmas[*]} only)"

# The control: the first line with a value of 16 hex digits, altered.
read -r control_mode control_fields < <(grep -v '^#' "$vectors" | grep -m1 -E '=[0-9a-f]{16}( |$)')
[[ -n ${lemmas[$control_mode]:-} ]] || die "vectors $family: no lemma for the control's mode $control_mode"
split "$control_fields"
altered="" pairs=()
for pair in "${values[@]}"; do
    term=${pair%%=*} value=${pair#*=}
    if [[ -z $altered && $value =~ ^[0-9a-f]{16}$ ]]; then
        value=$(printf '%016x' $((0x$value ^ 1)))
        altered=$term
    fi
    pairs+=("$term=$value")
done
control=$work/control.smt2
{
    definitions "${lemmas[$control_mode]}"
    names_of "${lemmas[$control_mode]}"
    fix
    printf '(assert (not %s))\n(check-sat)\n' "$(expectation "${pairs[@]}")"
} >"$control"

solve_all "${queries[@]}" "${witnesses[@]}" "$control"
for mode in $(printf '%s\n' "${!counts[@]}" | sort); do
    query=$work/$(key "$mode").smt2
    for solver in $(solvers_of "$query"); do
        answers=$(grep -c '^unsat$' "$query.$solver" || true)
        others=$(grep -vc '^unsat$' "$query.$solver" || true)
        [[ $answers == "${counts[$mode]}" && $others == 0 ]] ||
            die "vectors $(key "$mode"): $solver confirmed $answers of ${counts[$mode]} lines ($others other answers: $(grep -v '^unsat$' "$query.$solver" | head -3 | tr '\n' ' '))"
        answers=$(grep -c '^sat$' "$query.witness.smt2.$solver" || true)
        others=$(grep -vc '^sat$' "$query.witness.smt2.$solver" || true)
        [[ $answers == "${counts[$mode]}" && $others == 0 ]] ||
            die "vectors $(key "$mode"): $solver gave the code's values at $answers of ${counts[$mode]} lines ($others other answers: $(grep -v '^sat$' "$query.witness.smt2.$solver" | head -3 | tr '\n' ' '))"
    done
    printf 'vectors %s: at %s lines the definitions give the code'"'"'s values, and only those, in %s\n' "$(key "$mode")" "${counts[$mode]}" "$(solvers_of "$query" | paste -sd' ' - | sed 's/ / and /')"
done | tee "$out/vectors.txt"
expect sat "$control" "control vector-altered-$family"
printf 'control vector-altered-%s fails as it should: sat in %s\n' "$family" "$(solvers_of "$control" | paste -sd' ' - | sed 's/ / and /')" | tee "$out/control.txt"
