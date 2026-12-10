#!/usr/bin/env bash
# control.sh OUT_DIR NAME LEMMA_NAME LEMMA: one control of the lemmas
# (tests/proofs/controls.nix), with the texts in the environment variables
# old and new: the lemma LEMMA_NAME (whose text is the file LEMMA) with old,
# which must be in it exactly once, replaced by new. Both solvers must answer
# sat: without the condition or the value the control changes, the claim is
# false, so the lemma's unsat is not vacuous. A control of a lemma in pieces
# is solved whole, its piece lines being comments.
#
# The environment variable assume, when not empty, is an SMT-LIB term
# asserted before (check-sat): the operands of a counterexample one solver
# finds, for a control the other searches for too slowly, so that it need
# only confirm them. The summary says so. Writes OUT_DIR/summary.txt.
source "$(dirname "$0")/solve.sh"
out=$1 name=$2 lemma_name=$3 lemma=$4
: "${old:?}" "${new?}"
mkdir -p "$out"
[[ $(grep -cF -- "$old" "$lemma") == 1 ]] || die "control $name: '$old' is not exactly once in $lemma_name"
query=$work/$name.smt2
OLD=$old NEW=$new awk '{ i = index($0, ENVIRON["OLD"]); if (i) $0 = substr($0, 1, i - 1) ENVIRON["NEW"] substr($0, i + length(ENVIRON["OLD"])); print }' \
    "$lemma" >"$query"
at=""
if [[ -n ${assume:-} ]]; then
    [[ $(grep -cx '(check-sat)' "$query") == 1 ]] || die "control $name: an assumption needs exactly one (check-sat)"
    ASSUME=$assume awk '$0 == "(check-sat)" { print "(assert " ENVIRON["ASSUME"] ")" } { print }' "$query" >"$query.assumed"
    mv "$query.assumed" "$query"
    at=", at the operands it names"
fi
solve_all "$query"
expect sat "$query" "control $name"
printf 'control %s fails as it should: sat in bitwuzla and cvc5%s\n' "$name" "$at" | tee "$out/summary.txt"
