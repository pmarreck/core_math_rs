#!/usr/bin/env bash
# lemma.sh OUT_DIR NAME LEMMA [USED=FILE...]: proves one lemma of tests/proofs
# (NAME.smt2, whose text is the file LEMMA) and writes OUT_DIR/summary.txt.
# USED=FILE gives the text of each lemma a chain lemma follows from (below).
#
# A lemma states the code and its conditions and asserts the negation of its
# claim: both solvers must answer unsat. A lemma too hard to solve whole is
# split into pieces, "; piece NAME: TERM" lines after its claim. Each piece
# is a query of its own, the lemma with the term asserted before its
# (check-sat), and both solvers must answer unsat on each. The pieces must
# cover every input: the definitions with the negation of the terms'
# disjunction are unsat. And each piece must hold inputs no other piece does:
# with that piece's term left out of the disjunction, the query is sat, so
# that no piece is empty and the definitions are not contradictory (which
# would make every piece unsat for no reason).
#
# Before any of that, the lemma must be in the form form.lua checks, whose
# definitions hold for every value of its arguments, so that no input leaves
# the query unseen; and its hypotheses (the assertions of its claim before the
# last) must hold for some input: the definitions with the hypotheses are sat
# in both solvers, so that the claim is not true of nothing.
#
# A lemma that one solver does not finish may name the other alone, with the
# reason, on a line "; solvers: bitwuzla (REASON)" (the owner's rule,
# 2026-12-11: a step is checked by at least one solver, ideally both); every
# query of the lemma then runs in that solver only, and its summary says so.
#
# A lemma with lines "; by NAME ((ARGUMENT TERM) ...)" follows from those
# lemmas, each proven in its own step: chain.lua builds the glue query (their
# claims at the terms named, renamed apart, the functions of its line
# "; opaque" uninterpreted, and its own claim negated) and the solvers must
# answer unsat on it, Bitwuzla first, so that a chain that does not hold fails
# at once rather than wait on a solver that cannot refute it. chain.lua refuses
# an opaque function that a lemma defines otherwise than this one. A chain
# lemma has no pieces.
source "$(dirname "$0")/solve.sh"
out=$1 name=$2 lemma=$3
shift 3
used=("$@")
mkdir -p "$out"
by="bitwuzla and cvc5"
only=$(grep '^; solvers: ' "$lemma" || true)
if [[ -n $only ]]; then
    [[ $only =~ ^\;\ solvers:\ (bitwuzla|cvc5)\ \((.+)\)$ ]] ||
        die "lemma $name: a solvers line that is not '; solvers: bitwuzla|cvc5 (REASON)': $only"
    solvers=("${BASH_REMATCH[1]}")
    by="${BASH_REMATCH[1]} alone (${BASH_REMATCH[2]})"
fi
parts=$(luajit "$(dirname "$0")/form.lua" "$lemma") || die "lemma $name: not in the form form.lua checks"
domain=$work/$name.hypotheses.smt2
{ definitions "$lemma"; sed -n 's/^hypothesis \(.*\)/(assert \1)/p' <<<"$parts"; printf '(check-sat)\n'; } >"$domain"
hypotheses=$(grep -c '^hypothesis ' <<<"$parts" || true)
held="its definitions hold for every input"
((hypotheses == 0)) || held+=", and its hypotheses ($hypotheses) for some"

if grep -q '^; by ' "$lemma"; then
    ! grep -q '^; piece ' "$lemma" || die "lemma $name: a chain lemma with pieces"
    glue=$work/$name.glue.smt2
    luajit "$(dirname "$0")/chain.lua" "$lemma" "${used[@]}" >"$glue" || die "lemma $name: its chain cannot be built"
    solve_all "$domain"
    expect sat "$domain" "lemma $name, its hypotheses"
    for solver in "${solvers[@]}"; do
        answer "$glue" "$solver"
        [[ $(cat "$glue.$solver") == unsat ]] ||
            die "lemma $name, the glue of its chain: $solver answered $(head -c 300 "$glue.$solver"), not unsat"
    done
    from=$(sed -n 's/^; by \([A-Za-z0-9_-]*\) .*/\1/p' "$lemma" | awk '!seen[$0]++' | paste -sd, - | sed 's/,/, /g')
    opaque=$(sed -n 's/^; opaque //p' "$lemma" | paste -sd' ' -)
    printf 'proof %s: follows from %s, whose claims at the terms it names%s leave its own unsat in %s; %s\n' \
        "$name" "$from" "${opaque:+, with $opaque uninterpreted,}" "$by" "$held" | tee "$out/summary.txt"
    exit 0
fi

pieces=() terms=()
while IFS= read -r line; do
    piece=${line#; piece }
    piece_name=${piece%%: *} term=${piece#*: }
    [[ $piece_name =~ ^[a-z0-9-]+$ && $term != "$piece" ]] || die "lemma $name: a piece line without NAME: TERM: $line"
    pieces+=("$piece_name")
    terms+=("$term")
done < <(grep '^; piece ' "$lemma" || true)

if ((${#pieces[@]} == 0)); then
    cp "$lemma" "$work/$name.smt2"
    solve_all "$domain" "$work/$name.smt2"
    expect sat "$domain" "lemma $name, its hypotheses"
    expect unsat "$work/$name.smt2" "lemma $name"
    printf 'proof %s: unsat in %s; %s\n' "$name" "$by" "$held" | tee "$out/summary.txt"
    exit 0
fi

((${#pieces[@]} >= 2)) || die "lemma $name: a single piece is the lemma itself"
[[ $(grep -cx '(check-sat)' "$lemma") == 1 ]] || die "lemma $name: pieces need exactly one (check-sat)"
[[ $(printf '%s\n' "${pieces[@]}" | sort | uniq -d) == "" ]] || die "lemma $name: two pieces of one name"
queries=() uncovered=()
for i in "${!pieces[@]}"; do
    query=$work/$name.${pieces[$i]}.smt2
    TERM=${terms[$i]} awk '$0 == "(check-sat)" { print "(assert " ENVIRON["TERM"] ")" } { print }' "$lemma" >"$query"
    queries+=("$query")
    # the coverage without this piece
    others=$(for j in "${!terms[@]}"; do ((j == i)) || printf ' %s' "${terms[$j]}"; done)
    { definitions "$lemma"; printf '(assert (not (or false%s)))\n(check-sat)\n' "$others"; } >"$work/$name.without-${pieces[$i]}.smt2"
    uncovered+=("$work/$name.without-${pieces[$i]}.smt2")
done
coverage=$work/$name.coverage.smt2
{ definitions "$lemma"; printf '(assert (not (or false%s)))\n(check-sat)\n' "$(printf ' %s' "${terms[@]}")"; } >"$coverage"

solve_all "$domain" "${queries[@]}" "$coverage" "${uncovered[@]}"
expect sat "$domain" "lemma $name, its hypotheses"
for i in "${!pieces[@]}"; do
    expect unsat "${queries[$i]}" "lemma $name, piece ${pieces[$i]}"
    expect sat "${uncovered[$i]}" "lemma $name, the inputs of piece ${pieces[$i]} alone"
done
expect unsat "$coverage" "lemma $name, the pieces' coverage of every input"
printf 'proof %s: unsat in %s, in %d pieces that cover every input, each holding inputs the others do not; %s\n' \
    "$name" "$by" "${#pieces[@]}" "$held" | tee "$out/summary.txt"
