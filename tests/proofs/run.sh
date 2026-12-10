#!/usr/bin/env bash
# run.sh PROOFS_DIR OUT_DIR: proves the lemmas of tests/proofs with two
# independent SMT solvers, Bitwuzla and cvc5 (on PATH), and writes a summary.
#
# - Every lemma (*.smt2) states its conditions and the negation of its claim:
#   both solvers must answer unsat.
# - Every control (controls.sh) is a lemma with one condition dropped or one
#   value changed: both solvers must answer sat, so that a lemma cannot hold
#   for a reason it does not mean (a condition that excludes everything).
# - Every line of vectors/*.txt (what the Rust code computes on two concrete
#   arguments, held to the code by src/proof_vectors.rs) must agree with the
#   definitions of its lemma (the part before "; claim"), in both solvers, so
#   that the lemma says what the code computes.
# The output leaves out times and paths, so that it is reproducible.
set -euo pipefail
proofs=$1 out=$2
work=$(mktemp -d)
trap 'rm -rf -- "${work:?}"' EXIT
mkdir -p "$out"
die() { printf 'proofs: %s\n' "$*" >&2; exit 1; }

# solve SOLVER FILE: the solver's answers, one per line
solve() {
    case $1 in
        bitwuzla) bitwuzla "$2" ;;
        cvc5) cvc5 --incremental "$2" ;;
    esac
}

# Runs one job per lemma and solver in parallel, at most the build's cores.
jobs=${NIX_BUILD_CORES:-4}
[[ $jobs -gt 0 ]] || jobs=4
running=0
spawn() {
    "$@" &
    running=$((running + 1))
    if ((running >= jobs)); then
        wait -n || true
        running=$((running - 1))
    fi
}

# The answers of every solver on FILE, written to WORK/NAME.SOLVER.
answer() { # name file solver
    solve "$3" "$2" >"$work/$1.$3" 2>&1 || true
}

