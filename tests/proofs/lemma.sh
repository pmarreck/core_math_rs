#!/usr/bin/env bash
# lemma.sh OUT_DIR NAME LEMMA: proves one lemma of tests/proofs (NAME.smt2,
# whose text is the file LEMMA) and writes OUT_DIR/summary.txt.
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
source "$(dirname "$0")/solve.sh"
out=$1 name=$2 lemma=$3
mkdir -p "$out"
parts=$(luajit "$(dirname "$0")/form.lua" "$lemma") || die "lemma $name: not in the form form.lua checks"
domain=$work/$name.hypotheses.smt2
{ definitions "$lemma"; sed -n 's/^hypothesis \(.*\)/(assert \1)/p' <<<"$parts"; printf '(check-sat)\n'; } >"$domain"
hypotheses=$(grep -c '^hypothesis ' <<<"$parts" || true)
held="its definitions hold for every input"
((hypotheses == 0)) || held+=", and its hypotheses ($hypotheses) for some"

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
    printf 'proof %s: unsat in bitwuzla and cvc5; %s\n' "$name" "$held" | tee "$out/summary.txt"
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
printf 'proof %s: unsat in bitwuzla and cvc5, in %d pieces that cover every input, each holding inputs the others do not; %s\n' \
    "$name" "${#pieces[@]}" "$held" | tee "$out/summary.txt"
