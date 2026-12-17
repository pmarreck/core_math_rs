# solve.sh: what lemma.sh, control.sh and vectors.sh share, sourced by each.
# Each is one step of the flake's proof check (checks.proofs), built from the
# files it reads only, so that Nix reruns a step only when one of them
# changes. The solvers, Bitwuzla and cvc5, are on PATH. The outputs leave out
# times and paths, so that they are reproducible.
set -euo pipefail
die() { printf 'proofs: %s\n' "$*" >&2; exit 1; }
work=$(mktemp -d)
trap 'rm -rf -- "${work:?}"' EXIT
solvers=(bitwuzla cvc5)

# solve SOLVER FILE: the solver's answers, one per line. cvc5 runs in its
# incremental mode, the one the lemmas were first proven in, except for a file
# with a line "; cvc5: not incremental (REASON)" (the mode slows some single
# queries by hours, and speeds others); and in its experimental mode for
# binary128 and the 129-bit format of round_scaled's specification (--fp-exp:
# its standard mode takes only Float32 and Float64) only for a file that uses
# one of them. Bitwuzla has no format of 129 bits of precision, so a file that
# uses it is solved by cvc5 alone (solvers_of).
solve() {
    case $1 in
        bitwuzla) bitwuzla "$2" ;;
        cvc5)
            local options=()
            grep -q '^; cvc5: not incremental (.*)$' "$2" || options+=(--incremental)
            grep -qE 'FloatingPoint 15 113|15 129' "$2" && options+=(--fp-exp)
            cvc5 "${options[@]}" "$2"
            ;;
    esac
}

# Runs jobs in parallel, at most the build's cores.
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

# solvers_of FILE: the solvers FILE is solved by, one per line: cvc5 alone for a
# file that uses the format of 129 bits of precision, which Bitwuzla lacks
solvers_of() {
    if grep -q '15 129' "$1"; then echo cvc5; else printf '%s\n' "${solvers[@]}"; fi
}

# answer FILE SOLVER: the solver's answers on FILE, into FILE.SOLVER
answer() {
    solve "$2" "$1" >"$1.$2" 2>&1 || true
}

# solve_all FILE...: every file in both solvers, in parallel, until all end
solve_all() {
    local file solver
    for file in "$@"; do
        for solver in $(solvers_of "$file"); do spawn answer "$file" "$solver"; done
    done
    wait
    running=0
}

# expect ANSWER FILE WHAT: the solvers of FILE (solvers_of) answered ANSWER (alone)
expect() {
    local solver
    for solver in $(solvers_of "$2"); do
        [[ $(cat "$2.$solver") == "$1" ]] ||
            die "$3: $solver answered $(head -c 300 "$2.$solver"), not $1"
    done
}

# definitions LEMMA: the lemma before its claim (the line "; claim"), which
# states the code; the vectors and the pieces' coverage are checked on it
definitions() {
    grep -qx '; claim.*' "$1" || die "$1: no line '; claim'"
    sed '/^; claim/,$d' "$1"
}