lemmas=()
while IFS= read -r file; do lemmas+=("$file"); done < <(find "$proofs" -maxdepth 1 -name '*.smt2' | sort)
((${#lemmas[@]} > 0)) || die "no lemma in $proofs"

# The controls: copies of lemmas with one text replaced, exactly once.
source "$proofs/controls.sh"
declare -a control_names=()
proof_control() { # name lemma old new
    local name=$1 lemma=$proofs/$2 old=$3 new=$4
    [[ -f $lemma ]] || die "control $name: no lemma $2"
    [[ $(grep -cF -- "$old" "$lemma") == 1 ]] || die "control $name: '$old' is not exactly once in $2"
    OLD=$old NEW=$new awk '{ i = index($0, ENVIRON["OLD"]); if (i) $0 = substr($0, 1, i - 1) ENVIRON["NEW"] substr($0, i + length(ENVIRON["OLD"])); print }' \
        "$lemma" >"$work/control-$name.smt2"
    control_names+=("$name")
}
proof_controls

# The vectors: for each line, the lemma's definitions with the two arguments
# fixed and the negation of the stated values, in one incremental file per
# lemma (push, assert, check, pop): every answer must be unsat.
expectation() { # values -> an SMT-LIB conjunction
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
declare -A vector_counts=()
while IFS= read -r vectors; do
    family=$(basename "$vectors" .txt)
    for mode in upward downward towardzero; do
        lemma=$proofs/${family}_$mode.smt2
        [[ -f $lemma ]] || die "vectors $family: no lemma ${family}_$mode.smt2"
        mapfile -t names < <(grep -oE '^\(declare-const [a-z]+' "$lemma" | cut -d' ' -f2)
        # The first two constants a lemma declares are the arguments; any others
        # (such as the bits of an intermediate) are fixed by its definitions.
        ((${#names[@]} >= 2)) || die "$lemma does not declare two arguments"
        query=$work/vectors-${family}_$mode.smt2
        sed '/^; claim/,$d' "$lemma" >"$query"
        count=0
        while read -r line_mode a b values; do
            [[ $line_mode == "$mode" ]] || continue
            # shellcheck disable=SC2086
            printf '(push 1)\n(assert (= %s #x%s))\n(assert (= %s #x%s))\n(assert (not %s))\n(check-sat)\n(pop 1)\n' \
                "${names[0]}" "$a" "${names[1]}" "$b" "$(expectation $values)" >>"$query"
            count=$((count + 1))
        done < <(grep -v '^#' "$vectors")
        ((count > 0)) || die "vectors $family: no line in mode $mode"
        vector_counts[${family}_$mode]=$count
    done
done < <(find "$proofs/vectors" -maxdepth 1 -name '*.txt' | sort)
((${#vector_counts[@]} > 0)) || die "no vectors in $proofs/vectors"
# Control of the vectors: a line whose result has its last bit flipped must be
# refuted (sat: the lemma's definitions give another value), so that the check
# can see a lemma that computes something else than the code.
first=$(find "$proofs/vectors" -maxdepth 1 -name '*.txt' | sort | head -1)
family=$(basename "$first" .txt)
read -r control_mode control_a control_b control_values < <(grep -v '^#' "$first" | grep -m1 -E '=[0-9a-f]{16}( |$)')
altered="" control_pairs=""
for pair in $control_values; do
    term=${pair%%=*} value=${pair#*=}
    if [[ -z $altered && $value =~ ^[0-9a-f]{16}$ ]]; then
        value=$(printf '%016x' $((0x$value ^ 1)))
        altered=$term
    fi
    control_pairs+=" $term=$value"
done
[[ -n $altered ]] || die "control vector-altered: no value to alter in $first"
lemma=$proofs/${family}_$control_mode.smt2
mapfile -t names < <(grep -oE '^\(declare-const [a-z]+' "$lemma" | cut -d' ' -f2)
{
    sed '/^; claim/,$d' "$lemma"
    # shellcheck disable=SC2086
    printf '(assert (= %s #x%s))\n(assert (= %s #x%s))\n(assert (not %s))\n(check-sat)\n' \
        "${names[0]}" "$control_a" "${names[1]}" "$control_b" "$(expectation $control_pairs)"
} >"$work/control-vector-altered.smt2"
control_names+=("vector-altered")

for lemma in "${lemmas[@]}"; do
    name=$(basename "$lemma" .smt2)
    for solver in bitwuzla cvc5; do spawn answer "lemma-$name" "$lemma" "$solver"; done
done
for name in "${control_names[@]}"; do
    for solver in bitwuzla cvc5; do spawn answer "control-$name" "$work/control-$name.smt2" "$solver"; done
done
for key in "${!vector_counts[@]}"; do
    for solver in bitwuzla cvc5; do spawn answer "vectors-$key" "$work/vectors-$key.smt2" "$solver"; done
done
wait

{
    for lemma in "${lemmas[@]}"; do
        name=$(basename "$lemma" .smt2)
        for solver in bitwuzla cvc5; do
            [[ $(cat "$work/lemma-$name.$solver") == unsat ]] ||
                die "lemma $name: $solver answered $(head -c 300 "$work/lemma-$name.$solver"), not unsat"
        done
        printf 'proof %s: unsat in bitwuzla and cvc5\n' "$name"
    done
    for name in "${control_names[@]}"; do
        for solver in bitwuzla cvc5; do
            [[ $(cat "$work/control-$name.$solver") == sat ]] ||
                die "control $name: $solver answered $(head -c 300 "$work/control-$name.$solver"), not sat"
        done
        printf 'control %s fails as it should: sat in bitwuzla and cvc5\n' "$name"
    done
    for key in $(printf '%s\n' "${!vector_counts[@]}" | sort); do
        for solver in bitwuzla cvc5; do
            answers=$(grep -c '^unsat$' "$work/vectors-$key.$solver" || true)
            others=$(grep -vc '^unsat$' "$work/vectors-$key.$solver" || true)
            [[ $answers == "${vector_counts[$key]}" && $others == 0 ]] ||
                die "vectors $key: $solver confirmed $answers of ${vector_counts[$key]} lines ($others other answers: $(grep -v '^unsat$' "$work/vectors-$key.$solver" | head -3 | tr '\n' ' '))"
        done
        printf 'vectors %s: %s lines agree with the lemma in bitwuzla and cvc5\n' "$key" "${vector_counts[$key]}"
    done
} | tee "$out/summary.txt"
